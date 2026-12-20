---
id: ecu-os-and-scheduling-n-01-os-package-tour
title: "OS package tour: where the scheduler's parts live"
kind: concept
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1, 7.9, 7.11" }
  code:
    - { package: NeoOs, path: "NeoOs", symbols: [StartOS] }
    - { package: NeoConf, path: "NeoConf/NeoOs" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell" }
status: reviewed
---

# Cornell Notes

## Topic: OS package tour: where the scheduler's parts live

### Cue Column
- In which three places does OS material of the reference package live?
- Which tool generates the kernel, and which version of it and of the target port is pinned?
- What does each `NeoOs` module contribute to *scheduling* (not only to the OS)?
- Where is the schedule specification, and which module reads it?
- Which parts are hand-written, which are generated, and in which build stage?
- Why is the kernel source not in the package at all?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph APP["Application and BSW code"]
        P["processes and runnables"]
    end
    subgraph RTE["RTE"]
        TB["task bodies: one C file per OS task"]
    end
    subgraph OS["AUTOSAR OS"]
        K["kernel: scheduler, counters, schedule tables"]
        H["hooks and callbacks"]
    end
    HW["timers and interrupt controller"]
    HW -->|"interrupts"| K
    K -->|"dispatches"| TB
    TB -->|"calls in order"| P
    K --> H
    classDef app fill:#cfe8ff,stroke:#333
    classDef rte fill:#ffe4b3,stroke:#333
    classDef os fill:#e0e0e0,stroke:#333
    class P app
    class TB rte
    class K,H os
```
*Read it bottom-up: a timer interrupt wakes the kernel, the kernel dispatches a task, and the task body calls processes in a fixed order.*

AUTOSAR OS is a static, priority-based kernel inherited from OSEK: every task, ISR,
counter, alarm and schedule table is declared at configuration time and turned into
constant tables, so nothing is created while the engine runs (SWS_OS 7.1). The
multicore chapter adds per-core scheduling and start-up (SWS_OS 7.9), and the
scalability classes decide which protection features exist (SWS_OS 7.11). The kernel
only *switches* tasks; *what* a task does is decided elsewhere. In an AUTOSAR ECU that
"elsewhere" is the RTE, which writes the task bodies. The general picture of this
kernel family is in the RTA-OS topic
([11_RTAOS](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md)).

#### 2. In the Reference Package

```mermaid
flowchart LR
    subgraph PKG["Package NeoOs (shipped, read-only)"]
        OSM["Os: definitions, tool set-up"]
        PORT["target ports: scripts"]
        SHELL["neo_OsShell"]
        EXT["neo_OsArSchedExtn"]
        MEAS["neo_OsMeasmt, neo_MultiStackTrace"]
    end
    subgraph CONF["Project configuration"]
        OSV["NeoConf/NeoOs/Os: OS values"]
        SCH["NeoConf/NeoOsShell: schedule file"]
        SHC["NeoConf/NeoOs/neo_OsShell: hooks, modes"]
    end
    subgraph OUT["Build output"]
        FWD["_neofwd and _neoout: exports, report"]
        BODY["rtegen: task bodies"]
        KERN["corepost: kernel"]
    end
    SCH --> EXT
    OSV --> EXT
    EXT --> FWD
    FWD --> BODY
    FWD --> KERN
    PORT --> KERN
    classDef os fill:#e0e0e0,stroke:#333
    classDef rte fill:#ffe4b3,stroke:#333
    class OSM,PORT,SHELL,EXT,MEAS,KERN os
    class BODY rte
```
*The schedule file and the OS values meet in the scheduling extension; everything to the right of it is generated.*

##### Three places
The OS of the reference package is spread over three places, and most confusion comes
from looking in the wrong one.

| Place | What it holds | Written by |
|-------|---------------|------------|
| `NeoOs/` | Parameter definitions, generator code (Java, FreeMarker templates), static C of the shell and measurement, scripts that start the OS tool | Platform supplier; never edited in a project |
| `NeoConf/NeoOs/<Module>/`, `NeoConf/NeoOsShell/` | Project values: the OS configuration, hook and mode C files, the schedule specification | The project integrator |
| `_neofwd`, `_neoout`, `_neogen/neobuild/filegroup/...` | Forwarded values, exports, reports, task bodies and the kernel | Generators during the build |

The kernel itself is **not** stored anywhere in the package. The OS tool (ETAS RTA-OS)
generates it in every build from the configuration, so the package only has to pin the
tool and port versions.

##### What each module adds to scheduling
| Module | Scheduling role |
|--------|-----------------|
| `Os` | Pins RTA-OS 12.3.0 (`RTAOSTool_12_3_0.bat`, called by `Os_SetupOSTool.bat`); error-hook templates; trust header |
| `neo_Os<Device>R52GHS` | Port 5.0.7 for the six Cortex-R52 cores: scripts that run the generator (`rtaosgen`) and the configuration GUI (`rtaoscfg`) — note 06 |
| `neo_Os<Device>M4GHS` | Port 2.0.4 for the Cortex-M4 co-core, same two scripts |
| `neo_OsArSchedExtn` | Reads the schedule specification, merges it with the OS values, exports OS and RTE configuration, writes wrappers, counters and a report — notes 08, 09, 15 |
| `neo_OsShell` | Hardware-counter drivers, cross-core interrupt driver, hooks, mode handling, activation of slow rasters — notes 06, 13 |
| `neo_OsMeasmt`, `neo_MultiStackTrace`, `neo_SwTrace` | Run time, core load and stack measurement, trace — note 14 |
| `neo_FrOsSync` | Lets the system timer follow FlexRay time |

(`<Device>` stands for the microcontroller family name.)

##### Generated, and when
Three build steps touch the OS. During the **BSW configuration process** the
scheduling extension turns the schedule file into configuration values and writes
its exports to `_neoout`. In the **`rtegen`** stage the RTE generator writes one task body
per OS task to `_neogen/neobuild/filegroup/src_files/rtegen` (generated by ETAS RTA-RTE 12.2.1,
as the file banners say). In **`corepost`** the OS generator reads the exported OS
configuration and writes about 110 kernel files to `src_files/corepost` and four OS
headers to `includes/corepost` (note 03). The generated kernel announces AUTOSAR
interface version 4.5.0 in its version macros, which is the classic release number
behind R19-11.

> [!NOTE]
> The project never edits a kernel file. A change to scheduling is a change to the
> schedule file, the OS values or the shell configuration, followed by a rebuild.

##### What is hand-written in the project
Only a few files: the OS values (`Os_EcucValues.arxml`, about 1.2 MB), the schedule
specification (`neo_osarschedextn_schedcfg.neosched`, about 400 KB), and two C files
of the shell with their headers: `neo_OsShell_Hooks_Cfg.c` (global and per-OS-Application
start-up and shutdown hooks, the error hook, the idle callback and the per-core
shutdown processes) and `neo_OsShell_ModeM_Cfg.c` (mode handling, slow-raster
activation, shutdown sequence). Everything else in the OS chain is generated.

#### 3. Worked Example
Follow one task, `NeoTask_C1_Q1_2ms`, through the three places.

1. **Configuration.** `NeoConf/NeoOs/Os/Os_EcucValues.arxml` declares it with priority 10,
   one activation, full preemption, owned by `NeoApp_1_Q_1` (core 1).
2. **Schedule.** The schedule file lists what it runs: about 30 entries, some named
   processes and some AUTOSAR events, between start and end markers of the application
   section (note 08).
3. **Export.** The scheduling extension adds a period of 2 ms to the task (as
   `OsTaskPeriod`) in `_neoout/neo_OsArSchedExtn_OsConfigExport_EcucValues.arxml`, which
   is what the OS tool really reads (note 09).
4. **Body.** `_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_2ms.c` (330 lines) calls
   each runnable between RTE start and return hooks (note 10).
5. **Kernel.** `Os_Cfg.c` in `corepost` holds the task's control data; the schedule table
   `NeoTable_Drv` activates it every 2 ms (note 07).

#### 4. Elsewhere
| Need | Reference package | Open alternative |
|------|-------------------|------------------|
| Static AUTOSAR/OSEK kernel | RTA-OS, generated per build | Erika Enterprise, Trampoline (generated from OIL/ARXML) |
| Schedule of legacy functions | `.neosched` + scheduling extension | A YAML/TOML table plus a small Python generator |
| Task bodies | RTA-RTE | Generated or hand-written `TASK()` functions |
| Measurement | `neo_OsMeasmt` + T1 | Kernel hooks plus a trace tool (e.g. Percepio Tracealyzer) |

The split stays the same with any tool: a kernel that switches, a schedule that says
what runs where, and a generator that joins the two.

**Related**
- [NeoOs atlas page](../../18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md) — the package as a whole
- [From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md) — where `corepost` sits in the build
- [02 OS configuration values](02_os_configuration_values.md) · [08 Schedule specification file](08_schedule_specification_file.md)
- General: [RTA-OS topic](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
