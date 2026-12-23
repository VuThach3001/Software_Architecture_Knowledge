---
id: ecu-end-to-end-flows-n-05-nv-data-write-to-flash
title: NV data write to flash
kind: flow
packages: [Mem, NeoInjHyd, NeoSysB, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.1, 8.1.3.2.2" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.5, 8.3.4" }
    - { release: R19-11, document: SWS_FlashDriver, section: "8.3.3" }
  code:
    - { package: NeoInjHyd, path: "NeoInjHyd" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_Write.c" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_OrderFifoProc.c" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_SycAdapt.c" }
    - { package: Mem, path: "Mem/neo_NvmAdpr/neo_NvmAdpr.c" }
    - { package: Mem, path: "Mem/NvM/NvM_WriteBlock.c" }
    - { package: Mem, path: "Mem/NvM/NvM_MemIf.c" }
    - { package: Mem, path: "Mem/MemIf" }
    - { package: Mem, path: "Mem/Fee" }
    - { package: Mem, path: "Mem/neo_FeeFs3" }
    - { package: Mem, path: "Mem/Fls" }
    - { package: configuration_output, path: "_neoout/neo_EepAdaptDGS_Report.txt" }
    - { package: configuration_output, path: "_neoout/Fee_Report.txt" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_Bg.c" }
status: draft
---

# Cornell Notes

## Topic: NV data write to flash

### Cue Column
- Two ways lead to the flash. Where do they join?
- What does the return value of a write request tell you?
- Which task does the real work, and what follows from its priority?
- Which write makes the new copy valid: the first or the last one?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Learned value<br/>of a function"] --> E["Legacy adapter<br/>own list and queue"]
  B["Block of a<br/>standard module"] --> N["NvM"]
  N --> M["MemIf"]
  M --> F["Fee<br/>record with header"]
  E --> F
  F --> L["Fls<br/>whole pages"]
  L --> H["Data flash"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class A,B app
  class N svc
  class E,M,F ecu
  class L,H mcal
```
*Two entrances, one flash. The two ways join at Fee.*

A value that must survive the night travels from a RAM variable to a page in the flash. Writing flash is slow. So
every layer only takes the request and returns. A background task does the work.

The standard way is NvM, MemIf, Fee, Fls (SWS NVRAMManager 7.1.1). The general roles are in the
[memory stack overview](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/01_memory_stack_overview.md). The package
has a second entrance for older functions. The details are in [memory stack](../../11_Basic-Software/02_Memory-Stack/README.md).

#### 2. In the Reference Package

##### Two entrances

| | Way A: legacy adapter | Way B: NvM |
|---|---|---|
| Used by | Application functions with learned values, fault memory | Standard modules, newer functions |
| Entrance | `Mem/neo_EepAdaptDGS` | `Mem/neo_NvmAdpr`, then `Mem/NvM` |
| Where is the block defined? | `..._confdata.xml` of the component | ECUC values |
| Blocks in an **invented** project | 69 | 39 that store data |
| Way to Fee | Calls `Fee_Write` itself | Through MemIf |
| List of its own blocks | `_neoout/neo_EepAdaptDGS_Report.txt` | `_neoout/NvM_Cfg.c` |

`_neoout/Fee_Report.txt` lists the blocks of **both** ways. Look there first: the field "origin" tells you which way your block
takes. One NvM block can have several entries there, for example one for each entry of a dataset. In the invented project the 39 NvM blocks
need 50 Fee blocks. With 69 blocks of way A and one block of Fee itself, the report shows 50 + 69 + 1 = 120 entries. The [memory stack](../../11_Basic-Software/02_Memory-Stack/README.md) notes
use the same project. A breakpoint in NvM never stops for a
block of way A.

##### Way A, step by step

The example is a learning component in `NeoInjHyd`. It learns how the injectors really behave. Its blocks take way A, and the
block description chooses the end of the after-run as the moment for saving.

```mermaid
sequenceDiagram
  participant C as Learning function
  participant A as Legacy adapter
  participant S as neo_SyC_States
  participant B as Background task, core 1
  participant F as Fee and Fls
  C->>A: new value into the RAM copy
  Note over A: hours can pass
  S->>A: storage step of the after-run
  B->>A: next block of this moment?
  A->>A: place an order
  B->>F: Fee_Write
  B->>F: main functions program the pages
  F-->>A: job result
  A-->>S: all blocks are done
```
*The function writes to RAM. Much later, the after-run starts the way to the flash.*

| # | Where | Task, core | The data here | What starts the next step |
|---|---|---|---|---|
| 1 | Learning function | Its own task | A physical factor | A finished learning step |
| 2 | Adapter, write to RAM | Same call | Bytes in the RAM copy of the block | The chosen moment |
| 3 | `neo_SyC_States`, after-run | System control | – | Request "storage" to the adapter |
| 4 | Adapter, search and order | `NeoTask_C1_Q1_Bg`, core 1 | Order in the queue: write block n | Next run of the task |
| 5 | Adapter, order processing | Same | Complete block in a buffer | `Fee_Write` accepted |
| 6 | `Mem/Fee` | Same, called by the main function of MemIf | Data and a checksum, rounded up to full pages | Fee main function |
| 7 | `Mem/neo_FeeFs3` | Same | Physical addresses, first the data, then the header | `Fls_Write` |
| 8 | Fls | Same | Whole flash pages | End of the programming |
| 9 | Back up | Same | Job result | Next order |

A function can also ask the adapter to write **now**. Then the order is placed at once, and steps 5 to 9 follow without the after-run.

##### Way B, the difference

`NvM_WriteBlock` puts a request into a queue (SWS NVRAMManager 8.1.3.2.2). The project chooses its length. The main function of NvM takes it and calls
MemIf, and MemIf calls Fee. From step 6 on, both ways are the same. In the background task the order is fixed: adapter, NvM, MemIf. The main
function of MemIf also runs Fee and Fls.

##### Hand-over to look at: the return value

`E_OK` from `NvM_WriteBlock` or "accepted" from the adapter means: the request is in the queue. Nothing is in the flash yet. The
real result comes later. NvM offers it per block, the adapter in the status of the order.

##### Hand-over to look at: the header

Fee writes the data first and the header last. The header makes the record valid (compare SWS FlashEEPROMEmulation 7.1.5). If the supply fails
between the two, the old record is still the valid one. The reader never gets half a record.

##### Where would I look?

| Symptom | First place |
|---|---|
| Old value after a restart | RAM copy of the block before the after-run: is the new value there? |
| RAM copy right, flash old | Moment for saving in the block description; did the after-run reach its storage step? |
| Order waits | Does the background task get run time? It has priority 0 |
| Write finished, read gives another value | Order of the start: who overwrites the RAM copy? See [note 08](08_power_on_to_first_task.md) |
| Block is missing in `Fee_Report.txt` | Description of the component or ECUC values |

#### 3. Worked Example

All numbers are **invented**. The learned factor of [note 01](01_sensor_to_actuator.md) is 0.945. It was 0.950 before. It is stored as an unsigned 16-bit number with
16,384 steps for 1.0.

**The value**

0.945 × 16,384 = 15,482.88, rounded 15,483 = 0x3C7B. In little-endian order the bytes are `7B 3C`. Back: 15,483 ÷ 16,384 = 0.94501.

**The record.** The factor is one of 16 values in a block of 32 bytes. Only two bytes change, but the complete block is written.
The invented device has pages of 8 bytes. The checksum has 2 bytes and a header needs one page.

| Part | Calculation | Pages |
|---|---|---|
| Data and checksum | 32 + 2 = 34 bytes, rounded up to 40 | 5 |
| Header | 8 bytes, written in both sections | 2 |
| **Sum** | 40 + 16 = 56 bytes | **7** |

So 2 changed bytes cost 56 programmed bytes. This is a factor of 28. It is a good reason to save once per driving cycle and not after
each learning step.

**The time.** The learning step ends at 10:00. The driver switches off at 10:40.

| Time | RAM copy | Flash |
|---|---|---|
| 09:59 | 0.950 | 0.950 |
| 10:00, new value | **0.945** | 0.950 |
| 10:40, after-run, data pages written | 0.945 | 0.950 is still valid |
| 10:40, header written | 0.945 | **0.945** |

If the power is lost at 10:20, the ECU starts again with 0.950. This is the price of saving late. A learned value can be learned
again. A value that must not wait needs the direct order.

#### 4. Elsewhere

A design with only one way uses NvM for everything: `NvM_SetRamBlockStatus` marks the block, and `NvM_WriteAll` saves it at shutdown. Then there is one list
of blocks and one place to look. With a real EEPROM instead of data flash, the lower part changes to Ea and an EEPROM driver. The upper part stays.

**Related**
- [09 · Shutdown and after run](09_shutdown_and_after_run.md): the storage steps in time
- [08 · Power on to first task](08_power_on_to_first_task.md): the way back into RAM
- [Flash EEPROM emulation](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/04_flash_eeprom_emulation.md)
- [NVRAM manager](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
