---
id: ecu-startup-and-shutdown-n-11-shutdown-and-after-run
title: Shutdown and after-run
kind: flow
packages: [SysB, SysA, ESM, EbOs, Mem, WdgS, Conf]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.4, 7.4.1, 7.4.2, 7.7, 8.3.2.4, 8.6.3.1, 8.6.3.2, 8.6.3.3" }
    - { release: R19-11, document: SWS_OS, section: "7.9.7, 7.9.18" }
  code:
    - { package: SysB, path: "SysB/rba_SyC_States", symbols: [rba_SyC_PrepareEcuReset] }
    - { package: ESM, path: "ESM/EcuM", symbols: [EcuM_OnGoOffOne, EcuM_OnGoOffTwo, EcuM_AL_SwitchOff] }
    - { package: Conf, path: "Conf/EbOs/rba_OsShell", symbols: [rba_OsShell_SetWdogShutDown] }
status: draft
---

# Cornell Notes

## Topic: Shutdown and after-run

### Cue Column
- What are OffPreOS and OffPostOS in the standard, and how is the OS shut down there?
- Which phases does the after-run go through in this project?
- Which tasks run once the ECU has decided to shut down?
- Where are `NvM_WriteAll` and the main relay handled?
- Why is the OS never shut down here, and how does the ECU really switch off?
- What happens if terminal 15 comes back during the shutdown?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Ignition off"] --> AR["After-run: store, diagnose"]
  AR --> P1["OffPreOS: OnGoOffOne, BswM and SchM deinit"]
  P1 --> SD["ShutdownOS"]
  SD --> P2["OffPostOS: OnGoOffTwo"]
  P2 --> TG{"Shutdown target"}
  TG -->|"OFF"| SO["AL_SwitchOff"]
  TG -->|"RESET"| RE["AL_Reset"]
  classDef svc fill:#e6d9ff
  classDef os fill:#e0e0e0
  class AR,P1,P2,TG,SO,RE svc
  class T,SD os
```
*The standard's shutdown mirrors start-up: a part with the OS, the OS shutdown, a part without it, then the target.*

The standard's SHUTDOWN phase mirrors start-up (SWS_ECUStateManager 7.4). **OffPreOS**
(7.4.1) runs while the OS is still up: `EcuM_OnGoOffOne`, `BswM_Deinit`, `SchM_Deinit`,
a check for pending wakeups, then `ShutdownOS` (or `ShutdownAllCores` on multicore,
SWS_OS 7.9.7). The OS calls the `ShutdownHook`, which calls `EcuM_Shutdown`. **OffPostOS**
(7.4.2) runs without the OS: `EcuM_OnGoOffTwo`, then `EcuM_AL_Reset` or
`EcuM_AL_SwitchOff`, depending on the **shutdown target** (OFF, RESET or SLEEP, 7.7).
Saving data (`NvM_WriteAll`) is done before, in the UP phase, when the BswM decides
the ECU may go down.

Before any of that comes the **after-run**: a period after "ignition off" in which the
ECU stays powered to finish work (note 10). The shutdown proper begins only when all
users release it.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant SC as rba_SyC_States
  participant RTE as RTE
  participant OS as OS shell
  participant EM as EcuM
  participant HW as Relay and power
  SC->>SC: DRIVE to POSTDRIVE (T15 off)
  SC->>SC: after-run phases, then WAIT
  SC->>RTE: Rte_Stop (enter PREPARE_SHUTDOWN)
  SC->>EM: EcuM_OnGoOffOne (enter SHUTDOWN)
  SC->>OS: switch to shutdown task list
  OS->>OS: per core: disable interrupts, sync, shutdown hooks
  OS->>OS: OS_0Q1_Shutdown_10ms_Task checks wakeups
  OS->>EM: OS_0Q1_Shutdown_Seq_Task runs EcuM_OnGoOffTwo
  EM->>EM: NvM_WriteAll, EEPROM, crypto deinit
  OS->>EM: EcuM_AL_SwitchOff
  EM->>HW: open main relay, rba_SyC_PowerOff
  HW-->>OS: power drops (or watchdog resets)
```
*The OS keeps running until the power is gone: OffPostOS work runs in an OS task, not after `ShutdownOS`.*

##### The after-run
POSTDRIVE has its own sub-state machine in `rba_SyC_States`:

```mermaid
stateDiagram-v2
  direction LR
  [*] --> Init
  Init --> DiagnosisBegin
  DiagnosisBegin --> StorageBegin
  StorageBegin --> Prolong
  Prolong --> Network: no prolonger set
  Network --> DiagnosisEnd: network released
  DiagnosisEnd --> StorageEnd
  StorageEnd --> Delay
  Delay --> Finished
  Network --> Prolong: callback jumps back
  Finished --> [*]
```
*Diagnosis and storage get a "begin" and an "end" slot around the prolong and network phases; network callbacks may send it back.*

