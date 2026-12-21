---
id: ecu-startup-and-shutdown-n-11-shutdown-and-after-run
title: Shutdown and after-run
kind: flow
packages: [NeoSysB, NeoSysA, NeoESM, NeoOs, Mem, NeoWdgS, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.4, 7.4.1, 7.4.2, 7.7, 8.3.2.4, 8.6.3.1, 8.6.3.2, 8.6.3.3" }
    - { release: R19-11, document: SWS_OS, section: "7.9.7, 7.9.18" }
  code:
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States", symbols: [neo_SyC_PrepareEcuReset] }
    - { package: NeoESM, path: "NeoESM/EcuM", symbols: [EcuM_OnGoOffOne, EcuM_OnGoOffTwo, EcuM_AL_SwitchOff] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell", symbols: [neo_OsShell_SetWdogShutDown] }
status: reviewed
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
  participant SC as neo_SyC_States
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
  OS->>OS: core 0 after sync 2: start shutdown schedule table
  OS->>OS: NeoTask_C0_Q1_Shutdown_10ms checks wakeups and T15
  OS->>EM: neo_OsShell calls EcuM_OnGoOffTwo
  EM->>EM: NvM_WriteAll, EEPROM, crypto deinit
  OS->>EM: EcuM_AL_SwitchOff
  EM->>HW: open main relay, neo_SyC_PowerOff
  HW-->>OS: power drops (or watchdog resets)
```
*The OS keeps running until the power is gone: OffPostOS work runs on core 0 inside the OS shell's shutdown code, with the shutdown tasks still scheduled, not after `ShutdownOS`.*

##### The after-run
POSTDRIVE has its own sub-state machine in `neo_SyC_States`:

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
run once more, and then to PREPARE_SHUTDOWN, where a drive or wait request leads to an
ECU reset (note 10). Depending on configuration a platform also resets when T15 returns
during after-run (`…AFTERRUN_SOFTWARERESET_ON_T15`, set in this project) or on every exit
from POSTDRIVE (`…LEAVE_POSTDRIVE_WITH_SOFTRESET`, not set). `neo_SyC_PrepareEcuReset`
first enters the EEPROM adapter's exclusive area, so no EEPROM RAM write is in progress.

##### Entering SHUTDOWN
- Entering PREPARE_SHUTDOWN: `Rte_Stop()`.
- PREPARE_SHUTDOWN → SHUTDOWN: `EcuM_OnGoOffOne()`, then
  `neo_OsShell_SwitchTasklist(…SHUTDOWN…)`. The older "shutdown 1.0 with `EcuM_GoDown`"
  path is rejected at build time.
- Each core's shutdown process `neo_OsShell_Shutdown_<n>Q1_Proc` disables all
  configured interrupts (keeping only the system timer alive on the core that owns it),
  meets the other cores at a first sync, runs the OS-application shutdown hooks and
  waits in a second sync (`neo_OsShell_Sync2Shutdown`) that never returns. Every core
  except the one that owns `NeoTask_C0_Q1_Shutdown_10ms` (core 0) then loops forever and
  serves its watchdog. Core 0 instead runs the last part of the shutdown,
  `neo_OsShell_switch2ShutdownExit` (`NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c`).
- The shutdown hooks set the **watchdog for shutdown**: 10.7 s on the core that runs
  `NeoTask_C0_Q1_Shutdown_10ms`, 1 s on the others. They also switch SPI to polling and
  the serial link to synchronous mode, since interrupts are off.

##### OffPostOS on core 0
`neo_OsShell_switch2ShutdownExit` calls the OS shell's "entering shutdown" hook, waits
1 ms so that a last tick of the drive schedule table cannot overlap the new one, starts
the schedule table `NeoTable_Shutdown` and then calls `EcuM_OnGoOffTwo` and
`EcuM_AL_SwitchOff` directly. The table activates `NeoTask_C0_Q1_Shutdown_10ms` (priority
22), which runs `neo_SyC_ShutdownServices_CheckWakeup` on top of this code. The event
task `NeoTask_C0_Q1_Shutdown_Seq` is configured with the same two processes, but no code
that activates it was found (to verify).

`EcuM_OnGoOffTwo` (`_neoout/EcuM_Cfg_Shutdown.c`) stores the shutdown duration and then makes
24 calls:

| Group | Examples |
|---|---|
| Bookkeeping | shutdown duration into the EcuM NvM block, after-run timeout info |
| System control | `neo_SyC_ShutDownFirst`, `…Mid`, `…Last` |
| Devices | system chip, power signal module, RTC |
| Watchdog | watchdog service between long steps, `neo_Reset_SetWdogMarker` |
| Memory | EEPROM shutdown init, **`NvM_WriteAll`**, EEPROM shutdown, memory diagnosis, a last Fee call that writes its persistent data |
| Security | SecOC, Csm and crypto deinit |

`EcuM_AL_SwitchOff` then shuts down calibration data management, prepares the relay
stuck diagnosis, writes after-run diagnosis data, **opens the main relay**
(`neo_MRly_Ctrl_OpenShDwn`, which opens it only if the power module reads T15 as off),
runs the stuck diagnosis and calls `neo_SyC_PowerOff`,
an endless loop that waits for the supply to fail.

> [!WARNING]
> There is no `ShutdownOS` and no `ShutdownAllCores`. The OS `ShutdownHook` calls
> `EcuM_Shutdown` only in builds for other targets. If the power does not drop (for
> example a stuck relay), core 0 no longer serves its watchdog and the 10.7 s shutdown
> watchdog resets the ECU.

#### 3. Worked Example
T15 returns while `NvM_WriteAll` runs. The state machine is already in SHUTDOWN, so it
cannot go back. But `NeoTask_C0_Q1_Shutdown_10ms` has a higher priority than the shutdown
code: within 10 ms `neo_SyC_ShutdownServices_CheckWakeup` reads the shutdown T15 signal as
on and requests a reset with the shutdown-services T15 id
(`NeoSysB/neo_SyC_ShutdownServices/neo_SyC_ShutdownServices.c`). The ECU starts again; in
this design a fresh start is the way back to DRIVE. The relay never opened: with T15 on,
`neo_MRly_Ctrl_OpenShDwn` would not open it anyway.

#### 4. Elsewhere

| Item | AUTOSAR standard | Reference package |
|---|---|---|
| Decision to go down | BswM rules, no run requests | `neo_SyC_States`, prolongers released |
| `NvM_WriteAll` | UP phase, before OffPreOS | In `EcuM_OnGoOffTwo` (OS still running) |
| OS end | `ShutdownOS`/`ShutdownAllCores` | Never; shutdown task list |
| OffPostOS | After the OS, from `ShutdownHook` | Called by the OS shell on core 0 after the shutdown syncs |
| Final step | `EcuM_AL_SwitchOff` or `EcuM_AL_Reset` | Relay open + endless loop + watchdog |

**Related**
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md), [Watchdog stack](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- [10 System control, power and terminal 15](10_system_control_power_and_terminal_15.md), [12 Trap logging](12_trap_logging.md)
- Package pages: [System services atlas (NeoSysB, NeoWdgS)](../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
