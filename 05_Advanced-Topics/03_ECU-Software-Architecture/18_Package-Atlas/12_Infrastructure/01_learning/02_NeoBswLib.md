---
id: atlas-infrastructure-n-02-neobswlib
title: "NeoBswLib — platform services from core entry to reset"
kind: package
packages: [NeoBswLib, NeoConf, NeoESM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWMulticoreLibrary, section: "1" }
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.1" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_MemLay" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswLibAdapt" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib" }
status: reviewed
---

# Cornell Notes

## Topic: NeoBswLib — platform services from core entry to reset

### Cue Column
- Which module holds the first C function of each core?
- Where do I look for a lock, a linker section, a reset id or a trap log?
- Why is the name "library" only half true?
- How does this package differ from `NeoSrvLibs` and `NeoSrvPT`?
- What is the adapter module for?

### Notes Section

#### 1. Essence
Between the boot stage and the first AUTOSAR module there is work that the standard leaves
to the integrator: start-up code before the EcuM, the memory layout, the handling of resets
and exceptions. The general background is in
[Linker and compiler](../../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md) and
[OS fundamentals](../../../../../02_Software/04_Operating-Systems/01_OS-Fundamentals/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoBswLib` collects these platform services. Most of its modules are not a library in the
usual sense: `neo_MemLay` shapes the linker files, `neo_Reset` owns the exception vectors, and
`neo_Main` contains the entry of the program. Only `neo_BswSrv` is a classic library of small
functions.

##### Position
Cluster *Infrastructure*, layer: services. It is used from almost every layer below the RTE.

```mermaid
flowchart TB
  B["Boot stage"] --> MA["neo_Main<br/>entry per core"]
  MA --> ML["neo_MemLay<br/>layout, RAM init"]
  MA --> RS["neo_Reset<br/>resets, exceptions"]
  MA --> E["EcuM in NeoESM"]
  RS --> TL["neo_TrapLog"]
  TL --> NV["NvM"]
  U["MCAL, communication,<br/>calibration, drivers"] --> BS["neo_BswSrv<br/>locks, copy, FIFO"]
  U --> RS
  U --> ML
  classDef lib fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class MA,ML,RS,TL,BS lib
  class B,E,NV,U oth
```
*Two roles in one package: the left side runs once at the start, the right side is called by everybody all the time.*

##### Folder tree
| Module folder | Role | Open it for |
|---|---|---|
| `neo_Main` | Per-core entry and core barriers | What runs before `EcuM_Init`? |
| `neo_MemLay` | Memory layout, linker input, RAM initialisation | Where does this section go? |
| `neo_Reset` | Reset ids, reset request, history, exception vectors | Why did the ECU restart? |
| `neom_RstExtn` | Extension of the exception handling for particular devices | Device-specific additions |
| `neo_TrapLog` | Stores data about a trap and hands it to the NvM | What crashed? |
| `neo_BswSrv` | Locks, memory functions, FIFO, processor instructions | How do I protect this data? |
| `neo_BswLibAdapt` | Older header and function names, mapped to the modules above | Who still uses the old name? |
| `__NeoBswLib` | Package data only | – |

##### Files by role
- **Static C:** in all modules. `neo_MemLay` and `neo_Reset` have more generator code than C code.
- **Headers per processor family:** `neo_BswSrv`, `neo_Main` and `neo_Reset` have one private
  header per family, and callers see the same names. `neo_BswSrv`, `neo_MemLay` and `neo_Reset`
  also have files for simulation.
- **Generators:** Java with FreeMarker templates in `neo_MemLay`, `neo_Reset`, `neo_BswSrv`,
  `neo_TrapLog` and `neo_BswLibAdapt`. `neo_Main` and `neom_RstExtn` have none;
  the project adds hand-written C for them.
- **Device data:** JSON files with the memory of each supported device in `neo_MemLay`.

##### Configuration and generated output
| Module | Project files in `NeoConf/NeoBswLib` | Generated into `_neoout` |
|---|---|---|
| `neo_Main` | C file with the entry functions and the jump table, header, values | – |
| `neo_MemLay` | Values, the two inventories, placement lists | Linker headers, RAM init tables, report |
| `neo_Reset` | Values, one callback file | Reset tables, exception vectors, report |
| `neo_BswSrv` | Values | Configuration header, queues |
| `neo_TrapLog` | Values | Configuration, module description |
| `neom_RstExtn` | Values, C file and header | – |
| `neo_BswLibAdapt` | Values | Headers with the older names |

Two inputs cross a package border. The reset lists for `neo_Reset` come from
[NeoBootCtrl](01_NeoBootCtrl.md). The inventories of `neo_MemLay` feed the link steps.

##### Interfaces in and out
- **In:** the jump from the boot stage; exceptions of the cores; calls from other packages, for
  example `neo_ResetRequest` or a lock function.
- **Out:** the call of `EcuM_Init` at the end of each core entry; reset ids for other software; trap
  data for the NvM; linker input for the build. The EcuM itself takes the reset reason from the Mcu driver.
- **Hidden callers:** many modules reach `neo_BswSrv` through `SchM_Enter` and `SchM_Exit`. A search
  for the library name alone does not find them.

##### Scheduling
Mostly none: the entry code runs once, the services run in the context of the caller. `neo_TrapLog`
and `neo_Reset` are the exceptions. Each has an init step in the EcuM list and a cyclic process; the
one of the trap log writes in small steps.

##### AUTOSAR mapping
AUTOSAR has no module for most of this. The closest relations are:

| AUTOSAR | In the package |
|---|---|
| Start-up code before the EcuM (SWS_ECUStateManager 7.3.1) | `neo_Main` |
| MemMap sections | `neo_MemLay` places what they name |
| Reset reason of the Mcu driver | `neo_Reset` has finer ids |
| `Bmc` library for atomic access (SWS_BSWMulticoreLibrary 1) | `neo_BswSrv` has own functions |

**Not to be confused with** the libraries of
[cluster 17](../../17_AUTOSAR-Libraries/README.md):

| Package | Works on | Knows the hardware? |
|---|---|---|
| `NeoBswLib` | Memory, cores, interrupts, resets | Yes |
| `NeoSrvLibs` | Numbers: math, interpolation, bits (AUTOSAR library names) | Hidden from the caller |
| `NeoSrvPT` | Control functions for powertrain software | Hidden from the caller |

A simple test: a function that calculates belongs to cluster 17. A function that locks, places,
copies or restarts belongs here.

##### Related topics
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): entry, RAM init, resets, trap log
- [Compiler and Linker](../../../06_Compiler-and-Linker/README.md): from the inventory to the linker file
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): the service library in detail
- [Multicore and Variants](../../../14_Multicore-and-Variants/README.md): locks between cores

#### 4. Elsewhere
In a small project with an RTOS these jobs usually sit in four places: a start-up file, a linker script
written by hand, a fault handler and the critical-section macros of the RTOS.

### Summary Section
<!-- Written by me, from memory, after practising. -->
