---
id: ecu-os-and-scheduling-n-03-generated-kernel-and-headers
title: "The generated kernel and its headers"
kind: flow
packages: [NeoOs, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "5.1, 7.1, 7.10, 8.4" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_PostProcess.pl" }
    - { package: NeoOs, path: "NeoOs/Os/Os_SetupOSTool.bat" }
status: reviewed
---

# Cornell Notes

## Topic: The generated kernel and its headers

### Cue Column
- Which input file does the OS generator really read, and who copies it into place?
- What lands in `src_files/corepost`, `includes/corepost` and `module/corepost/libs`?
- Why does almost every OS service have its own C file?
- Which numbers in `Os_Cfg.h` let you check the configuration quickly?
- Is the kernel compiled from the generated C, or linked from a library?
- Which report does the OS generator write, and where?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    CFG["OS configuration values"] --> GEN["OS generator"]
    GEN --> H["headers: Os.h, Os_Cfg.h"]
    GEN --> C["kernel C: one file per service"]
    GEN --> LIB["kernel library"]
    H --> APP["every caller of the OS API"]
    LIB --> LINK["linker"]
    classDef os fill:#e0e0e0,stroke:#333
    class CFG,GEN,H,C,LIB os
```
*A static OS is a code generator plus a library: the headers are for callers, the library is for the linker.*

SWS_OS 5.1 leaves the code file structure to the vendor and names only one header: the
IOC generator's `Ioc.h`, which every IOC user includes; the API tables of chapter 8 (8.4)
give `Os.h` as the header through which the services are available. Since every object
is known in advance (SWS_OS 7.1), a generator can
specialise the kernel: it emits constant tables for tasks, ISRs, counters and schedule
tables, drops services that are not configured, and produces the IOC functions
(`Ioc.h`) for exactly the communication channels that exist (SWS_OS 7.10). The
generator idea in general is covered in the RTA-OS topic
([11_RTAOS](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md),
planned note *Generator and generated kernel*).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant PP as neo_OsArSchedExtn_PostProcess.pl
    participant OUT as _neoout exports
    participant GEN as rtaosgen 12.3.0
    participant GH as Green Hills compiler
    participant FS as _neogen and _neolog
    PP->>OUT: read AutoConf post-process data
    PP->>FS: write neo_OsShell_Cfg.h
    PP->>FS: copy OS and EcuC exports to os_postproc
    PP->>GEN: call with options file
    GEN->>FS: headers to includes/corepost
    GEN->>FS: kernel C and assembler to src_files/corepost
    GEN->>GH: compile kernel
    GH-->>GEN: objects
    GEN->>FS: RTAOS.a to module/corepost/libs
    GEN->>FS: Configuration Summary.html to _neolog
```
*One Perl post-process step drives the whole kernel generation in `corepost`; the OS tool even calls the compiler itself.*

##### Who calls the generator
The OS is generated in the build stage `corepost` by the post-process script of the
scheduling extension (`neo_OsArSchedExtn_PostProcess.pl`, "second part" of the OS
configuration). Its log, `_neolog/neobuild/module/corepost/os_postproc/neo_OsArSchedExtn_PostProcess.log`,
tells the story in order:

1. Read the post-process data that the configuration step left in
   `_neoout/neo_OsArSchedExtn_AutoConf_Postprocess.bin`, and the data-consistency
   configuration of the legacy message concept.
2. Write `neo_OsShell_Cfg.h` (about 170 KB) into `includes/corepost`.
3. Copy the two exports — OS values and EcuC values — from `_neoout` to
   `_neogen/neobuild/module/corepost/os_postproc`, the generator's project folder.
4. Write an options file `neo_OsShell_RTAOS.opt` and call `rtaosgen.exe` with it.

The options file lists the include folders of earlier stages (`rtegen`, `armemmap`,
`neortecfggen` and others), sends `*.h` to `includes/corepost`, `*.c` and `*.s` to
`src_files/corepost`, libraries to `module/corepost/libs` and the report to `_neolog`, and
asks for source output for debugging.

##### What comes out
| Output | Content |
|--------|---------|
| `includes/corepost/Os.h` (~1,500 lines) | Public API, types, task and ISR declarations |
| `includes/corepost/Os_Cfg.h` (~130 KB) | Object counts, ids, tick conversion macros per counter |
| `includes/corepost/Os_ConfigInterrupts.h` | Interrupt vector and priority set-up |
| `includes/corepost/Ioc.h` | IOC read/write and send/receive functions for the configured channels |
| `src_files/corepost/*.c` | 102 files, ~13.8 MB in total |
| `src_files/corepost/*.s` | 7 assembler files of the port: vectors, IRQ/FIQ entry, core init, set-jump, test-and-set, exception trap |
| `module/corepost/libs/RTAOS.a` | The compiled kernel (~1.6 MB) with a signature file |
| `_neolog/.../Configuration Summary.html` | The OS tool's own configuration report |

The C files fall into four groups. About 80 carry **one service each** —
`ActivateTask.c`, `ChainTask.c`, `StartScheduleTableRel.c`, `TerminateTask.c`,
`GetTaskMaxExecutionTime.c` … — so that a service the application never calls costs
nothing. Some 18 `Os_*.c` files hold **configuration data and port code**: `Os_Cfg.c`
(the biggest, ~290 KB), `Os_Cfg_Counters.c`, `Os_Cfg_HwCounters.c`, `Os_Cfg_KL.c`,
the ISR wrapper, core start, interrupt initialisation, the cross-core driver
`Os_CrossCore<Device>.c` and the vector table set-up. Five files implement the
**IOC**. Each file is large because the generator expands its internal headers inline
(about five per file), which makes it readable on its own in a debugger.

##### Library, not sources
The file list for the link (`_neogen/neobuild/module/corepost/filelist_corepost_gen_lib.lst`)
names only `libs/rtaos.a`, and the assembler list is empty. The OS tool compiles the
kernel itself with the Green Hills compiler (version 2023.1.4 in the log), so the link
takes the library; the C sources are there for debugging and review. `build.compile` does
not compile them a second time: neither compile list (`_prj_c_compilegroup.lst`,
`_neoos_c_compilegroup.lst`) contains a file from `src_files/corepost`. Strictly, the link
takes `_reduced_rtaos.a`, a copy of the library made in `build.compile.libgen` without
eight objects (see [OS generation](../../05_Code-Generation/01_learning/04_os_generation.md)):
the OS's own interrupt enable/disable and suspend/resume services, `Idle` and
`GetSpinlock`. The post-process script deletes the same eight C files after generation,
so that code uses the platform's own lock services. This also explains the
generated banner that recommends always using the generator for production code.

> [!WARNING]
> Never patch a file in `src_files/corepost`: it is not even what gets linked. Change the
> configuration and rebuild.

##### Quick checks in `Os_Cfg.h`
The `NEO_NUM_*` macros are a cheap way to confirm the configuration:
97 tasks, 55 ISRs (category 2 only), 12 resources (standard only), 6 counters,
3 alarms, 3 schedule tables, 12 applications, 6 cores, 0 events, 0 spinlocks,
13 trusted functions. Each counter also gets `OSTICKDURATION_<Counter>` and
`OS_TICKS2NS/US/MS_<Counter>` macros; the shell uses them to write offsets in
nanoseconds and let the preprocessor convert them to ticks.

##### Log information worth reading
The generator log also prints facts that are hard to find elsewhere: the number of
expiry points per schedule table (5, 1 and 12), the mapping of AUTOSAR cores to
physical cores (cores 0–5 on three clusters of two), that every ISR saves the
floating-point registers, and informational messages about IOC channels whose sender
and receiver are in the same OS-Application.

#### 3. Worked Example
Question: *does the kernel contain `WaitEvent`?* `src_files/corepost/WaitEvent.c`
exists, yet `OS_NUM_EVENTS` is 0. The file is generated, but with no extended task
no code path can reach it; since the library is linked selectively, the service
costs nothing at run time. A missing file does not prove the service was not generated:
the generator log lists `GetSpinlock.c` among its 110 C outputs, but the post-process
script deleted it with seven other interrupt and idle services, and their objects are
removed from the library copy that is linked. `ReleaseSpinlock.c` and `TryToGetSpinlock.c`
stay, although `OS_NUM_SPINLOCKS` is 0.

#### 4. Elsewhere
| Aspect | RTA-OS in the reference package | Open kernels |
|--------|---------------------------------|--------------|
| Generation | `rtaosgen` from ARXML, builds `RTAOS.a` | Trampoline `goil` from OIL; Erika RT-Druid |
| Granularity | One C file per service | Usually a few large files plus generated tables |
| Report | `Configuration Summary.html` | Generator listing or none |

**Related**
- [02 OS configuration values](02_os_configuration_values.md) · [06 Target port layer](06_target_port_layer.md) · [09 From schedule to configuration values](09_from_schedule_to_configuration_values.md)
- [From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md) — the `corepost` stage in the full build
- General: [RTA-OS topic](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
