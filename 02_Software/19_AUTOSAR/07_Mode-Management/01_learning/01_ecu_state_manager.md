---
id: ar-mode-management-n-01-ecu-state-manager
title: ECU state manager
kind: concept
packages: [NeoESM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "1, 7.1, 7.1.1, 7.1.2, 7.1.3, 7.1.4, 7.1.5, 7.5, 7.5.5, 7.6, 7.6.2, 7.6.3, 7.6.4, 7.6.4.3, 7.7, 7.7.1, 7.7.2, 7.9, 7.9.1, 7.9.2, 7.10, 7.11.3, 8.3.2.1" }
    - { release: R19-11, document: EXP_ModeManagementGuide, section: "2.3, 3.3.1" }
  code:
    - { package: NeoESM, path: "NeoESM/EcuM", symbols: [EcuM_MainFunction.c, EcuM_RequestRUN.c, EcuM_SetState.c] }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg.h", symbols: [ECUM_CFG_MODE_HANDLING, ECUM_SLEEP_SUPPORT_ENABLE, ECUM_NUM_OF_WKP_SOURCES, ECUM_CFG_NUM_RESET_MODES] }
    - { package: configuration_output, path: "_neoout/EcuM_PBcfg.c", symbols: [ECUM_SHUTDOWN_TARGET_OFF] }
status: draft
---

# Cornell Notes

## Topic: ECU state manager

### Cue Column
- Which jobs does the ECU State Manager (EcuM) keep, and which did it hand to the BswM?
- What are the five phases, and why are they called *phases* and not *modes*?
- What does `EcuM_MainFunction` do in the UP phase?
- Which states can a wakeup source be in, and why must a wakeup be validated?
- What are the three shutdown targets?
- How do RUN and POST_RUN requests travel between SW-Cs, EcuM and BswM?
- What does the EcuM do on a multicore ECU?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  direction LR
  [*] --> STARTUP: reset
  state STARTUP {
    StartPreOS --> StartPostOS: StartOS
  }
  STARTUP --> UP: BswM and SchM running
  UP --> SLEEP: target SLEEP
  state SLEEP {
    GoSleep --> HaltOrPoll
    HaltOrPoll --> WakeupRestart: wakeup event
  }
  SLEEP --> UP: wakeup restart done
  UP --> SHUTDOWN: target OFF or RESET
  state SHUTDOWN {
    OffPreOS --> OffPostOS: ShutdownOS
  }
  SHUTDOWN --> OFF: target OFF
  SHUTDOWN --> [*]: target RESET
```
*The EcuM is in charge only inside the three composite states — the sequences of STARTUP, SLEEP and SHUTDOWN. In UP it is passive and the BSW Mode Manager drives the ECU.*

**What the EcuM is for.** The ECU State Manager initialises and de-initialises the OS,
the BSW Scheduler (SchM), the BSW Mode Manager (BswM) and some low-level drivers; it
prepares the ECU for SLEEP and SHUTDOWN, and it manages every wakeup event, including a
protocol that tells real wakeups from spurious ones (SWS_ECUStateManager 1).

**Flexible ECU management.** R19-11 specifies only the *flexible* EcuM: the older fixed
variant, with its own state machine, was removed (document change history). In the flexible
design the ECU's operating states are modes that the BswM arbitrates; the EcuM takes control
only where generic mode management cannot run — early start-up, late shutdown and the part
of sleep where the scheduler is locked (1). During UP it still arbitrates RUN and POST_RUN
requests from SW-Cs and reports the result to the BswM.

**Phases, not modes.** Because "modes" in AUTOSAR are the RTE's and SchM's mode machines,
which only exist in UP, the EcuM calls its own life-cycle stages *phases* (7.1; the guide
explains the same rename, EXP_ModeManagementGuide 2.3):

| Phase | Purpose | Ends when | Section |
|---|---|---|---|
| STARTUP | Minimal init so that mode management can run: low-level drivers, OS, SchM, BswM | `BswM_Init` done, SchM started | 7.1.1 |
| UP | Everything else, driven by BswM rules and mode-dependent scheduling | The ECU is ready to be switched off or to sleep | 7.1.2 |
| SHUTDOWN | Controlled de-initialisation down to the shutdown target | OFF or RESET reached | 7.1.3 |
| SLEEP | Save power; code normally stops, the ECU stays wakeable | A wakeup event | 7.1.4 |
| OFF | Powered down; only wakeup sources with their own power control can start it | Reset or power-on | 7.1.5 |

**The UP phase.** `EcuM_MainFunction` runs cyclically and has three jobs: start and follow
wakeup validation, update the optional alarm clock, and arbitrate RUN / POST_RUN requests
(7.6). Wakeup sources are tracked continuously, each in one of four states — NONE, PENDING,
VALIDATED, EXPIRED (7.6.2). The EcuM supports up to 32 sources as bits of
`EcuM_WakeupSourceType`, five of them predefined (7.6.3). Each state change is sent to the
BswM as a mode request, so the *reaction* to a wakeup is a BswM rule, not EcuM code (7.6.2).

```mermaid
stateDiagram-v2
  direction LR
  [*] --> NONE
  NONE --> PENDING: SetWakeupEvent, validation needed
  NONE --> VALIDATED: SetWakeupEvent, no validation
  PENDING --> VALIDATED: ValidateWakeupEvent
  PENDING --> EXPIRED: validation timeout
  VALIDATED --> NONE: ClearWakeupEvent
  EXPIRED --> NONE: ClearWakeupEvent
