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
    - { package: configuration_output, path: "_neoout/Fee_Prv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/relocatable.map" }
status: reviewed
---

# Cornell Notes

## Topic: Memory package tour

### Cue Column
- Which folders of `Mem` belong to every build, and which are variants?
- Who writes to flash without passing through NvM?
- An object file exists. Why can it still add nothing to the software?
- What moves the memory jobs forward during normal operation?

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

The table groups the folders of `Mem` by their role. A **variant** is one of several solutions for the
same job. The project configuration chooses it. An **option** is a function that a project can add.

| Folder | Job | Role |
|---|---|---|
| `NvM` | NV blocks, jobs, ReadAll and WriteAll | Base |
| `MemIf` | Selects the device | Base |
| `Fee` | Job handling and block configuration | Base |
| `neo_FeeFs2`, `neo_FeeFs3` | File system: where data lies in flash | Variants |
| `Fls` | Device-independent part of the driver | Base |
| `neo_Fls<Device>` folders | Hardware access for one device family | Variants |
| `neo_EepAdaptDGS` | Legacy EEPROM adapter | Second way into Fee |
| `neo_NvmAdpr` | Adapter in front of the NvM services | Base |
| `neo_MemLib`, `neo_MemDiag` | Copy and compare helpers, error reporting | Helpers |
| `neo_MemBckp` | Backup of blocks as a set (note 07) | Option |
| `__Mem` | Metadata of the package | No code |

##### Two clients of Fee

The legacy adapter calls `Fee_Read`, `Fee_Write` and `Fee_InvalidateBlock` itself. It has its own
block list, queue and default values. A breakpoint in `NvM_WriteBlock` therefore misses every block
of this client. Note 02 shows how to count the blocks per client.

Fee is prepared for this. It keeps one job and one result **per user**. When several users wait,
the order is: internal system jobs first, then NvM, then the legacy adapter. The standard describes one
client, NvM.

##### Who calls the main functions

| When | What runs |
|---|---|
| Startup | `Fls_Init`, `Fee_Init`, `NvM_Init`, then the adapter's initialization. `NvM_ReadAll` follows later, after the communication modules. |
| Normal run | A background task calls the adapter, NvM and MemIf. The MemIf step also runs the Fee and Fls main functions. |
| At a slow fixed rate | A periodic task runs the periodic parts of the adapter and of `neo_MemDiag`. |

A background task has no fixed period. It runs when its core has nothing more urgent to do. So **no
time per job step can be calculated from the configuration**. It depends on the load of the core.

##### Compiled does not mean linked

The build compiles the variants and options too. An object file is therefore no proof. The map file of
the relocatable link shows how many bytes each object adds, and the answer can be zero. The table
shows the method with an **invented** project that has two file systems and two flash drivers:

| Module (invented numbers) | Objects | Objects that add nothing | Code bytes |
|---|---|---|---|
| NvM | 60 | 12 | 12,000 |
| File system A | 8 | 0 | 9,000 |
| Fee | 10 | 2 | 5,000 |
| Fls core | 20 | 10 | 3,000 |
| Flash driver A | 14 | 6 | 1,000 |
| File system B | 8 | 8 | 0 |
| Flash driver B | 20 | 20 | 0 |
| **Sum** | **140** | **58** | **30,000** |

There are two reasons for an empty contribution:

1. **A configuration switch removed the code.** The file is compiled, but a generated define turns the
   whole file body off. The object exists and is empty. Variants work this way.
2. **The linker dropped the function.** The object contains code, but nothing refers to it. So it is
   missing from the map. This is normal for a module with many services and one function per file.

> [!TIP]
> Before you study a file in `Mem`, look for its object in the map. It takes one search and tells you
> whether the code can run at all.

#### 3. Worked Example

Take the invented project from above. Is file system B a fallback that could take over at run time?
Follow the evidence:

1. Its source folder exists and has eight C files. So far it could be active.
2. The object folder holds eight matching objects. It could still be active.
3. The map lists no bytes from any of the eight. The code is not in the image.
4. The generated Fee configuration gives the reason: it enables only file system A.

The answer is no. Switching the file system needs a new configuration and a new build. In the
reference package, the switch of step 4 is in `_neoout/Fee_Prv_Cfg.h`.

The same table shows where the code size goes. The file system holds
$9{,}000 / 30{,}000 = 30\%$ and NvM holds $12{,}000 / 30{,}000 = 40\%$. The flash driver needs about
3%. Such a split is typical: most of the effort is in the bookkeeping, and little is in the hardware
access. Repeat the count with your own map before you quote a number.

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
