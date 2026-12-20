---
id: ecu-os-and-scheduling-n-13-init-shutdown-and-special-tasks
title: "Init, shutdown and special tasks"
kind: flow
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.4, 7.9.7, 7.9.12, 7.9.31, 7.12, 10.2.32" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c", symbols: [neo_OsShell_LastIniEndTaskProc, neo_OsShell_ReIniModeM_Proc, neo_OsShell_Sync1Shutdown, neo_OsShell_Sync2Shutdown, neo_OsShell_TriggerBg_Proc] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c", symbols: [ShutdownHook] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsAppMode, OsTaskAutostart] }
status: reviewed
---

# Cornell Notes

## Topic: Init, shutdown and special tasks

### Cue Column
- Which task starts first, and how does init travel across cores?
- When does the drive schedule table start?
- What changes between pre-drive, drive and post-drive, and which tasks do the switch?
- How does the ECU shut down without calling `ShutdownOS`?
- How do background tasks keep running if they terminate?
- Which tasks are activated by events rather than time?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> Init: StartOS, autostart NeoTask_C1_Q1_Ini
    Init --> PreDrive: init chain ends, NeoTable_Drv starts
    PreDrive --> Drive: NeoTask_C2_Q1_IniDrv with application off
    Drive --> PostDrive: flag change only
    PostDrive --> PreDrive: flag change only
    PostDrive --> Drive: NeoTask_C2_Q1_ReIni, then NeoTask_C2_Q1_IniDrv, application off
    PreDrive --> Shutdown: shutdown tasks on every core
    Drive --> Shutdown
    PostDrive --> Shutdown
    Shutdown --> [*]: NeoTable_Shutdown, ECU state manager switches off
```
*Operating modes of the OS shell: init runs once as a task chain; the drive modes change at runtime; shutdown replaces the drive schedule by its own table.*

The OS starts with an *application mode* chosen at `StartOS`; tasks and schedule tables
can be marked to start automatically in a mode (SWS_OS 7.9.31, 10.2.32). On a
multicore ECU every core calls `StartOS` with the same mode and the cores synchronise
before the first task runs (SWS_OS 7.9.4). `ChainTask` ends one task and activates the
next, also on another core (SWS_OS 7.9.12). Shutdown is either per core or for all cores
together, with shutdown hooks (SWS_OS 7.9.7, 7.12). The reference package uses the
first three mechanisms and replaces the fourth by its own sequence.

#### 2. In the Reference Package

##### Two application modes, one autostart task each
| Application mode | Autostart task | Used for |
|------------------|----------------|----------|
| `NEO_POWERTRAIN_OPERATION` | `NeoTask_C1_Q1_Ini` | normal operation |
| `NEO_CALIBRATION_WAKEUP` | `NeoTask_C0_Q1_CalWup_Ini` | calibration access with the engine off |

No schedule table starts automatically. How the mode is chosen belongs to the start-up
topic ([08 Startup and shutdown](../../08_Startup-and-Shutdown/README.md)).

##### The init chain
```mermaid
flowchart LR
    I1["NeoTask_C1_Q1_Ini (core 1)"] --> I0["NeoTask_C0_Q1_Ini (core 0)"]
    I0 --> I2["NeoTask_C2_Q1_Ini (core 2)"]
    I2 --> C0["NeoTask_C0_C1_Ini (core 0)"]
    C0 --> I5["NeoTask_C5_Q1_Ini (core 5)"]
    I5 --> E1["NeoTask_C1_Q1_IniEnd (core 1)"]
    E1 --> E0["NeoTask_C0_C1_IniEnd (core 0)"]
    E0 -->|"end hook: start table in 50 µs"| T["NeoTable_Drv"]
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class I1,I0,I2,C0,I5,E1,E0 svc
    class T os
