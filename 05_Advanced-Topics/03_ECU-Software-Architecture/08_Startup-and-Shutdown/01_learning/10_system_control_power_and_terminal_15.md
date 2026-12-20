---
id: ecu-startup-and-shutdown-n-10-system-control-power-and-terminal-15
title: System control, power and terminal 15
kind: concept
packages: [NeoSysB, NeoSysA, NeoESM, NeoOs, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.1, 7.10" }
  code:
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States", symbols: [neo_SyC_States] }
    - { package: NeoSysB, path: "NeoSysB/neo_T15", symbols: [neo_T15_Init] }
    - { package: NeoSysB, path: "NeoSysB/neo_MRly", symbols: [neo_MRly_Init, neo_MRly_Ctrl_OpenShDwn] }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_Power", symbols: [neo_SyC_PowerOff] }
    - { package: NeoSysA, path: "NeoSysA", symbols: [T15_Vld2Lcy, MRly_Vld2Lcy, SyC_Vld2Lcy, SyC_AftRunDiag] }
status: reviewed
---

# Cornell Notes

## Topic: System control, power and terminal 15

### Cue Column
- What is terminal 15, and why is it debounced and substituted?
- What is the main relay, and when may it open?
- Which states does system control's state machine have, and what moves it between them?
- What is a "prolonger", and who uses it?
- How does a state change reach the OS task lists and the RTE?
- How does this compare with the EcuM's RUN and POST_RUN states?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  BAT["Battery (terminal 30)"] --> MR["Main relay"]
  MR --> ECU["ECU supply"]
  IGN["Ignition key or start button"] --> T15["Terminal 15 signal"]
  T15 --> ECU
  ECU -->|"keeps closed during after-run"| MR
  classDef hw fill:#e8e8e8
  classDef ecu fill:#d9f2d9
  class BAT,MR,IGN,T15 hw
  class ECU ecu
```
*The ECU learns "the driver wants to drive" from terminal 15 and keeps its own supply through the main relay, so it can finish work after the key is off.*

In vehicles, wires are named after DIN 72552 terminal numbers: **terminal 30** is the
permanent battery positive, **terminal 15** is "ignition on". An engine ECU is usually
not supplied by terminal 15 directly. It is woken by it and then holds a **main relay**
that connects it to terminal 30. When terminal 15 drops, the ECU keeps the relay closed
for an **after-run** (post-drive): store learned values, run diagnoses that need a cold
or stopped engine, cool components, write non-volatile memory. Only then does it open
the relay and switch itself off.

AUTOSAR models this with the EcuM's RUN and POST_RUN states and run requests
(SWS_ECUStateManager 7.10, mode handling), and the ECU phases STARTUP, UP, SHUTDOWN,
SLEEP and OFF (7.1). Power basics are in `02_Software/03_Microcontrollers/09_Power-Management`.

#### 2. In the Reference Package

The EcuM's RUN/POST_RUN handling is switched off in this project. The life cycle is the
**system control** package `NeoSysB` instead, configured in `NeoConf/NeoSysB/*`:

| Module | Job |
|---|---|
| `neo_SyC_States` | Main state machine of the ECU, prolongers and delays |
| `neo_T15` | Terminal 15: raw signal, debounce, substitution |
| `neo_MRly` | Main relay control and its stuck diagnosis |
| `neo_SyC_Power` | Switch-on reasons, power-fail and wakeup information, power-off |
| `neo_SyC_PowerUnderVoltage` | Under-voltage handling |
| `neo_SyC_ShutdownServices` | Wakeup checks while shutting down |
| `neo_SyC_Rtc`, `neo_SyC_ObservationCounter` | Time while off, observation counters |

##### The state machine
```mermaid
stateDiagram-v2
  [*] --> BOOT
  BOOT --> INIT: DriverInitOne
  INIT --> WAIT: init finished
  WAIT --> PREPARE_DRIVE: drive requested (T15 on)
  WAIT --> PREPARE_SHUTDOWN: wait finished
  PREPARE_DRIVE --> DRIVE: prepare finished
  PREPARE_DRIVE --> WAIT: drive released
  DRIVE --> POSTDRIVE: T15 off and released
  POSTDRIVE --> DRIVE: drive requested again
  POSTDRIVE --> WAIT: after-run finished
  PREPARE_SHUTDOWN --> RESET: drive or wait requested
  PREPARE_SHUTDOWN --> SHUTDOWN: preparation finished
  RESET --> [*]
  SHUTDOWN --> [*]
```
*Every path from DRIVE to SHUTDOWN goes through POSTDRIVE, WAIT and PREPARE_SHUTDOWN. POSTDRIVE and WAIT can still return to driving; from PREPARE_SHUTDOWN the only way back is an ECU reset.*

`neo_SyC_States` has eight main states, numbered BOOT 0 to SHUTDOWN 7. WAIT is the hub:
the ECU sits there after init and after the after-run, and leaves either to drive or to
shut down. WAIT, POSTDRIVE and PREPARE_SHUTDOWN have **sub-states**: WAIT runs through
init, prolong, network, delay and finished; POSTDRIVE through init, diagnosis begin,
storage begin, prolong, network, diagnosis end, storage end, delay and finished (note 11);
PREPARE_SHUTDOWN through init, main relay, diagnosis, storage, delay and finished.

A drive or wait request in PREPARE_SHUTDOWN does not switch state. With the project's
reset callouts enabled (`NeoConf/NeoSysB/neo_SyC/neo_SyC_Environment_Cfg.h`), the project file
`NeoConf/NeoSysB/neo_SyC_States/neo_SyC_States_Cfg_Project.c` requests a reset instead:
`NEO_SYC_RESET_T15` for a drive request, `NEO_SYC_RESET_RESTART` for a wait request
(user values `0xA0` and `0xA1`; `0xA2` and `0xA3` for the same requests in SHUTDOWN).

##### Prolongers
Functions that need the ECU awake longer register as **users** with rights. This
project has 35 users (sensor and actuator diagnoses, heater controls, a test interface,
the NeoSysA adapter …), each a bit in a 5-byte bitfield. Rights are *prolong* (keep the
current state), *delay* and *shorten or ignore network* (the user may end the wait for
network management). Here 12 users have *prolong* only and 23 have *prolong* and
*shorten*; none has *delay*. Each state with prolongers (WAIT, POSTDRIVE, PREPARE_SHUTDOWN)
has its own bitfield, plus scope bitfields; all are visible as measurement points
(`_neoout/neo_SyC_States_Report.txt`). A timeout history in NvM records who prolonged too
long.

##### Terminal 15
`neo_T15` turns the raw input into a logical T15:
1. read the raw level and its validity from the power I/O signal;
2. debounce with two calibratable times (high-to-low and low-to-high, 0–100 ms);
3. **substitute**: if communication with the driver chip fails, T15 is assumed on, so
   a driving vehicle is never shut down by a broken path;
4. publish the logical state, which drives the transitions above.

A T15 state from the vehicle network also exists (a FlexRay signal) for plausibility
(how it is combined is to verify).

##### Main relay
`neo_MRly` is configured as **AlwaysOn**: the relay stays closed in every state and
opens only at the very end, in `EcuM_AL_SwitchOff` (`neo_MRly_Ctrl_OpenShDwn`), and only
with T15 off. Other options would open it in WAIT, in PREPARE_SHUTDOWN or by a callout.
A stuck relay (does not open) is diagnosed; this diagnosis is configured to run in the
shutdown phase (the other choices are "off" or once per drive cycle in the up phase).

##### Effects on the OS and the RTE
- Every main-state change can switch the **OS task list** through
  `neo_OsShell_SwitchTasklist` with the states pre-drive, drive, post-drive and
  shutdown; a low-priority re-init task performs the switch, so only the processes
  needed in that phase run.
- Entering PREPARE_SHUTDOWN calls `Rte_Stop()`; leaving it to SHUTDOWN calls
  `EcuM_OnGoOffOne()` and switches to the shutdown task list (note 11).

> [!NOTE]
> `NeoSysA` holds legacy adapters (`T15_Vld2Lcy`, `MRly_Vld2Lcy`, `SyC_Vld2Lcy`) that map
> these states to older application interfaces, and `SyC_AftRunDiag`, which records
> after-run timeouts and writes them to EEPROM at shutdown.

#### 3. Worked Example
The driver turns the key off and on again within a few seconds:
1. Logical T15 goes low after the debounce time; DRIVE → POSTDRIVE; post-drive task list.
2. The after-run starts: diagnosis and storage phases, prolongers hold it.
3. T15 comes back high and the state machine leaves POSTDRIVE towards DRIVE. This
   project sets `…AFTERRUN_SOFTWARERESET_ON_T15`, so the leave-POSTDRIVE hook calls
   `neo_SyC_PrepareEcuReset` and requests the reset `NEO_SYC_RESET_T15` (note 05).
   Without that option the ECU would go back to DRIVE without a restart.
4. The main relay never opened, because it opens only at switch-off, so the ECU restarts
   with its supply held.

#### 4. Elsewhere

| Item | AUTOSAR EcuM-Flex | Reference package |
|---|---|---|
| Drive / after-run | RUN and POST_RUN with run requests via BswM | DRIVE and POSTDRIVE in `neo_SyC_States` |
| Keeping awake | `EcuM_RequestRUN` / `EcuM_RequestPOST_RUN` | Prolonger bits per user |
| Ignition | A wakeup source / I/O signal | `neo_T15` with debounce and substitution |
| Power hold | Integrator code | `neo_MRly` with options and stuck diagnosis |
| Phase-dependent tasks | Not specified | OS task-list switch |

**Related**
- [Power management (MCU basics)](../../../../02_Software/03_Microcontrollers/09_Power-Management/README.md), [AUTOSAR mode management](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)
- [09 Startup two and mode manager](09_startup_two_and_mode_manager.md), [11 Shutdown and after-run](11_shutdown_and_after_run.md)
- Package pages: [System services atlas (NeoSysA, NeoSysB)](../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
