---
id: ecu-asw-engine-coordination-n-05-engine-start
title: Engine start
kind: concept
packages: [NeoEngStrt, NeoPwrTrn, NeoPtDev, NeoCoEng, NeoTCE, NeoTME]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.3.2" }
  code:
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoEngStrt_StrtCoor/neoengstrt_strtcoor.c" }
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoEngStrt_StrtSysRels/neoengstrt_strtsysrels.c" }
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoEngStrt_InjProhb/neoengstrt_injprohb.c" }
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoEngStrt_StrtEnd/neoengstrt_strtend.c" }
    - { package: NeoEngStrt, path: "NeoEngStrt" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoStrtCtl_StA/neostrtctl_sta.c" }
    - { package: NeoPtDev, path: "NeoPtDev/NeoStrt_VDModel" }
status: reviewed
---

# Cornell Notes

## Topic: Engine start

### Cue Column
- Which phases does every engine start have?
- Why is a release something else than a request?
- How is the fuel quantity found while the engine is starting?
- Who decides that the start is over, and who needs to know?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant P as Powertrain coordinator
    participant S as Start coordination
    participant D as Starting device
    participant E as Engine speed
    P->>S: Start request
    S->>S: Check the releases
    S->>D: Release starting device
    D->>E: Turn the crankshaft
    E->>S: Speed and position are known
    S->>S: Release injection, use start torque
    E->>S: Engine runs by itself
    S->>P: End of start
    S->>D: Switch off starting device
```
*The phases of a start: request, release, cranking, first combustion, end of start.*

A combustion engine cannot start by itself. An external device, such as a starter motor or an electric
machine, turns the crankshaft until the combustion can keep it turning. The software guides this in phases:

1. **Request.** The driver turns the key or presses a button, or an automatic stop has ended.
2. **Release.** All systems that must be ready agree. Which systems these are depends on the vehicle. One
   missing release is enough to wait.
3. **Cranking.** The starting device turns the engine. The software finds the crankshaft position.
4. **First combustion.** The injection starts with quantities that are made for a cold and slow engine.
5. **End of start.** The engine runs by itself. The normal torque path takes over.

A **request** says that somebody wants a start. A **release** says that the system allows it. Keeping both
apart makes every combination clear, and it lets a request wait for a release.

A start can also go wrong. A **failed start** never reaches phase 5. A **stall** is an engine that ran and
stops without being asked.

In the AUTOSAR example architecture, start and stop management of the powertrain is a task of the powertrain
coordinator (`EXP_AIPowertrain` 5.1). The engine keeps its own modes for start and stop (5.3.2).

#### 2. In the Reference Package

The function is spread over several packages. `NeoEngStrt` coordinates, `NeoPwrTrn` brings the request and controls the
starting device, and `NeoPtDev` holds the device itself.

```mermaid
flowchart LR
    O["NeoCoPOM_OpMode<br/>request"] --> C["NeoEngStrt_StrtCoor<br/>coordinate"]
    R["NeoEngStrt_StrtSysRels<br/>releases"] --> C
    C --> I["NeoEngStrt_InjProhb<br/>hold injection"]
    C --> E["NeoEngStrt_StrtEnd<br/>detect end"]
    E --> S["NeoCoEng_StEng<br/>engine state"]
    O --> A["NeoStrtCtl_StA<br/>starter control"]
    A --> D["NeoStrt_VDModel<br/>starter status"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class O,C,R,I,E,S,A,D app
```
*Main data flow of a start. `NeoPwrTrn`, `NeoEngStrt` and `NeoPtDev` share the work, and `NeoCoEng` receives the result.*

| Component | What it does |
|---|---|
| `NeoEngStrt_StrtCoor` | Coordinates the start from the request to the end |
| `NeoEngStrt_StrtSysRels` | Combines the releases |
| `NeoEngStrt_InjProhb` | Holds the injection back until it is released |
| `NeoEngStrt_StrtEnd` | Reports "start detected" and "end of start" |
| `NeoStSys_...` folders | Provide the start torque |
| `NeoStrtCtl_StA` | Controls the starting device |
| `NeoStrt_VDModel` | Tells other functions whether the starting device is active |

The release conditions and their thresholds are project data and are left out here.

##### Different situations, different starts

The first start after key-on differs from a restart at a traffic light. In the first case the engine can be
very cold, and nobody knows the crankshaft position. In the second case the engine is warm, and the start must
be quick and quiet. A driver can also change the mind while the engine is still turning down. A start
coordinator needs an answer for each of these situations. The software can support several starting devices. A
project chooses which ones exist.

##### Start torque instead of driver demand

During the start the driver demand is meaningless. The engine first needs enough torque to speed up and to overcome
its friction. A textbook start function takes this **start torque** from a curve over the engine temperature:

- Cold oil is thick, so a cold engine needs more torque.
- In a cold cylinder a part of the fuel does not burn, so each milligram gives less torque.

Both effects raise the start quantity in the cold. An upper limit protects against too much fuel in the
cylinders when nothing ignites.

The start torque enters the same chain as every other torque: torque coordination (note 03), then torque model
(note 04). So the start has its own data, but there is only one way to the injectors.

##### The end of start

When does the engine run by itself? The textbook method compares the engine speed with a threshold. The threshold lies
clearly above the speed that the starting device can reach. A cold engine needs a higher one, because it stalls more
easily. `NeoEngStrt_StrtEnd` has this job. The event moves the engine state from "starting" to "running".

At this moment the start torque hands over to the normal demand. The two values are rarely equal. A short ramp
between them avoids a jump, in the same way as the blending in [note 01](01_engine_coordinator.md).

#### 3. Worked Example

All numbers are invented. The start torque comes from a curve over the coolant temperature. Between the points the software
interpolates.

| Coolant temperature | −20 °C | 20 °C | 80 °C |
|---|---|---|---|
| Start torque, inner | 90 Nm | 60 Nm | 40 Nm |

**Step 1: the quantity.** The warm engine has the efficiency of note 04, 4 Nm per mg. At 0 °C we assume 2.5 Nm per mg.

| Start at | Start torque | Quantity |
|---|---|---|
| 0 °C | halfway between 90 and 60 = 75 Nm | 75 ÷ 2.5 = **30 mg** |
| 80 °C | 40 Nm | 40 ÷ 4 = **10 mg** |

The cold start needs three times the fuel. The torque is 1.875 times higher, and the efficiency makes the
quantity 1.6 times higher: 1.875 × 1.6 = 3.

**Step 2: the handover.** The warm engine reaches the end of start with 40 Nm. The idle demand of note 02 is 25 Nm
inner torque. A direct change would be a step of 15 Nm. The software uses a ramp of 0.5 s:

| Time after the end of start | Calculation | Torque |
|---|---|---|
| 0 s | 40 − 0.0 × 15 | 40 Nm |
| 0.2 s | 40 − 0.4 × 15 | 34 Nm |
| 0.5 s | 40 − 1.0 × 15 | 25 Nm |

After 0.5 s the normal torque path has taken over completely.

#### 4. Elsewhere

A simple controller can start without a torque value: one map gives the start quantity directly from
temperature and speed. This is easy to tune. The disadvantage is a second path to the injection
beside the torque path, and a jump when the paths change over.

In a hybrid vehicle the electric machine can bring the engine to idle speed before the first injection. Then
phases 3 and 4 nearly disappear, and the end of start is mainly a handover of torque.

**Related**
- [01 · Engine coordinator](01_engine_coordinator.md)
- [03 · Torque coordination](03_torque_coordination.md)
- [07 · Engine timers](07_engine_timers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