```
*Validation exists because a disturbance on a bus line can look like a wakeup (7.6.4); only VALIDATED sources are told to ComM.*

**Shutdown targets.** The states in which no code runs — OFF, SLEEP and RESET — are the
*shutdown targets* (7.7). The BswM sets the target before it calls
`EcuM_GoDownHaltPoll`, the single entry for all three (8.3.2.1). Sleep modes map MCU modes to
ECU sleep targets (7.7.1). Reset modes include at least an MCU reset, a watchdog-manager reset
and an I/O-pin toggle, and the EcuM records shutdown causes such as "ECU state machine",
"WdgM failure" and "DCM request" (7.7.2).

**ECU mode handling.** Optionally, SW-Cs request and release RUN and POST_RUN through the
EcuM. The EcuM has no state machine of its own: it collects the requests and tells the BswM
(`BswM_EcuM_RequestedState`), and the BswM decides and sets the state back with
`EcuM_SetState`, which the EcuM mirrors to the RTE (7.10). When the last RUN request is
released the EcuM asks for POST_RUN; when the last POST_RUN is released it asks for SHUTDOWN.
A SW-C that needs after-run time must therefore request POST_RUN *before* it releases RUN.

```mermaid
sequenceDiagram
  participant S as SW-C
  participant E as EcuM
  participant B as BswM
  S->>E: EcuM_ReleaseRUN (last one)
  E->>B: BswM_EcuM_RequestedState(POST_RUN, released)
  B->>E: EcuM_SetState(POST_RUN)
  E-->>S: mode switch POST_RUN via RTE
  S->>E: EcuM_ReleasePOST_RUN
  E->>B: BswM_EcuM_RequestedState(SHUTDOWN, released)
  Note over B: rules decide when to go down
