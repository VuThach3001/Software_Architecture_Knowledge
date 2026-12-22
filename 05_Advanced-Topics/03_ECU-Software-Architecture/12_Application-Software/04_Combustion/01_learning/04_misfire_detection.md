---
id: ecu-asw-combustion-n-04-misfire-detection
title: Misfire detection
kind: concept
packages: [NeoMisfDet, NeoEpm]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1" }
  code:
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_SegTiCalcn/neomisfdet_segticalcn.c" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_SegTiAdpn/neomisfdet_segtiadpn.c" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_DnCalcn/neomisfdet_dncalcn.c" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_DnAdpn/neomisfdet_dnadpn.c" }
    - { package: NeoMisfDet, path: "NeoMisfDet/NeoMisfDet_StcIfDSM/neomisfdet_stcifdsm.c" }
status: draft
---

# Cornell Notes

## Topic: Misfire detection

### Cue Column
- What is a misfire, and why does the law care about it?
- How does a missing combustion show up in the crankshaft speed?
- Why does the calculation use the square of the speed?
- Which building blocks lie between a tooth time and a fault report?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    M["One combustion<br/>is missing"] --> E["Less energy for<br/>the crankshaft"]
    E --> T["The next segment<br/>takes longer"]
    T --> D["Detection<br/>and statistics"]
    D --> F["Fault<br/>management"]
    classDef phy fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef srv fill:#e6d9ff,color:#152f43
    class M,E,T phy
    class D app
    class F srv
