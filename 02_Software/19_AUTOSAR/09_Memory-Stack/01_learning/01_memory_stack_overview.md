---
id: ar-memory-stack-n-01-memory-stack-overview
title: Memory stack overview
kind: flow
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.1, 7.1.2, 7.1.3, 7.2.2.1, 7.2.2.2, 7.2.2.10, 7.2.2.11, 8.1.3.1.5, 8.1.3.2.2, 8.1.3.3.1, 8.1.3.3.2" }
    - { release: R19-11, document: SWS_MemoryAbstractionInterface, section: "1, 8.2, 8.3, 8.3.3, 8.3.6" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.2, 8.3.4, 8.5.1" }
    - { release: R19-11, document: SWS_FlashDriver, section: "7.1, 8.3.2, 8.3.3, 8.5.1" }
  code:
    - { package: configuration_output, path: "_neoout/MemIf_Cfg.h" }
    - { package: Mem, path: "Mem/NvM/NvM_Prv_BlockDescriptor_Types.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Shutdown.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Fee_Cfg_BlockDefines.h" }
    - { package: Mem, path: "Mem/NvM/NvM_WriteBlock.c" }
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
- Why can the same eight bytes have two different block numbers?
- How would you prove that a shutdown update reached RAM at the next startup?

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

AUTOSAR Classic R19-11 `EXP_NVDataHandling` (sections 4.1–4.3) describes how applications can access
non-volatile data through the RTE. For a useful first model, follow one permanent RAM block and
its non-volatile counterpart. NvM keeps administrative information about the block. The configuration
may also provide defaults for recovery. A variable in RAM can therefore hold a plausible value after
startup even when no stored value was recovered.

##### Three observations that answer different questions

| Observation | What it establishes | What to check next |
|---|---|---|
| `NvM_WriteBlock` returned `E_OK` | NvM accepted the single-block request. | Follow its request result while the work progresses. |
| The block result became `NVM_REQ_OK` | NvM reports successful completion of that request. | Check that the intended version was supplied. |
| The next startup restored the expected bytes | The value is visible in the working copy. | Check the read result to distinguish an NV read from recovery. |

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

| Where to look | What to carry into the next step |
|---|---|
| `_neoout/NvM_Cfg.h` | The shutdown information uses NvM ID **11** and an eight-byte payload. |
| `_neoout/NvM_Cfg.c` | Its native block descriptor selects device **0** and a symbolic Fee block. |
| `_neoout/Fee_Cfg_BlockDefines.h` | The symbol resolves to Fee block **321**. |

For comparison, start a single-block trace in `Mem/NvM/NvM_WriteBlock.c`. At the lower boundary,
`NvM_MemIf.c` supplies the configured device and lower block number. The inline MemIf route
selects Fee. The Fee medium helpers can issue flash operations through Fls. These files establish
the route a request can take. A measured completion time requires a running system.

#### 3. Worked Example

![Four stages show a RAM update, an NvM request, a Fee record and startup recovery](assets/01_memory_stack_overview-save-and-restore.svg)
*Follow the same block through shutdown and startup. The lower block number stays useful even if Fee changes the record location.*

Assume the previous duration was 40 ms and this shutdown measures 46 ms. These are illustrative
values for one field of the block. For a trace expressed in microseconds, expect the field to
change from 40,000 to 46,000. Capture the eight bytes after the update, then follow block 11
through the shutdown request. Look for number 321 at the Fee boundary.

Now suppose the next startup shows 40 ms. First check whether block 11 took part in the write.
If it did, compare its final result with the read result on the next boot. A skipped write and a
failed read need different investigations, even though a user may report the same stale value.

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