```
*The EcuM only counts requests; the BswM owns the decision. The guide shows matching rules (EXP 3.3.1).*

**Multicore.** One EcuM instance runs per core. The master EcuM, started first, initialises
drivers, determines the post-build configuration and starts the other cores; each satellite
EcuM then starts its local OS and initialises its core's BswMs (7.9, 7.9.1, 7.9.2).
Initialisation errors are *not* handled by the EcuM: modules report their own errors
(7.11.3).

#### 2. In the Reference Package

| Fact | Where |
|---|---|
| EcuM is `NeoESM/EcuM`, multicore with 6 OS cores, start-up core 0 | `_neoout/EcuM_Cfg.h` |
| Mode handling is off (`ECUM_CFG_MODE_HANDLING` is `STD_OFF`), although the module ships `EcuM_RequestRUN.c` and `EcuM_SetState.c` | `_neoout/EcuM_Cfg.h`, `NeoESM/EcuM` |
| No SLEEP: sleep support `FALSE`, 0 sleep modes; the default shutdown target is OFF | `_neoout/EcuM_Cfg.h`, `_neoout/EcuM_PBcfg.c` |
| 7 wakeup sources (power, reset, internal reset, internal and external watchdog, LIN, main bus), none with validation; the BswM has no EcuM wakeup port, so no wakeup state reaches it | `_neoout/EcuM_Cfg.h`, `_neoout/BswM_Cfg_MRP.h` |
| 4 reset modes (MCU, WdgM, I/O, and one for the platform reset module) and 4 shutdown causes (unknown, ECU state, WdgM, Dcm); one flex user, system control `neo_SyC` | `_neoout/EcuM_Cfg.h` |
| `EcuM_MainFunction` runs on each core in a 10 ms infrastructure task (`NeoTask_C<n>_Q1_Infra_10ms`) | `_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt` |

So the EcuM here does start-up and the reset-reason bookkeeping, and it supplies the
switch-off callouts (`EcuM_OnGoOffTwo`, `EcuM_AL_SwitchOff`) that the OS shell calls at the
very end; RUN and POST_RUN are replaced by system control's DRIVE and POSTDRIVE. The details are in the
advanced notes: [07 State manager init lists](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md),
[09 Startup two and mode manager](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md),
[10 System control, power and terminal 15](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md)
and [11 Shutdown and after-run](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md).

#### 3. Worked Example
A body ECU sleeps; a CAN frame arrives (standard behaviour, 7.5.5 and 7.6.4):
1. The frame wakes the MCU out of Halt or Poll. The WakeupRestart sequence restores the
   normal MCU mode and calls `EcuM_AL_DriverRestart`, which re-initialises the drivers of the
   restart list, then unlocks the scheduler (7.5.5).
2. While re-initialising, the CAN transceiver driver finds that it caused the wakeup and
   calls `EcuM_SetWakeupEvent`. The source becomes PENDING, its validation timer starts, the
   EcuM tells the BswM and starts the source (`EcuM_StartWakeupSources`) (7.6.2, 7.6.4.3).
3. `EcuM_MainFunction` polls the validation. If the CAN stack sees a real frame in time,
   `EcuM_ValidateWakeupEvent` is called: the source is VALIDATED, ComM receives
   `ComM_EcuM_WakeUpIndication`, the BswM gets the new state and its rules bring the ECU to
   RUN.
4. If the timer expires first, the source is EXPIRED and stopped; the BswM sees "no valid
   wakeup" and sends the ECU back to sleep with `EcuM_GoDownHaltPoll`.

> [!NOTE]
> The EcuM never decides *what* the ECU does after a wakeup. It validates and reports;
> the reaction is configured as BswM rules (7.6.2).

#### 4. Elsewhere

| Concern | AUTOSAR Classic EcuM | Linux | Zephyr | AUTOSAR Adaptive |
|---|---|---|---|---|
| Start-up order | StartPreOS / StartPostOS lists | init system targets and unit dependencies | `SYS_INIT` levels (PRE_KERNEL_1 … APPLICATION) | Execution Management starts processes per function-group state (to verify) |
| Wakeup sources | Bitmask with validation protocol | Per-device `power/wakeup` switch in sysfs | `pm_device_wakeup_enable` per device (to verify) | Handled by the platform below (to verify) |
| Sleep | Shutdown target SLEEP, Halt or Poll | Suspend to RAM / disk | System power states chosen by a policy | Machine states (to verify) |
| Who decides | BswM rules | User space (systemd, logind) | Application or PM policy | State Management |

FreeRTOS has no state manager at all: its tickless idle saves power between ticks, and start-up
and shutdown order is application code. The Classic split — a small EcuM for the parts
without an OS, and a configurable rule engine for the rest — has its closest match in
Adaptive's pair of Execution Management and State Management (to verify).

**Related**
- [02 BSW mode manager](02_bsw_mode_manager.md) · [03 Communication manager](03_communication_manager.md) · [04 Startup and shutdown sequence](04_startup_and_shutdown_sequence.md)
- [Main functions and init (BSW General)](../../05_BSW-General/01_learning/05_main_functions_and_init.md)
- Advanced: [07 State manager init lists](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md),
  [10 System control, power and terminal 15](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
