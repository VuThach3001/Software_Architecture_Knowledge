---
id: ecu-asw-combustion-n-04-misfire-detection
title: Misfire detection
kind: concept
packages: [NeoMisfDet, NeoEpm]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1" }
  code:
    - { package: NeoMisfDet, path: "NeoMisfDet" }
    - { package: NeoEpm, path: "NeoEpm" }
status: reviewed
---

# Cornell Notes

## Topic: Misfire detection

### Cue Column
- What is a misfire, and why does the law care about it?
- How does a missing combustion show up in the crankshaft speed?
- Why does the calculation use the square of the speed?
- What does the law ask for, and what does a designer still have to decide?
- Which packages work together, and what is the job of each one?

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
(OBD) laws ask for misfire monitoring. The
general rules of OBD are explained in [System Diagnosis](../../08_System-Diagnosis/README.md) and
[Automotive Concepts](../../../../02_Automotive_Concepts/README.md).

**What the law asks.** A public example is the OBD II regulation of the Californian authority CARB
([13 CCR 1968.2](https://www.law.cornell.edu/regulations/california/13-CCR-1968.2)). It treats petrol engines in (e)(3) and diesel engines in
(f)(3). In short:

| Point | Petrol, (e)(3) | Diesel, (f)(3) |
|---|---|---|
| What is a fault? | So many misfires that the catalyst can be damaged, or that the emissions rise above a limit | In the basic rule, a cylinder that misfires all the time |
| Which cylinder? | It must be identified, with exceptions | It must be identified as far as this is possible without extra hardware |

The law describes the result and not the method. So the method is engineering work.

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
| The teeth of the wheel are not perfectly placed | Know the error of the wheel and correct the times |
| Healthy cylinders differ a little from each other | Allow for the normal spread |
| The car accelerates or slows down | Compare several segments and subtract the common trend |

AUTOSAR lists speed, position and their plausibility checks under one component (`EXP_AIPowertrain`
5.3.1). Misfire detection is a user of these signals.

#### 2. In the Reference Package

The package `NeoMisfDet` has this job. It belongs to the combustion functions of the application software.

> [!NOTE]
> This note gives the principle, the legal background and the place of the function. How the product decides that a combustion was
> missing belongs to its diagnosis strategy and is left out on purpose.

##### Position

```mermaid
flowchart LR
    EP["NeoEpm<br/>engine position"] -->|"times and<br/>angles"| MD["NeoMisfDet<br/>misfire detection"]
    MD -->|"result"| FM["Fault<br/>management"]
    FM --> ME["Fault memory<br/>and lamp"]
    FM --> TS["Diagnostic<br/>services"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef cd fill:#fff3b0,color:#152f43
    classDef srv fill:#e6d9ff,color:#152f43
    class MD app
    class EP cd
    class FM,ME,TS srv
```
*The monitor stands in the middle: it receives a signal and delivers a result. It neither reads the sensor nor switches on the lamp.*

##### Three packages, three jobs

| Part | Question | Why it is separate |
|---|---|---|
| `NeoEpm` | Where is the crankshaft, and how fast is it? | Injection and many other functions need the same signal |
| `NeoMisfDet` | Was there a combustion? | This is knowledge about the engine |
| Fault management | Is the fault confirmed? Must it be stored and shown? | The rules are the same for every fault in the ECU |

The border between the last two matters most. A monitor reports what it has found. It does not decide alone about the lamp.
[Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md) explains how a reported result becomes a stored fault. In AUTOSAR,
this is the job of the Diagnostic Event Manager (Dem).

##### What every misfire monitor needs

These blocks follow from the principle in part 1. They are general and not a list of the components in the package.

1. **A clean signal.** One time for each combustion, as free as possible from errors of the wheel.
2. **A measure for uneven running.** It should show the missing work and not the engine speed. This is the idea of the squares.
3. **A comparison.** A healthy engine never runs perfectly evenly. So the measure is compared with what is normal at this speed and load. At
   low load a combustion delivers little work, and a missing one is hard to see.
4. **Counting.** One single misfire is no fault yet. The law speaks about shares of misfires, so results must be collected over many combustions.
5. **A report** to the fault management.

##### Two ways to be wrong

Every monitor can make two mistakes, and both cost something:

| Mistake | Consequence |
|---|---|
| A real misfire is not seen | The emissions rise, and a catalyst can be damaged |
| A healthy combustion is called a misfire | The lamp comes on, and a workshop looks for a fault that does not exist |

A more sensitive comparison makes the first mistake rarer and the second one more frequent. A less sensitive one does the opposite. A
better signal is the only way to improve both. This is why so much work goes into the wheel ([note 05](05_torque_correction.md)) and
not only into the decision itself.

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
