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
    - { package: NeoSysB, path: "NeoSysB/neo_MRly", symbols: [neo_MRly_Init] }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_Power", symbols: [neo_SyC_PowerOff] }
    - { package: NeoSysA, path: "NeoSysA", symbols: [T15_Vld2Lcy, MRly_Vld2Lcy, SyC_Vld2Lcy, SyC_AftRunDiag] }
status: reviewed
---

# Cornell Notes

## Topic: System control, power and terminal 15

### Cue Column
- What is terminal 15, and why is it debounced?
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
| `neo_T15` | Terminal 15: from the raw signal to a logical state |
| `neo_MRly` | Main relay control and diagnosis |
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
  POSTDRIVE --> DRIVE: drive requested again (or restart)
  POSTDRIVE --> WAIT: after-run finished
  PREPARE_SHUTDOWN --> RESET: drive or wait requested
  PREPARE_SHUTDOWN --> SHUTDOWN: preparation finished
  RESET --> [*]
  SHUTDOWN --> [*]
```
*Every path from DRIVE to SHUTDOWN goes through POSTDRIVE, WAIT and PREPARE_SHUTDOWN. From POSTDRIVE and WAIT the driver can drive again, directly or after a restart, as the project configures it; from PREPARE_SHUTDOWN the only way back is an ECU reset.*

`neo_SyC_States` has eight main states, numbered BOOT 0 to SHUTDOWN 7. WAIT is the hub:
the ECU sits there after init and after the after-run, and leaves either to drive or to
shut down. WAIT, POSTDRIVE and PREPARE_SHUTDOWN have **sub-states**: WAIT runs through
init, prolong, network, delay and finished; POSTDRIVE through init, diagnosis begin,
storage begin, prolong, network, diagnosis end, storage end, delay and finished (note 11);
PREPARE_SHUTDOWN through init, main relay, diagnosis, storage, delay and finished.

A drive or wait request in PREPARE_SHUTDOWN does not switch back. By then the ECU has
stopped parts of its software, for example the RTE. A clean restart is simpler than
starting each part again in the middle of a shutdown. A project configures this in
`NeoConf/NeoSysB/neo_SyC_States`.

##### Prolongers
Functions that need the ECU awake longer register as **users** with rights. This
project has 35 users (sensor and actuator diagnoses, heater controls, a test interface,
the NeoSysA adapter …), each a bit in a 5-byte bitfield. Rights are *prolong* (keep the
current state), *delay* and *shorten or ignore network* (the user may end the wait for
network management). Here 12 users have *prolong* only and 23 have *prolong* and
*shorten*; none has *delay*. Each state with prolongers (WAIT, POSTDRIVE, PREPARE_SHUTDOWN)
has its own bitfield.

The design has a weak point that every prolonger concept shares: one user that never
releases its bit would keep the ECU awake until the battery is empty. So such a concept
needs a time limit and a record of who held the ECU too long.

##### Terminal 15
`neo_T15` turns the raw input into a logical state:

1. read the raw level and its validity from the power I/O signal;
2. debounce it, with separate times for switching on and switching off;
3. publish the logical state, which drives the transitions above.

**Why debounce?** The contact bounces, and the supply drops for a moment when the starter
motor turns. Without a filter each short dip would look like "ignition off". The times are
calibratable, because they depend on the vehicle. Section 3 shows the effect with invented
numbers.

**What if the level cannot be read?** The state machine still needs an answer. "Off" may
stop an ECU that is needed; "on" may keep an ECU awake that should sleep. A project decides
this in its safety concept, and the decision is left out here on purpose.

In many vehicles the ignition state is also sent over the vehicle network. A second,
independent source allows a plausibility check.

##### Main relay
`neo_MRly` offers several moments for opening the relay, and a project picks one in the
configuration. The rule behind the choice is simple: whoever still needs supply must be
finished first. So the relay is the last thing to open, after the memory writes (note 11).

A relay is a mechanical part and wears out, so its function is usually monitored.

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
**All times are invented.** Terminal 15 is read every 10 ms. The debounce time for
switching off is 30 ms, for switching on 20 ms. A new level must be stable for this time
before the logical state changes.

| Time | Raw level | Logical T15 | What happens |
|---|---|---|---|
| 0 ms | high | on | the ECU is in DRIVE |
| 100 ms | drops to low | on | the off timer starts |
| 120 ms | back to high | on | the dip lasted 20 ms, less than 30 ms: ignored |
| 500 ms | drops to low | on | the off timer starts again |
| 530 ms | still low | **off** | DRIVE → POSTDRIVE, post-drive task list |
| 2,000 ms | back to high | off | the on timer starts |
| 2,020 ms | still high | **on** | the driver wants to drive again |

1. The dip at 100 ms could come from the starter motor. The filter hides it.
2. At 530 ms the after-run starts: diagnosis and storage phases, prolongers hold the ECU.
3. At 2,020 ms the ECU is still in POSTDRIVE. The relay never opened, so the supply was
   there all the time. The state machine can leave POSTDRIVE towards DRIVE.

Step 3 has two possible designs. The ECU continues where it is, or it restarts with a clean
state. A restart costs time but avoids half finished functions. The project configures it.

#### 4. Elsewhere

| Item | AUTOSAR EcuM-Flex | Reference package |
|---|---|---|
| Drive / after-run | RUN and POST_RUN with run requests via BswM | DRIVE and POSTDRIVE in `neo_SyC_States` |
| Keeping awake | `EcuM_RequestRUN` / `EcuM_RequestPOST_RUN` | Prolonger bits per user |
| Ignition | A wakeup source / I/O signal | `neo_T15` with debounce |
| Power hold | Integrator code | `neo_MRly` with configurable opening |
| Phase-dependent tasks | Not specified | OS task-list switch |

**Related**
- [Power management (MCU basics)](../../../../02_Software/03_Microcontrollers/09_Power-Management/README.md), [AUTOSAR mode management](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)
- [09 Startup two and mode manager](09_startup_two_and_mode_manager.md), [11 Shutdown and after-run](11_shutdown_and_after_run.md)
- Package pages: [System services atlas (NeoSysA, NeoSysB)](../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