```
*The ECU does not see the missing combustion itself. It sees that the crankshaft became slower.*

A **misfire** is a combustion that does not happen or is much too weak. The unburnt fuel goes into the
exhaust system. It raises the emissions and can overheat a catalyst. For this reason, on-board diagnosis
(OBD) laws ask for misfire monitoring, for example the OBD II regulation of the Californian authority CARB. The
general rules of OBD are explained in [System Diagnosis](../../08_System-Diagnosis/README.md) and
[Automotive Concepts](../../../../02_Automotive_Concepts/README.md).

The textbook method needs no extra sensor. The crankshaft carries a toothed wheel. The time between two teeth
gives the speed. A **segment** is the crank angle that belongs to one combustion, and the **segment
time** is the time for this angle.

The crankshaft and flywheel store the energy

$$E = \tfrac{1}{2}\,J\,\omega^2$$

with the moment of inertia *J* and the angular speed *ω*. A combustion adds energy, the load takes energy
away. When a combustion is missing, *ω²* drops. The change of *ω²* is proportional to the missing work,
at any speed. The change of the time alone is not. This is why the calculation uses squares.

Three effects disturb this simple picture, and textbooks name a remedy for each:

| Disturbance | Remedy |
|---|---|
| The teeth of the wheel are not perfectly placed | Learn the error of the wheel and correct the times |
| Healthy cylinders differ a little from each other | Learn an offset for each cylinder |
| The car accelerates or slows down | Compare several segments and subtract the common trend |

AUTOSAR lists speed, position and their plausibility checks under one component (`EXP_AIPowertrain`
5.3.1). Misfire detection is a user of these signals.

#### 2. In the Reference Package

`NeoMisfDet` has 22 component folders with 22 C files. That is a lot for one question. The reason is that
each step has its own component.

> [!NOTE]
> This note shows building blocks and data flow only. How the product decides that a combustion was
> missing, and when it does so, belongs to the diagnosis strategy of a project and is left out on purpose.

##### The main chain

```mermaid
flowchart TB
    EP["NeoEpm<br/>engine position"] --> S1["NeoMisfDet_SegTiCalcn<br/>segment time"]
    S1 --> S3["NeoMisfDet_DnCalcn<br/>engine roughness"]
    S1 --> S2["NeoMisfDet_SegTiAdpn<br/>wheel correction"]
    S2 --> S1
    S3 --> S5["NeoMisfDet_DnEvln<br/>evaluation"]
    S3 --> S4["NeoMisfDet_DnAdpn<br/>cylinder correction"]
    S4 --> S3
    S5 --> S6["NeoMisfDet_SigSeln<br/>assign to a cylinder"]
    S6 --> S7["Statistics<br/>components"]
    S7 --> S8["NeoMisfDet_StcIfDSM<br/>report"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef cd fill:#fff3b0,color:#152f43
    class S1,S2,S3,S4,S5,S6,S7,S8 app
    class EP cd
```
*The signal runs from top to bottom. Two learning components feed their result back into the step before.*

| Step | Component | Purpose |
|---|---|---|
| 1 | `NeoMisfDet_SegTiCalcn` | Provides one segment time per combustion |
| 2 | `NeoMisfDet_SegTiAdpn` | Provides the correction for the errors of the wheel |
| 3 | `NeoMisfDet_DnCalcn` | Turns segment times into **engine roughness**, a measure of the uneven running |
| 4 | `NeoMisfDet_DnAdpn` | Provides the correction for differences between healthy cylinders |
| 5 | `NeoMisfDet_DnEvln`, `NeoMisfDet_ThdCalcn` | Evaluate the roughness, prepare the reference values for it |
| 6 | `NeoMisfDet_SigSeln` | Assigns the result to a cylinder |
| 7 | Statistics components, `NeoMisfDet_StcIfDSM` | Collect the results, hand them to the fault management |

The table is ordered by the data flow. It is not the order of the calls. The two
corrections run after the evaluation, so their result serves a later segment.

##### Separate the fast from the slow

The chain itself runs in `NeoTask_SyncS0`, which is tied to the crankshaft. Values that change slowly are
prepared in periodic tasks. The report to the fault management runs in tasks of 50 ms and 100 ms. How a
fault is then confirmed and stored is the job of
[Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md).

This split is a common pattern. The engine-synchronous task must be short, because at high speed it
starts very often. Everything that can wait moves to a periodic task.

##### Side components

| Component | Purpose |
|---|---|
| `NeoMisfDet_Srv06` | Prepares results for the OBD service that reads monitoring results (service $06) |
| `NeoMisfDet_MisfGenr` | Creates artificial misfires for tests on a healthy engine |
| `NeoMisfDet_Lib` | Shared functions |

#### 3. Worked Example

All numbers are invented. The engine has three cylinders, so a segment is 240° long, or 4.189 rad. The
inertia is 0.25 kg·m². The engine delivers 160 Nm of inner torque against an equal load. One combustion
delivers 160 Nm × 4.189 = 670 J.

| Segment | Time | ω = 4.189 / time | ω² |
|---|---|---|---|
| 1 | 20.0 ms | 209.4 rad/s | 43,865 |
| 2 | 20.0 ms | 209.4 rad/s | 43,865 |
| 3 | 21.3 ms | 196.7 rad/s | 38,674 |
| 4 | 21.3 ms | 196.7 rad/s | 38,674 |

Energy change between two segments: ΔE = ½ × 0.25 × Δω².

- 1 → 2: 0 J. Combustion and load are in balance.
- 2 → 3: 0.125 × (38,674 − 43,865) = **−649 J**. This is almost the 670 J of one combustion. It is missing.
- 3 → 4: 0 J. The engine is slower now, but the combustion is healthy again.

Segment 4 shows why the **difference** counts. Its time is as long as in segment 3, but nothing is wrong
in it.

**A slow deceleration.** Assume that every segment takes 0.1 ms longer than the one before: 20.0, 20.1,
20.2, 20.3 ms. The energy falls by 54 J, 54 J and 53 J. No cylinder stands out. A comparison over several
segments recognises this trend and can subtract it.

#### 4. Elsewhere

A **pressure sensor** in the cylinder shows a misfire directly, but it is expensive. Petrol engines can
measure the **ion current**: after the spark, the hot gas between the electrodes conducts electricity
only if the mixture burns. Both methods look at the cylinder itself and are not disturbed by a rough road.

The speed method becomes harder with many cylinders and at high speed. The work of one combustion is then
small compared with the energy in the flywheel, and small errors of the wheel weigh more.
[Note 05](05_torque_correction.md) calculates such an error.

**Related**
- [01 · Combustion control](01_combustion_control.md)
- [05 · Torque correction](05_torque_correction.md)
- [System Diagnosis](../../08_System-Diagnosis/README.md)
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
