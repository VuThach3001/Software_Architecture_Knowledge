---
id: ecu-os-and-scheduling-n-13-init-shutdown-and-special-tasks
title: "Init, shutdown and special tasks"
kind: flow
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6.2, 7.9.4, 7.9.7, 7.9.12, 7.9.31, 10.2.32" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c", symbols: [neo_OsShell_LastIniEndTaskProc, neo_OsShell_ReIniModeM_Proc, neo_OsShell_TriggerBg_Proc] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsAppMode, OsTaskAutostart] }
status: reviewed
---

# Cornell Notes

## Topic: Init, shutdown and special tasks

### Cue Column
- Which task starts first, and how does init travel across cores?
- When does the drive schedule table start?
- What changes between pre-drive, drive and post-drive, and which tasks do the switch?
- What does AUTOSAR say about shutdown on several cores, and which building blocks take part here?
- How do background tasks keep running if they terminate?
- Which tasks are activated by events rather than time?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> Init: StartOS, autostart the first init task
    Init --> PreDrive: init chain ends, NeoTable_Drv starts
    PreDrive --> Drive: IniDrv task with application off
    Drive --> PostDrive: flag change only
    PostDrive --> PreDrive: flag change only
    PostDrive --> Drive: ReIni task, then IniDrv task, application off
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
next, also on another core (SWS_OS 7.9.12). For shutdown the standard describes one
sequence for all cores together, with hooks and a synchronisation point (SWS_OS 7.9.7).

#### 2. In the Reference Package

##### Two application modes, one autostart task each
| Application mode | Autostart task | Used for |
|------------------|----------------|----------|
| `NEO_POWERTRAIN_OPERATION` | `NeoTask_C<n>_Q1_Ini` of the first core in the init chain | normal operation |
| `NEO_CALIBRATION_WAKEUP` | `NeoTask_C<n>_Q1_CalWup_Ini` | calibration access with the engine off |

No schedule table starts automatically. How the mode is chosen belongs to the start-up
topic ([08 Startup and shutdown](../../08_Startup-and-Shutdown/README.md)).

##### The init chain
```mermaid
flowchart LR
    I1["NeoTask_CX_Q1_Ini (core X)"] --> I2["NeoTask_CZ_Q1_Ini (core Z)"]
    I2 --> I0["NeoTask_CY_Q1_Ini (core Y)"]
    I0 -->|"end hook: start table after a short delay"| T["NeoTable_Drv"]
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class I1,I0,I2 svc
    class T os
```
*The init chain of the invented training project (note 02): `ChainTask` calls hop between the cores, so init steps never overlap.*

All init tasks have priority 0. The chain guarantees order across cores without
spinlocks: each step starts only when the previous one has finished. A project can use more steps, for example
an `Ini` and an `IniEnd` task per core, and a core without own init work needs no init task. At the end of the
chain the shell runs two processes. `neo_OsShell_LastIniTaskProc` sets the start values of the long-period
counters (note 07). `neo_OsShell_LastIniEndTaskProc` starts `NeoTable_Drv` relative, a short time from now. It
must be the last init step, because from then on the rasters run.

##### Drive modes and re-initialisation
After init the shell is in pre-drive. A request to change mode lands in
`neo_OsShell_SwitchTasklist`, which activates `NeoTask_ReIniModeM` (priority 0). Its
process compares the requested mode with the current one:

- pre-drive → drive: switch the application part off, wait until no core is inside an
  application section (per-core flags set by `Asw_Enter`, note 10), run the
  non-preemptive `IniDrv` task and wait for it, switch the application on;
- post-drive → drive: the same, but the `ReIni` task runs first, then
  the `IniDrv` task;
- drive → post-drive and post-drive → pre-drive: only the state and a hook.

##### Shutdown by own tasks
AUTOSAR's synchronised shutdown starts with one call of `ShutdownAllCores`. Each core runs
the shutdown hooks of its OS-Applications, all cores meet at a synchronisation point, and
then every core runs the global hook. The integrator must finish all preparation *before*
the call, for example with the ECU state manager (SWS_OS 7.9.7.1).

The reference package gives the shutdown phase to tasks of its own. The building blocks are:

| Building block | Role |
|----------------|------|
| `NeoTask_C<n>_Q1_Shutdown`, one per core | takes over the core; its priority is above every raster |
| processes in `neo_OsShell_ModeM_Cfg.c` | let the cores meet at synchronisation points |
| `NeoTable_Shutdown` | replaces `NeoTable_Drv` as the time base |
| ECU state manager | switches the ECU off at the end |

The steps inside this sequence belong to the safety concept and are left out here on purpose.

> [!NOTE]
> A task with a higher priority interrupts the others but does not end them. AUTOSAR can
> terminate a complete OS-Application (SWS_OS 7.6.2), but has no service that ends one
> foreign task. So plan work that must be finished before power-off, such as non-volatile
> writes, as a part of the shutdown phase.

##### Background tasks
One `NeoTask_C<n>_Q1_Bg` per core with the lowest priority, 0. They are
basic tasks that run their list and terminate. `neo_OsShell_TriggerBg_Proc`, called in
a fast periodic task, re-activates each one that is `SUSPENDED`, so background work
restarts at most once per period of that task and never piles up.

##### Event-activated tasks
| Task | Activated by |
|------|--------------|
| `NeoTask_Event_ModeSwitch` (non-preemptive) | RTE mode switches |
| a task with the role `OI`, `NeoTask_C<n>_Q1_OI` | RTE events: mostly operation-invoked events (a client calls a server), also data-received events |
| `NeoTask_DSM_Clear`, `NeoTask_DSM_Reini` | diagnostic management code (clear fault memory, re-init) |
| `NeoTask_FrSyncnJob1` and its siblings | FlexRay synchronised jobs |

Events can come in bursts. So these tasks often have an activation limit above 1: the OS then
queues the requests instead of refusing them.

#### 3. Worked Example
Calibration wake-up: the `CalWup_Ini` task autostarts; the calibration package
starts `NeoTable_CalWup`. A point of this table starts
a periodic `CalWup` task, which chains from task to task and visits every OS-Application once per cycle.
If the training project had this mode, its four OS-Applications would give a chain of four tasks: XQ1, YQ1,
YC1, ZQ1. Each step needs one `ChainTask` call, so there are three calls, and the last task ends with
`TerminateTask`.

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