```
*Init is one chain of `ChainTask` calls that hops between cores, so init steps never overlap.*

All init tasks have priority 0. The chain guarantees order across cores without
spinlocks: each step starts only when the previous one has finished. Cores 3 and 4
have no init task of their own. `NeoTask_C5_Q1_Ini` runs `neo_OsShell_LastIniTaskProc`,
which sets the start values of the long-period counters (note 07). The end hook of
`NeoTask_C0_C1_IniEnd` runs `neo_OsShell_LastIniEndTaskProc`, which starts
`NeoTable_Drv` relative, 50 µs from now; a comment insists it must be the last
init step.

##### Drive modes and re-initialisation
After init the shell is in pre-drive. A request to change mode lands in
`neo_OsShell_SwitchTasklist`, which activates `NeoTask_ReIniModeM` (priority 0). Its
process compares the requested mode with the current one:

- pre-drive → drive: switch the application part off, wait until no core is inside an
  application section (per-core flags set by `Asw_Enter`, note 10), run the
  non-preemptive `NeoTask_C2_Q1_IniDrv` and wait for it, switch the application on;
- post-drive → drive: the same, but `NeoTask_C2_Q1_ReIni` runs first, then
  `NeoTask_C2_Q1_IniDrv`;
- drive → post-drive and post-drive → pre-drive: only the state and a hook.

##### Shutdown without `ShutdownOS`
`ShutdownHook` exists only so that the kernel links; a comment states that neither
`ShutdownOS` nor `ShutdownAllCores` is used. Instead:

1. The mode manager activates `NeoTask_C<n>_Q1_Shutdown` (priority 20) on each core.
2. The shutdown task runs `neo_OsShell_Sync1Shutdown`. On the core where shutdown
   begins (the core of `NeoTask_ReIniModeM`) it stops `NeoTable_Drv` and activates
   the other cores' shutdown tasks; every core then waits for all the others.
   Because priority 20 is above every raster, all lower work on that core stalls.
3. `neo_OsShell_Sync2Shutdown`: the core that owns `NeoTask_C0_Q1_Shutdown_10ms` (core 0)
   waits 1 ms for a last drive-table interrupt, starts `NeoTable_Shutdown`, and hands
   over to the ECU state manager to switch off. The other cores loop, serving the
   watchdog every 10 ms, until power is gone.

The shutdown table's single expiry point activates `NeoTask_C0_Q1_Shutdown_10ms` (22)
on core 0 every 10 ms. `NeoTask_C0_Q1_Shutdown_Seq` (21) lists the same two state-manager
switch-off calls that `neo_OsShell_Sync2Shutdown` already makes directly; no C source
in the package activates it.

> [!WARNING]
> Shutdown stalls lower-priority tasks mid-way instead of terminating them. Code that
> must finish (e.g. non-volatile writes) has to run in the shutdown tasks themselves.

##### Background tasks
One `NeoTask_C<n>_Q1_Bg` per core plus `NeoTask_C1_C1_neo_Dme_Bg`, all priority 0. They are
basic tasks that run their list and terminate. `neo_OsShell_TriggerBg_Proc`, called in
`NeoTask_C5_Q1_1ms`, re-activates each one that is `SUSPENDED`, so background work
restarts at most once per millisecond and never piles up.

##### Event-activated tasks
| Task | Priority, activations | Activated by |
|------|----------------------|--------------|
| `NeoTask_Event_SFD` | 7, 9, non-preemptive | RTE mode switches (state manager and secure diagnostics modes) |
| `NeoTask_C5_Q1_OI` | 9, 40 | 52 RTE events: 4 data-received events, the rest operation-invoked events of crypto, authentication and key-management components |
| `NeoTask_DSM_Clear`, `NeoTask_DSM_Reini` | 1 and 0; 1 and 2 | diagnostic management code (clear fault memory, re-init) |
| `Neo_FrSyncnJob1..3_Task` | 9, 2 | FlexRay synchronised jobs |
| `NeoTask_RailP_AdcSync` | 13, 1 | rail-pressure sampling |

#### 3. Worked Example
Calibration wake-up: `NeoTask_C0_Q1_CalWup_Ini` autostarts; the calibration package
starts `NeoTable_CalWup` (50 µs delay). Its 10 ms point starts
`NeoTask_C0_Q1_CalWup_10ms`, which chains through twelve tasks — 0Q1, 0C1, 1C1, 1Q1, 2C1,
2Q1, 3C1, 3Q1, 4A1, 4Q1, 5A1, 5Q1 — visiting every OS-Application once per cycle.

#### 4. Elsewhere
| Phase | Reference package | Textbook AUTOSAR |
|-------|-------------------|------------------|
| Init order | `ChainTask` across cores | EcuM init lists + BswM rules |
| Start of periodic work | table started by last init step | autostart schedule table |
| Shutdown | own tasks, sync points, state manager | `ShutdownAllCores` + hooks |
| Background | re-activated basic tasks | idle loop or extended task with `WaitEvent` |

**Related**
- [07 Processes and rasters](07_processes_and_rasters.md) · [10 Generated task bodies](10_generated_task_bodies.md) · [05 OS applications per core](05_os_applications_per_core.md)
- [Startup and shutdown](../../08_Startup-and-Shutdown/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
