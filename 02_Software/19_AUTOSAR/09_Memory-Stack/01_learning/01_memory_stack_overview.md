---
id: ar-memory-stack-n-01-memory-stack-overview
title: Memory stack overview
kind: flow
packages: [Mem, NeoESM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.1, 7.1.2, 7.1.3, 7.2.2.1, 7.2.2.2, 7.2.2.7, 7.2.2.10, 7.2.2.11, 8.1.3.1.5, 8.1.3.2.2, 8.1.3.3.1, 8.1.3.3.2" }
    - { release: R19-11, document: SWS_MemoryAbstractionInterface, section: "1, 8.2, 8.3, 8.3.3, 8.3.6" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.2, 8.3.4, 8.5.1" }
    - { release: R19-11, document: SWS_FlashDriver, section: "7.1, 8.3.2, 8.3.3, 8.5.1" }
    - { release: R19-11, document: EXP_NVDataHandling, section: "4.1, 4.2, 4.3" }
  code:
    - { package: configuration_output, path: "_neoout/MemIf_Cfg.h" }
    - { package: Mem, path: "Mem/NvM/NvM_Prv_BlockDescriptor_Types.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Shutdown.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Fee_Cfg_BlockDefines.h" }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Startup.c" }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_ShutdownServices.c" }
    - { package: Mem, path: "Mem/NvM/NvM_BlockData.c" }
    - { package: Mem, path: "Mem/NvM/NvM_JobRead.c" }
    - { package: Mem, path: "Mem/NvM/NvM_WriteBlock.c" }
    - { package: Mem, path: "Mem/neo_NvmAdpr/neo_NvmAdpr.c" }
    - { package: Mem, path: "Mem/NvM/NvM_MemIf.c" }
    - { package: Mem, path: "Mem/MemIf/MemIf_Inl.h" }
    - { package: Mem, path: "Mem/Fee/Fee_Medium.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Prv_Lib.h" }
status: reviewed
---

# Cornell Notes

## Topic: Memory stack overview

### Cue Column
- Which copy of a value will survive a reset?
- Why can the same saved bytes have two different block numbers?
- Where would you look for the saved shutdown time after the next startup?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  U["Data owner · working copy in RAM"] -->|"save a block"| N["NvM · block policy and request result"]
  N -->|"device and block number"| I["MemIf · select the device"]
  I -->|"logical block"| F["Fee · find or store a valid record"]
  F -->|"flash range"| D["Fls · operate on bytes, pages and sectors"]
  D --> H[("Data flash")]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class N svc
  class I,F ecu
  class D mcal
```
*On the flash path, the caller names a block. Only the lower layers need to work out where the bytes go.*

A controller can learn a value in RAM, use it for an entire trip and lose it on the next power cycle.
To make the value persistent, its owner needs a storage policy and a way to tell whether a save
succeeded. The same owner needs a startup rule for the case where the last saved value cannot be read.

AUTOSAR Classic R19-11 `EXP_NVDataHandling` explains the NvM features (4.1), access through the RTE
(4.2) and RAM initialization (4.3). For a useful first model, follow one permanent RAM block and
its non-volatile counterpart. NvM keeps administrative information about the block. The configuration
may also provide defaults for recovery. A variable in RAM can therefore hold a plausible value after
startup even when no stored value was recovered.

##### Three observations that answer different questions

| Observation | What it establishes | What to check next |
|---|---|---|
| `NvM_WriteBlock` returned `E_OK` | NvM accepted the single-block request. | Follow its request result while the work progresses. |
| The block result became `NVM_REQ_OK` | NvM reports successful completion of that request. | Check that the intended version was supplied. |
| The next startup shows the expected bytes | The value is visible where you looked. | Check the read result. The bytes may come from flash, from defaults or from RAM that kept its content. |

For a single write, keep the block ID and the order of requests in the trace. A later request can
replace the result you meant to inspect. For a shutdown that uses `NvM_WriteAll`, also record the
multi-block outcome. Individual blocks can be skipped. The multi-block service has no immediate
return value that proves any particular block was saved.

#### 2. In the Reference Package

R19-11 assigns orchestration to the BSW Mode Manager (BswM). The reference package places
these calls in ECU State Manager (EcuM) hooks. To see how it saves a shutdown duration, follow
`EcuM_OnGoOffTwo` in `_neoout/EcuM_Cfg_Shutdown.c`. The configured path updates the RAM data,
marks the block changed and later requests `NvM_WriteAll`. At startup, `EcuM_AL_DriverInitOne` in
`EcuM_Cfg_Startup.c` calls initialization wrappers for Fee and NvM before the wrapper for `NvM_ReadAll`.

The IDs and sizes in this note are **invented**. Read the ones of your project in the same files.

| Where to look | What to carry into the next step |
|---|---|
| `_neoout/NvM_Cfg.h` | The shutdown information uses NvM ID **10** and a 12-byte payload. |
| `_neoout/NvM_Cfg.c` | Its native block descriptor selects device **0** and a symbolic Fee block. |
| `_neoout/Fee_Cfg_BlockDefines.h` | The symbol resolves to Fee block **85**. |

The measured time runs from the accepted shutdown request to the start of the hook. It leaves out
the hook's own work, including the save itself.

##### The restored value moves on at once

Block 10 has a single-block callback in `NeoESM/EcuM/EcuM_Startup.c`. When `NvM_ReadAll` ends with
`NVM_REQ_OK` for this block, the callback does three things:

1. It copies the restored bytes to a private EcuM variable.
2. It overwrites the RAM block with the currently selected shutdown target. Its time field is still
   zero this early in startup.
3. It marks the block changed, so the next `NvM_WriteAll` will consider it again.

The saved time is therefore in EcuM's private copy, and the EcuM service for the last shutdown
information returns it.

A read can also fail. In general, NvM then loads defaults if the block has a ROM block or an
initialization callback (`SWS_NvM_00572`, `SWS_NvM_00575`). A project decides this for each block.
The owner therefore checks the block result before it uses the value.

For comparison, a single-block write enters through `Mem/NvM/NvM_WriteBlock.c`, which first calls the
adapter in `Mem/neo_NvmAdpr` (see note 02). At the lower boundary, `NvM_MemIf.c` supplies the
configured device and lower block number. With one Fee device, the inline MemIf route ignores the
device and selects Fee. The Fee medium helpers can issue flash operations through Fls. These files establish
the route a request can take. A measured completion time requires a running system.

#### 3. Worked Example

![Four stages show a RAM update, an NvM request, a Fee record and the startup callback that copies the value to EcuM](assets/01_memory_stack_overview-save-and-restore.svg)
*Follow the same block through shutdown and startup. The lower block number stays useful even if Fee changes the record location.*

Assume the previous duration was 40 ms and this shutdown measures 46 ms. These are illustrative
values for one field of the block. For a trace expressed in microseconds, expect the field to
change from 40,000 to 46,000. Capture the 12 bytes after the update, then follow block 10
through the shutdown request. Look for number 85 at the Fee boundary.

After power returns, a breakpoint behind `NvM_ReadAll` shows 0 in the RAM block. That is the callback
at work. Read EcuM's private copy instead and expect 46,000 there.

Now suppose the private copy holds 40,000. Work through the causes in order:

| Possible cause | How to check it |
|---|---|
| The write was skipped or failed | Capture block 10's result **before** power-off. `NvM_Init` resets every result to `NVM_REQ_OK`, so the next boot cannot show it. |
| The save was interrupted before the new record was complete | Many Fee designs keep the previous record until the new one is finished (note 04). Compare the value with the one that was captured before power-off. |
| Flash was not read | After a warm reset, RAM that kept its content can still be marked valid. The block result is then `NVM_REQ_BLOCK_SKIPPED` and the callback copies nothing. |

#### 4. Elsewhere

With a dedicated EEPROM, MemIf can select EEPROM Abstraction (Ea) instead of Fee. Keep the same
questions about the RAM owner and NvM results. Replace the flash record investigation with an
inspection of the configured Ea block and EEPROM driver.

**Related**
- [02 · NVRAM manager](02_nvram_manager.md)
- [03 · Memory abstraction interface](03_memory_abstraction_interface.md)
- [04 · Flash EEPROM emulation](04_flash_eeprom_emulation.md)
- [05 · Flash driver](05_flash_driver.md)
- [Reference package · Memory stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/02_Memory-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
