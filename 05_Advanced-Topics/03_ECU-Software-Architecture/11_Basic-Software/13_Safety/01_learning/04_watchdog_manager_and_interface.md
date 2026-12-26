---
id: ecu-bsw-safety-n-04-watchdog-manager-and-interface
title: Watchdog manager and interface
kind: concept
packages: [NeoWdgS, NeoWdgSApl]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.3, 1.4, 7.2.1, 8.3.6, 8.5.1, 8.7" }
    - { release: R19-11, document: SWS_WatchdogInterface, section: "7.1, 8.3.2" }
  code:
    - { package: NeoWdgS, path: "NeoWdgS/WdgM" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgIf" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl/neo_WdgSConfAdapt/neo_WdgSConfAdapt.neobam" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl/neo_WdgDeadline" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl/neo_WdgAlv" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgM/WdgM_Cfg_SWCD_arxml.xpt" }
status: reviewed
---

# Cornell Notes

## Topic: Watchdog manager and interface

### Cue Column
- What is a checkpoint, and which three questions can be asked about it?
- What does the watchdog interface do between manager and driver?
- Why does the package put a small adapter configuration in front of the standard modules?
- What do `neo_WdgDeadline` and `neo_WdgAlv` generate?
- Which generated file connects the watchdog manager to the RTE?
- Why can a system have a second watchdog outside the controller?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  SE["Supervised code<br/>reports checkpoints"] --> WM["Watchdog Manager"]
  WM -->|"trigger condition"| WI["Watchdog Interface"]
  WI --> WD["Watchdog drivers"]
  WD --> HW["Hardware watchdogs"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  classDef hw fill:#e0e0e0,color:#222
  class SE app
  class WM svc
  class WI ecu
  class WD mcal
  class HW hw
```
*Software proves that it is alive. The manager turns many proofs into one decision for the hardware.*

A short recap. The full explanation is in the
[watchdog stack topic](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md).

- A **checkpoint** is a place in the code that calls `WdgM_CheckpointReached`
  (SWS_WatchdogManager 8.3.6).
- The manager can ask three questions about checkpoints (1.3): not too rarely and not too
  often (**alive**), inside a minimum and a maximum time (**deadline**), in the right order
  (**logical**).
- `WdgM_MainFunction` runs cyclically and sums up the answers (8.5.1).
- The **watchdog interface** offers one call for all devices:
  `WdgIf_SetTriggerCondition` (SWS_WatchdogInterface 8.3.2). The caller names the device
  by an index. The interface passes the call to the right driver. It adds no function of its
  own (7.1).

#### 2. In the Reference Package

##### Two packages, two roles

| Package | Folders | Role |
|---|---|---|
| `NeoWdgS` | `WdgM`, `WdgIf` | The two AUTOSAR modules: static code plus templates |
| `NeoWdgSApl` | `neo_WdgSConfAdapt`, `neo_WdgDeadline`, `neo_WdgAlv` | Project helpers around them |

The watchdog **drivers** are not here. They belong to the MCAL.
See the [MCAL topic](../../10_MCAL/README.md).

##### One small configuration for five modules
Configuring the watchdog manager by hand is a lot of work. Each supervision needs
entries in several modules, and all of them must fit together. The package solves this
with an adapter:

```mermaid
flowchart LR
  C["Adapter configuration<br/>NeoConf/NeoWdgS/<br/>neo_WdgSConfAdapt"] --> F["Five forwarders"]
  F --> V1["WdgM values"]
  F --> V2["WdgIf values"]
  F --> V3["Wdg driver values"]
  F --> V4["neo_WdgDeadline values"]
  F --> V5["neo_WdgAlv values"]
  V1 --> G["Module generators"]
  V2 --> G
  V3 --> G
  V4 --> G
  V5 --> G
  G --> O["_neoout<br/>C, H, ARXML, reports"]
  classDef cfg fill:#e6d9ff,color:#302448
  classDef out fill:#d9f2d9,color:#193c2c
  class C,V1,V2,V3,V4,V5 cfg
  class F,G,O out
```
*The user fills in one small file. Forwarders derive the values of five modules from it.*

The five forwarders are listed in
`NeoWdgSApl/neo_WdgSConfAdapt/neo_WdgSConfAdapt.neobam`. That file also names a validator
and a report. The adapter produces no C code of its own. It only creates configuration
for others. This is the *forwarding* step that you know from the configuration process.

> [!TIP]
> When a value in the watchdog manager looks wrong, do not search in the watchdog
> manager. Its values are derived. Start with the adapter configuration and read the
> report in `_neoout`.

##### What the helpers generate
`neo_WdgDeadline` and `neo_WdgAlv` contain no `.c` file, only a header, templates and
rules. Their templates can write functions that report checkpoints with
`WdgM_CheckpointReached`, one per configured task. The scheduler calls such a function
inside its task. So the application code stays free of watchdog calls.

##### Files after generation

| File in `_neoout` | Content |
|---|---|
| `WdgM_Cfg.c` | Tables for supervised entities, checkpoints and modes |
| `WdgM_Cfg_BSWMD.arxml` | Schedulable functions of the module, for the scheduler |
| `WdgM_Cfg_SWCD.arxml` | Service component with ports, for the RTE |
| `WdgIf_Cfg.c` | Device table: which driver function belongs to which index |
| `…_Report.txt` | Readable summary for a human |

The service component is the bridge to application software. It offers ports to report a
checkpoint and to read the supervision status (SWS_WatchdogManager 8.7). So an
application component never includes a watchdog header.

##### Start and run
- The generated `_neoout/EcuM_Cfg_Startup.c` calls the init functions of the drivers, the
  interface and the manager. It uses the MPU context wrapper of note 06 for these calls.
- The RTE schedules `WdgM_MainFunction` in a cyclic task.

##### A second watchdog
A safety concept can add a watchdog **outside** the controller. It has its own clock, so it
still works when the whole controller stands still. How the package deals with this topic is
a safety detail and is left out.

The general difference is worth knowing:

| | Internal watchdog | External watchdog |
|---|---|---|
| Place | Inside the controller | A separate chip |
| Clock | From the controller chip | Its own |
| Typical service | A trigger in time | A trigger, or an answer to a question |

#### 3. Worked Example
The heater function gets an alive supervision. **All values are invented.**

| Parameter (SWS_WatchdogManager 7.2.1) | Invented value |
|---|---|
| Period of the heater task | 20 ms |
| Period of the main function | 50 ms |
| Supervision reference cycle | 4 main-function periods = 200 ms |
| Expected alive indications | 10 |
| Minimum margin | 1 |
| Maximum margin | 2 |

1. In 200 ms a 20 ms task runs 200 / 20 = 10 times. So 10 indications are expected.
2. The allowed range is 10 − 1 = 9 up to 10 + 2 = 12.
3. The task is blocked for a while and reports only 7 times. 7 is less than 9, so the
   result of the alive supervision is *incorrect*.
4. A task that runs wild and reports 14 times is also *incorrect*, because 14 is more
   than 12.

What did we learn about the heater power? Nothing. The task could run ten times and
compute 1,900 W ten times. Alive supervision and function monitoring answer different
questions, and both are needed.

#### 4. Elsewhere

| Approach | Who triggers the hardware | Risk |
|---|---|---|
| Trigger in the main loop | The loop itself | A stuck interrupt function stays unseen |
| Trigger in a timer interrupt | The timer | The interrupt may live on while all tasks hang |
| One flag per task, a supervisor collects | A small own supervisor | Good for small systems, hand-made |
| AUTOSAR watchdog manager | Driver, as long as the manager allows it (1.4) | Much configuration, therefore generators and adapters |

**Related**
- [Watchdog stack (general)](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md), [Watchdog (MCU basics)](../../../../../02_Software/03_Microcontrollers/05_Watchdog/README.md)
- [06 MPU context wrapper](06_mpu_context_wrapper.md), [07 Program-flow check](07_program_flow_check.md)
- [Configuration process](../../../03_Configuration-Process/README.md)
- Package page: [System services (NeoWdgS, NeoWdgSApl)](../../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
