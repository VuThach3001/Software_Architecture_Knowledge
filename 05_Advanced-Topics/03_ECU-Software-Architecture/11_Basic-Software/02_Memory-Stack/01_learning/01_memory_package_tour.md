---
id: ecu-bsw-memory-stack-n-01-memory-package-tour
title: Memory package tour
kind: concept
packages: [Mem, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.1" }
  code:
    - { package: Mem, path: "Mem" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS" }
    - { package: Mem, path: "Mem/Fee/Fee_Prv_JobTypes.h" }
    - { package: Mem, path: "Mem/neo_FeeFs2" }
    - { package: Mem, path: "Mem/neo_FeeFs3" }
    - { package: Mem, path: "Mem/neo_MemBckp" }
    - { package: Mem, path: "Mem/NvM/NvM_SetBlockProtection.c" }
    - { package: configuration_output, path: "_neoout/Fee_Prv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/relocatable.map" }
status: draft
---

# Cornell Notes

## Topic: Memory package tour

### Cue Column
- Which folders of `Mem` end up in the image, and which stay in the source tree?
- Who writes to flash without passing through NvM?
- An object file exists. Why can it still add nothing to the software?
- Which task moves the memory jobs forward?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    APP["BSW modules and components"] --> NVM["NvM"]
    OLD["Older application functions"] --> EEP["Legacy EEPROM adapter<br/>neo_EepAdaptDGS"]
    NVM --> MIF["MemIf"]
    MIF --> FEE["Fee"]
    EEP -->|"direct calls"| FEE
    FEE --> FS["File system<br/>neo_FeeFs3"]
    FS --> FLS["Fls core"]
    FLS --> DRV["Driver for one device family"]
    classDef app fill:#cfe8ff,color:#17344d
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef mcal fill:#ffd6d6,color:#512321
    class APP,OLD app
    class NVM,EEP svc
    class MIF,FEE,FS ecu
    class FLS,DRV mcal
```
*The reference package has two ways into Fee. The right one is the AUTOSAR path. The left one is older and skips NvM and MemIf.*

AUTOSAR stacks the memory modules in a fixed order: NvM, MemIf, Fee and Fls. The general notes
explain what each layer does ([memory stack overview](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/01_memory_stack_overview.md)).
This note answers a different question: **which code is really in the image?** The source folder
alone cannot tell you, because the package ships variants for several products.

#### 2. In the Reference Package

`Mem` has 17 folders. The table groups them by what the build does with them.

| Folder | Role | In the image? |
|---|---|---|
| `NvM` | NV blocks, jobs, ReadAll and WriteAll | Yes |
| `MemIf` | Selects the device | Yes |
| `Fee` | Job handling and block configuration | Yes |
| `neo_FeeFs3` | File system: where data lies in flash | Yes |
| `neo_FeeFs2` | An older file system with the same job | No |
| `Fls` | Device-independent part of the driver | Yes |
| `neo_Fls<Device>` for the selected family, and its service library | Hardware access | Yes |
| Two more `neo_Fls<Device>` folders and one driver for external flash | Hardware access for other products | No |
| `neo_EepAdaptDGS` | Legacy EEPROM adapter | Yes |
| `neo_NvmAdpr` | Adapter in front of the NvM services | Yes |
| `neo_MemLib`, `neo_MemDiag` | Copy and compare helpers, error reporting | Yes |
| `neo_MemBckp` | Backup of all blocks | No |
| `__Mem` | Metadata of the package | No code |

##### Two clients of Fee

The legacy adapter calls `Fee_Read`, `Fee_Write` and `Fee_InvalidateBlock` itself. It has its own
block list, queue and default values. A breakpoint in `NvM_WriteBlock` therefore misses more than
half of the stored blocks. Note 02 counts them.

Fee is prepared for this. It keeps one job and one result **per user**. When several users wait,
the order is: internal system jobs, NvM, the legacy adapter, chunk jobs, debug
jobs. The last two are switched off in this configuration. The standard describes one client, NvM.

##### Who calls the main functions

| When | What runs |
|---|---|
| Startup | `Fls_Init`, `Fee_Init`, `NvM_Init`, then the adapter's initialization. `NvM_ReadAll` follows later, after the communication modules. |
| Normal run | The background task of core 1, `NeoTask_C1_Q1_Bg`: adapter, NvM, MemIf. The MemIf step also runs the Fee and Fls main functions. |
| Every 100 ms | A task on core 0 runs the periodic parts of the adapter and of `neo_MemDiag`. |

A background task has no fixed period. It runs when core 1 has nothing more urgent to do. The
configured period of `NvM_MainFunction` is 0, so **no time per job step can be calculated from the
configuration**.

##### Compiled does not mean linked

The build compiles 253 object files for these modules. The map file of the relocatable link shows
how many bytes each one adds. For 121 of them the answer is zero.

| Module | Objects | Objects that add nothing | Code bytes |
|---|---|---|---|
| NvM | 91 | 24 | 17,840 |
| `neo_FeeFs3` | 7 | 0 | 15,232 |
| Fee | 12 | 2 | 8,224 |
| `neo_EepAdaptDGS` | 21 | 4 | 6,088 |
| Fls core | 29 | 16 | 3,216 |
| Selected driver and service library | 22 | 12 | 1,392 |
| `neo_FeeFs2` | 6 | 6 | 0 |
| Three other flash drivers | 31 | 31 | 0 |
| `neo_MemBckp` | 17 | 17 | 0 |

(The four small modules MemIf, `neo_MemDiag`, `neo_MemLib` and `neo_NvmAdpr` complete the 253.)

There are two reasons for an empty contribution:

1. **A configuration switch removed the code.** `neo_FeeFs2` and `neo_MemBckp` are compiled, but
   a generated define turns the whole file body off. The object exists and is empty.
2. **The linker dropped the function.** The object for `NvM_SetBlockProtection` contains code.
   Nothing calls it, so it is missing from the map.

> [!TIP]
> Before you study a file in `Mem`, look for its object in the map. It takes one search and tells you
> whether the code can run at all.

#### 3. Worked Example

Is the older file system a fallback that could take over at run time? Follow the evidence:

1. `Mem/neo_FeeFs2` exists and has six C files. So far it could be active.
2. The object folder holds six matching objects. It could still be active.
3. The map lists no bytes from any of the six. The code is not in the image.
4. `_neoout/Fee_Prv_Cfg.h` gives the reason: it enables only `neo_FeeFs3`.

The answer is no. Switching the file system needs a new configuration and a new build.

The same numbers show where the code size goes. All modules of `Mem` together add 54,824 code bytes.
The file system holds $15{,}232 / 54{,}824 \approx 28\%$ and NvM about 33%. The selected hardware
driver with its library needs under 3%. Most of the effort is in the bookkeeping, and very little is
in the hardware access.

#### 4. Elsewhere

A supplier can also deliver a memory stack as a library that holds only the selected variant. There
is less code to read, but a change of the file system then needs a new delivery. In that case use
the library's symbol list for the same check.

**Related**
- [02 · NV block configuration](02_nv_block_configuration.md)
- [05 · Flash emulation and file system layers](05_flash_emulation_and_file_system_layers.md)
- [Reading the map file](../../../06_Compiler-and-Linker/01_learning/10_reading_the_map_file.md)
- [State manager init lists](../../../08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
