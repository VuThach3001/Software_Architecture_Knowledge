---
id: ecu-startup-and-shutdown-n-08-starting-the-os
title: Starting the OS
kind: flow
packages: [NeoOs, NeoESM, NeoConf, NeoBswLib]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.4, 7.9.15, 7.9.31, 7.12, 8.4.25" }
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3, 7.3.2, 8.3.2.3" }
  code:
    - { package: NeoESM, path: "NeoESM/EcuM", symbols: [EcuM_Prv_StartOS, EcuM_StartupTwo] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c", symbols: [StartupHook] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Starting the OS

### Cue Column
- What does `StartOS` do on a multicore system, and where does it synchronise the cores?
- What is an application mode, and which ones does this project define?
- Which task runs first after power-on, and what does the init task chain look like?
- Where is `EcuM_StartupTwo` called, and how does that differ from the standard?
- Why are the slow cyclic tasks given different start offsets?
- What is the idle hook for?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Master core"] -->|"StartCore"| S["Slave cores"]
  M --> SO["StartOS(AppMode)"]
  S --> SO
  SO --> Y1["Sync 1"]
  Y1 --> H["StartupHook, app hooks"]
  H --> Y2["Sync 2"]
  Y2 --> A["Autostart objects of AppMode"]
  classDef os fill:#e0e0e0
  class M,S,SO,Y1,H,Y2,A os
```
*`StartOS` meets all cores twice; between the meetings the hooks run, after the second the autostart objects of the mode start.*

`StartOS(AppMode)` hands the core to the operating system and never returns. On a
multicore system it is called on every core that the master activated with `StartCore`
(SWS_OS 8.4.25). The OS then synchronises all cores **twice**: once before the global
`StartupHook`, and once more before scheduling begins (SWS_OS 7.9.4,
`SWS_Os_00579`/`00580`). The **application mode** passed to `StartOS` decides which
tasks, alarms and schedule tables start automatically (7.9.15, 7.9.31); this way one
image can start differently, for example in a normal drive mode or a calibration mode.
Hooks run in a fixed order: the global start-up hook, then per-application start-up
hooks (7.12).

On the EcuM side, `StartOS` is the last step of StartPreOS. The STARTUP phase then
continues in StartPostOS with `EcuM_StartupTwo`, which the standard expects to be the
first call of an **autostarted task** (SWS_ECUStateManager 7.3, 8.3.2.3). The general
OS concepts are in `09_OS-and-Scheduling` and in `02_Software/19_AUTOSAR/07_Mode-Management`.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  autonumber
  participant HW as Reset and boot chain
  participant M as neo_Main_Core0
  participant E as EcuM (master core)
  participant S as Slave cores
  participant OS as OS (RTA-OS)
  participant T as First tasks
  HW->>M: master core starts in its entry function
  M->>M: stack, RAM and reset information
  M->>E: EcuM_Init
  E->>S: StartCore for each slave
  E->>E: DriverInitOne (list of the master)
  S->>S: DriverInitOne (own lists)
  E->>OS: StartOS(NEO_POWERTRAIN_OPERATION)
  S->>OS: StartOS on every core
  OS->>OS: sync 1, then StartupHook
  OS->>E: EcuM_StartupTwo from StartupHook
  OS->>OS: OS-application startup hooks, sync 2
  OS->>T: autostart the first init task
  T->>T: init task chain, then cyclic rasters
```
*Power-on to the first task: everything before step 7 runs without the OS; `EcuM_StartupTwo` runs inside the start-up hook, before any task.*

![Nine steps from power-on through boot stage, per-core entry, EcuM and OS start to the first task](assets/08_starting_the_os-power-on-to-first-task.svg)
*The same path as an animation: steps 7 to 9 are this note.*

##### `StartOS` and the application modes
The OS is RTA-OS from the `NeoOs` package (see the [NeoOs atlas page](../../18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)).
`EcuM_Prv_StartOS` calls `StartOS` with the default application mode from the EcuM
post-build data (`_neoout/EcuM_PBcfg.c`): `NEO_POWERTRAIN_OPERATION`. The OS configuration
`NeoConf/NeoOs/Os/Os_EcucValues.arxml` defines three modes:

| Application mode | Autostart task | Use |
|---|---|---|
| `NEO_POWERTRAIN_OPERATION` | the first init task, `NeoTask_C<n>_Q1_Ini` | Normal operation (default) |
| `NEO_CALIBRATION_WAKEUP` | the init task of this mode, `NeoTask_C<n>_Q1_CalWup_Ini` | Calibration access with the engine off |
| `OSDEFAULTAPPMODE` | — | Required by the standard |

The EcuM calls the hook `EcuM_SwitchOsAppMode` just before `StartOS`. It is the place where a
project can choose another mode. The choice must be made for the whole ECU: all cores that name
a mode must name the same one. A core may also pass `DONOTCARE` and then takes the mode of the
others (`SWS_Os_00608`, `SWS_Os_00609`). The OS compares the modes at the first
synchronisation point.

##### Where `EcuM_StartupTwo` runs
`NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c` defines the global `StartupHook`, which
calls `EcuM_StartupTwo()`. The start-up hooks per OS-Application are named
`StartupHook_NeoApp_<core>_<partition>_1`. So StartPostOS runs inside the OS
start-up, after the first synchronisation and before scheduling. This deviates from the
standard (which wants an autostarted task) but has one clear advantage: BswM and the
schedule manager are initialised on every core before *any* task can run (note 09).

> [!NOTE]
> OS objects are named by core and partition. In the invented training project below, `NeoApp_X_Q_1` is the first
> OS-Application of partition `Q` on core X, and `NeoTask_CX_Q1_Ini` is a task of this OS-Application
> ([task naming](../../09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md)).

##### The first task and the init chain
In normal mode one init task starts automatically. The type *init* means: its
processes (functions configured into it) run once. It runs
init processes and then activates the next task, forming a chain across cores. The picture shows the chain of the
**invented** training project from [OS configuration values](../../09_OS-and-Scheduling/01_learning/02_os_configuration_values.md):

```mermaid
flowchart LR
  A["NeoTask_CX_Q1_Ini (12)"] --> B["NeoTask_CZ_Q1_Ini (2)"]
  B --> C["NeoTask_CY_Q1_Ini (6)"]
  C --> H["Cyclic rasters start"]
  classDef os fill:#e0e0e0
  class A,B,C,H os
```
*Init work is chained task by task (invented process counts in brackets), so only one init step is active at a time and the cyclic rasters start only after the chain ends.*

You find the real counts of a project in `_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt`.
An engine-synchronous init task (`NeoTask_SyncIni`) follows its own chain.

##### Starting the rasters without a load peak
`neo_OsShell_LastIniTaskProc` runs near the end
of the chain and sets the start counters of the slow rasters so they do not all fire in
the same slot. In the training project, with slots of 10 ms, they are 1 for the 20 ms raster, 2 for 100 ms and 4 for
1000 ms. The first runs are then in the slots 1, 2 and 4, and later runs never meet either
([processes and rasters](../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)).

When no task is ready, the OS calls the idle hook `Os_Cbk_Idle`. A project can use it to
measure idle time or to put the core into a light sleep.

#### 3. Worked Example
A function that must run once after all BSW is up but before the cyclic rasters: configure
it as a process of an init task. It then runs
after `EcuM_StartupTwo` (BswM and SchM ready), with OS services available, and before
the cyclic rasters start. A function in the `DriverInitOne` list instead would run
without the OS.

#### 4. Elsewhere

| Item | AUTOSAR standard | Reference package |
|---|---|---|
| `EcuM_StartupTwo` caller | First call of an autostart task | Global `StartupHook` |
| Default app mode | `OSDEFAULTAPPMODE` | `NEO_POWERTRAIN_OPERATION` |
| First task | Any autostart task | One init task, then a chain across cores |
| Raster start | Alarm offsets in the configuration | Offsets set at the end of the init chain |
| FreeRTOS (comparison) | — | `vTaskStartScheduler()`, no modes; init done before or in a first task |

**Related**
- [OS and scheduling](../../09_OS-and-Scheduling/README.md), [NeoOs atlas page](../../18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)
- [07 State manager init lists](07_state_manager_init_lists.md), [09 Startup two and mode manager](09_startup_two_and_mode_manager.md)
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
