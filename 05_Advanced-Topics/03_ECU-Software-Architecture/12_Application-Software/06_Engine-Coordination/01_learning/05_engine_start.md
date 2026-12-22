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
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoStSys_StrtBas/neostsys_strtbas.c" }
    - { package: NeoEngStrt, path: "NeoEngStrt/NeoStSys_StrtRmp/neostsys_strtrmp.c" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoStrtCtl_StA/neostrtctl_sta.c" }
    - { package: NeoPtDev, path: "NeoPtDev/NeoStrt_VD" }
status: draft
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

The function is spread over several packages. Most processes run in the 10 ms task, because the
starting device and the driver are slow. The parts that deal with single injections run in engine-synchronous tasks.

```mermaid
flowchart LR
    O["NeoCoPOM_OpMode<br/>request"] --> C["NeoEngStrt_StrtCoor<br/>coordinate"]
    R["NeoEngStrt_StrtSysRels<br/>releases"] --> C
    C --> I["NeoEngStrt_InjProhb<br/>hold injection"]
    C --> E["NeoEngStrt_StrtEnd<br/>detect end"]
    E --> S["NeoCoEng_StEng<br/>engine state"]
    O --> A["NeoStrtCtl_StA<br/>starter control"]
    A --> D["NeoStrt_VD<br/>starter status"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class O,C,R,I,E,S,A,D app
```
*Main data flow of a start. `NeoPwrTrn`, `NeoEngStrt` and `NeoPtDev` share the work, and `NeoCoEng` receives the result.*

| Component | What it does |
|---|---|
| `NeoEngStrt_StrtCoor` | Recognises the start order and its situation, chooses the type of start, notices an aborted or failed start |
| `NeoEngStrt_StrtSysRels` | Combines the releases and provides one coordination temperature for the start |
| `NeoEngStrt_InjProhb` | Holds the injection back until it is released |
| `NeoEngStrt_StrtEnd` | Reports "start detected" and "end of start" |
| `NeoStSys_StrtBas`, `NeoStSys_StrtRmp` | Calculate the start torque |
| `NeoStrtCtl_StA` | Controls the starting device |
| `NeoStrt_VD` | Provides the status of the starting device to other functions |
| `NeoEngStrt_Stop`, `NeoEngStrt_Strt` | Prepare a restart while the engine is stopping |

The release conditions and their thresholds are project data and are left out here.

##### Different situations, different starts

The first start after key-on differs from a restart at a traffic light. The software can also handle a driver
who changes the mind while the engine is still turning down. For each situation the coordinator chooses the
type of start from a configured list. The software supports several
starting devices. A project chooses which ones exist.

##### Start torque instead of driver demand

During the start the driver demand is meaningless. `NeoStSys_StrtBas` provides a base torque that depends
on speed and temperature. `NeoStSys_StrtRmp` adds a slow ramp if the engine needs longer, and limits the sum. The
result has four readers, and they are the ones of notes 03 and 04:

- the slow path and the fast path in `NeoTCE`,
- the forward conversion and the backward conversion in `NeoTME`.

The forward conversion uses a fixed efficiency. So the start has its own torque and its own efficiency,
but uses the same chain to the injectors.

##### The end of start

`NeoEngStrt_StrtEnd` knows several methods to detect that the engine runs by itself. The configuration
selects the method per type of start. The event moves the engine state from "starting" to "running". At
that moment both torque paths switch from the start torque to the coordinated demand.

#### 3. Worked Example

All numbers are invented. The base torque is 60 Nm. If the engine is still starting after 0.5 s, a ramp of 40 Nm
per second begins. The sum is limited to 80 Nm. The fixed start efficiency is 4 Nm per mg.

| Time | Base | Ramp | Start torque | Quantity |
|---|---|---|---|---|
| 0.25 s | 60 Nm | 0 Nm | 60 Nm | 60 ÷ 4 = 15 mg |
| 0.75 s | 60 Nm | 0.25 × 40 = 10 Nm | 70 Nm | 70 ÷ 4 = 17.5 mg |
| 1.00 s | 60 Nm | 0.50 × 40 = 20 Nm | 80 Nm | 80 ÷ 4 = 20 mg |
| 1.50 s | 60 Nm | 1.00 × 40 = 40 Nm | 80 Nm (limit) | 20 mg |

A warm engine starts within the first row, and the ramp never appears. In a very cold engine more friction must
be overcome, so the ramp helps. The limit prevents that too much fuel collects in the cylinders if nothing
ignites.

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