Users hold the phases with prolonger bits (note 10), and timeouts are logged in NvM.
After POSTDRIVE the ECU goes to WAIT, whose own sub-states (prolong, network, delay)
run once more, and then to PREPARE_SHUTDOWN, where it can still return to driving.
Depending on configuration a platform resets instead of shutting down: when T15
returns during after-run (`…AFTERRUN_SOFTWARERESET_ON_T15`) or when leaving POSTDRIVE
(`…LEAVE_POSTDRIVE_WITH_SOFTRESET`); `rba_SyC_PrepareEcuReset` first finishes EEPROM
writes.

##### Entering SHUTDOWN
- Entering PREPARE_SHUTDOWN: `Rte_Stop()`.
- PREPARE_SHUTDOWN → SHUTDOWN: `EcuM_OnGoOffOne()`, then
  `rba_OsShell_SwitchTasklist(…SHUTDOWN…)`. The older "shutdown 1.0 with `EcuM_GoDown`"
  path is rejected at build time.
- Each core's shutdown process `rba_OsShell_Shutdown_<n>Q1_Proc` disables all
  configured interrupts (keeping only the system timer alive on the core that owns it),
  meets the other cores at a first sync, runs the OS-application shutdown hooks and
  waits in a second sync that never returns. The source comment says cores not used in
  shutdown stay in this endless loop until power is gone; on core 0 the higher-priority
  shutdown tasks still run on top of it (to verify).
- The shutdown hooks set the **watchdog for shutdown**: 10.7 s on the core that runs
  `OS_0Q1_Shutdown_10ms_Task`, 1 s on the others. They also switch SPI to polling and
  the serial link to synchronous mode, since interrupts are off.

##### OffPostOS as tasks
`OS_0Q1_Shutdown_10ms_Task` runs `rba_SyC_ShutdownServices_CheckWakeup`. The event task
`OS_0Q1_Shutdown_Seq_Task` runs two processes: `EcuM_OnGoOffTwo` and
`EcuM_AL_SwitchOff`. `EcuM_OnGoOffTwo` (`_out/EcuM_Cfg_Shutdown.c`) has about 30 calls:

| Group | Examples |
|---|---|
| Bookkeeping | shutdown duration into the EcuM NvM block, after-run timeout info |
| System control | `rba_SyC_ShutDownFirst`, `…Mid`, `…Last` |
| Devices | external chips, power stages, RTC |
| Watchdog | watchdog service between long steps, `rba_Reset_SetWdogMarker` |
| Memory | EEPROM shutdown init, **`NvM_WriteAll`**, EEPROM shutdown, `Fee_Rb_WritePersistentData` |
| Security | SecOC, Csm and crypto deinit |

`EcuM_AL_SwitchOff` then shuts down calibration data management, prepares the relay
stuck diagnosis, writes after-run diagnosis data, **opens the main relay**
(`rba_MRly_Ctrl_OpenShDwn`), runs the stuck diagnosis and calls `rba_SyC_PowerOff`,
an endless loop that waits for the supply to fail.

> [!WARNING]
> There is no `ShutdownOS` and no `ShutdownAllCores`. The OS `ShutdownHook` calls
> `EcuM_Shutdown` only in builds for other targets. If the power does not drop (relay
> stuck, T15 back on), the shutdown watchdog bites after 10.7 s and the ECU restarts.

#### 3. Worked Example
T15 returns while `NvM_WriteAll` runs: the state machine is already in SHUTDOWN, so it
cannot go back. `EcuM_AL_SwitchOff` opens the relay, but T15 keeps the ECU powered;
`rba_SyC_PowerOff` loops, the watchdog expires, the ECU resets and starts again with a
watchdog reset id (to verify) — in this design, a fresh start is the way back to DRIVE.

#### 4. Elsewhere

| Item | AUTOSAR standard | Reference package |
|---|---|---|
| Decision to go down | BswM rules, no run requests | `rba_SyC_States`, prolongers released |
| `NvM_WriteAll` | UP phase, before OffPreOS | In `EcuM_OnGoOffTwo` (OS still running) |
| OS end | `ShutdownOS`/`ShutdownAllCores` | Never; shutdown task list |
| OffPostOS | After the OS, from `ShutdownHook` | Event task `OS_0Q1_Shutdown_Seq_Task` |
| Final step | `EcuM_AL_SwitchOff` or `EcuM_AL_Reset` | Relay open + endless loop + watchdog |

**Related**
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md), [Watchdog stack](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- [10 System control, power and terminal 15](10_system_control_power_and_terminal_15.md), [12 Trap logging](12_trap_logging.md)
- Package pages: [System services atlas (SysB, WdgS)](../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
