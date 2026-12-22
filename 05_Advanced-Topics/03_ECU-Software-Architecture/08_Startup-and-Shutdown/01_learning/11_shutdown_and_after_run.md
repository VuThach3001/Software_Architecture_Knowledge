---
id: ecu-startup-and-shutdown-n-11-shutdown-and-after-run
title: Shutdown and after-run
kind: flow
packages: [NeoSysB, NeoSysA, NeoESM, NeoOs, Mem, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.4, 7.4.1, 7.4.2, 7.7, 8.3.2.4, 8.6.3.1, 8.6.3.2, 8.6.3.3" }
    - { release: R19-11, document: SWS_OS, section: "7.9.7, 7.9.18" }
    - { release: R19-11, document: SWS_WatchdogManager, section: "4.1" }
    - { release: R19-11, document: SWS_WatchdogDriver, section: "7.7" }
  code:
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States", symbols: [neo_SyC_States] }
    - { package: NeoESM, path: "NeoESM/EcuM", symbols: [EcuM_OnGoOffOne, EcuM_OnGoOffTwo, EcuM_AL_SwitchOff] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell" }
status: reviewed
---

# Cornell Notes

## Topic: Shutdown and after-run

### Cue Column
- What are OffPreOS and OffPostOS in the standard, and how is the OS shut down there?
- Which phases does the after-run go through in this project?
- Which tasks run once the ECU has decided to shut down?
- Where are `NvM_WriteAll` and the main relay handled?
- Why does the OS keep running here, and how does the ECU really switch off?
- What happens if a wakeup event arrives during the shutdown?
- Who looks after the hardware watchdog when the Watchdog Manager is already de-initialised?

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

Two questions of a shutdown are easy to forget:

- **A wakeup event arrives too late.** The standard does not turn back. The EcuM completes
  the shutdown and restarts immediately afterwards (7.4).
- **The watchdog is still running.** The Watchdog Manager is de-initialised before the OS
  shutdown, so it cannot look after the watchdog until the end. The specification names
  two ways: a final timeout that is long enough for the rest, or integration code in the
  EcuM callouts (SWS_WatchdogManager 4.1). The driver treats the timeout as a "permission
  to service the watchdog for the next n milliseconds" (SWS_WatchdogDriver 7.7).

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
  OS->>OS: per core: shutdown process, sync, shutdown hooks
  OS->>OS: core 0: start the shutdown schedule table
  OS->>EM: neo_OsShell calls EcuM_OnGoOffTwo
  EM->>EM: NvM_WriteAll, EEPROM, crypto deinit
  OS->>EM: EcuM_AL_SwitchOff
  EM->>HW: open main relay, neo_SyC_PowerOff
  HW-->>OS: power drops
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
run once more, and then to PREPARE_SHUTDOWN. From there a new drive request leads to a
restart, not back to driving (note 10). A restart in the middle of storage work needs
care: a write to the emulated EEPROM must not be cut in half. So a planned restart first
makes sure that no such write is in progress.

##### Entering SHUTDOWN
- Entering PREPARE_SHUTDOWN: `Rte_Stop()`.
- PREPARE_SHUTDOWN → SHUTDOWN: `EcuM_OnGoOffOne()`, then
  `neo_OsShell_SwitchTasklist(…SHUTDOWN…)`.
- The new task list starts a shutdown process on each core. It stops the interrupts that
  are no longer needed, meets the other cores at a first sync and runs the OS-application
  shutdown hooks. A second sync ends the normal work of all cores.
- Core 0 runs the last part of the shutdown,
  `neo_OsShell_switch2ShutdownExit` (`NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c`).
- In general, a driver that works with interrupts needs another way to finish once these
  are off, such as polling. Otherwise its last transfer would never report its end.

##### OffPostOS on core 0
`neo_OsShell_switch2ShutdownExit` first starts the schedule table `NeoTable_Shutdown` and
then calls `EcuM_OnGoOffTwo` and `EcuM_AL_SwitchOff` directly. The table activates
`NeoTask_C0_Q1_Shutdown_10ms`, a small task that looks for wakeups while the shutdown code
runs.

`EcuM_OnGoOffTwo` (`_neoout/EcuM_Cfg_Shutdown.c`) is a generated list of calls, like the
init lists of note 07:

| Group | Examples |
|---|---|
| Bookkeeping | shutdown duration into the EcuM NvM block, after-run timeout info |
| System control | `neo_SyC_ShutDownFirst`, `…Mid`, `…Last` |
| Devices | system chip, power signal module, RTC |
| Memory | EEPROM shutdown init, **`NvM_WriteAll`**, EEPROM shutdown, memory diagnosis, a last Fee call that writes its persistent data |
| Security | SecOC, Csm and crypto deinit |

The order matters. A module that wants to store something must hand over its data before
`NvM_WriteAll`. The memory drivers must stay alive until the last write is finished.

`EcuM_AL_SwitchOff` is the final callout. It shuts down calibration data management, writes
the last diagnosis data, **opens the main relay** and calls `neo_SyC_PowerOff`, which waits
for the supply to fail.

> [!NOTE]
> There is no `ShutdownOS` and no `ShutdownAllCores` in this path. The cores leave their
> normal work, but the OS is still there when the power goes away. A software that ends in
> this way needs an answer for the case that the power stays on. The answer of this
> project is left out here on purpose.

#### 3. Worked Example
**All times are invented.** How long must the final watchdog timeout be? The Watchdog
Manager is gone, so the last permission must cover everything that follows:

| Step after the last service | Longest time |
|---|---|
| Bookkeeping and devices | 50 ms |
| `NvM_WriteAll` with 20 changed blocks, 30 ms each | 600 ms |
| EEPROM shutdown, crypto deinit | 60 ms |
| Relay opens, the supply falls below the limit | 140 ms |
| **Sum** | **850 ms** |

1. With a final timeout of 1,000 ms the margin is 150 ms. The ECU switches off cleanly.
2. A new software version adds 6 blocks. `NvM_WriteAll` now needs 26 × 30 ms = 780 ms, and
   the sum is 1,030 ms. In the worst case the watchdog resets the ECU 30 ms too early, while
   the supply is still falling.
3. The error does not show in most tests, because usually only a few blocks have changed.

A longer timeout solves this, but it has a price. If the software hangs in the shutdown,
the watchdog also reacts later. The other way is to service the watchdog between the long
steps, in the callouts of the EcuM. Then the timeout only has to cover the longest single
step.

#### 4. Elsewhere

| Item | AUTOSAR standard | Reference package |
|---|---|---|
| Decision to go down | BswM rules, no run requests | `neo_SyC_States`, prolongers released |
| `NvM_WriteAll` | UP phase, before OffPreOS | In `EcuM_OnGoOffTwo` (OS still running) |
| OS end | `ShutdownOS`/`ShutdownAllCores` | Not called; shutdown task list |
| OffPostOS | After the OS, from `ShutdownHook` | Called by the OS shell on core 0 after the shutdown syncs |
| Final step | `EcuM_AL_SwitchOff` or `EcuM_AL_Reset` | `EcuM_AL_SwitchOff` opens the relay and waits for the supply to fail |

**Related**
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md), [Watchdog stack](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- [10 System control, power and terminal 15](10_system_control_power_and_terminal_15.md), [12 Trap logging](12_trap_logging.md)
- Package pages: [System services atlas (NeoSysB)](../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
