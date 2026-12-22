---
id: ecu-asw-combustion-n-06-lambda-adaptation
title: Lambda adaptation
kind: concept
packages: [NeoLamAd, NeoInjSys, NeoEngDem]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoLamAd, path: "NeoLamAd/NeoFMA_CtlCalc/neofma_ctlcalc.c" }
    - { package: NeoLamAd, path: "NeoLamAd/NeoFMO_CorValCalc/neofmo_corvalcalc.c" }
    - { package: NeoLamAd, path: "NeoLamAd/NeoSmkLim_InjMassLim/neosmklim_injmasslim.c" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_SmkLimCalc/neoengreq_smklimcalc.c" }
status: draft
---

# Cornell Notes

## Topic: Lambda adaptation

### Cue Column
- What can a lambda sensor say about the injected fuel?
- What is the difference between a control loop and an adaptation?
- Which two subjects have their place in the package `NeoLamAd`?
- Why does the learned offset approach the true error only step by step?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Air mass"] --> R["Fuel that really<br/>burned"]
    L["Lambda sensor"] --> R
    R --> D["Deviation from<br/>the request"]
    D --> M["Learned<br/>offset"]
    M --> Q["Next fuel<br/>quantity"]
    Q --> R
    classDef phy fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class A,L phy
    class R,D,M,Q app
```
*The textbook principle: air mass and λ together reveal the real fuel mass. The learned offset closes the gap to the request.*

**λ** (lambda) compares the air in the cylinder with the air that the fuel needs. At λ = 1 there is exactly
enough air. A diesel engine normally works with more air, so λ is above 1. The terms are introduced in
[Automotive Concepts](../../../../02_Automotive_Concepts/README.md).

The ECU knows how much fuel it *requested*. An aged injector may deliver a little more or less. The
**lambda sensor** in the exhaust gas shows the result. With the air mass and the air demand of the fuel
*L* (kilograms of air per kilogram of fuel):

`real fuel mass = air mass / (λ × L)`

Two ideas are often mixed up:

- A **control loop** reacts to the deviation of now. It must find its value again when the situation changes.
- An **adaptation** remembers. It stores a slow correction and applies it at once the next time, before
  any deviation is visible.

An adaptation is slow on purpose. The sensor sits behind the engine, so its signal arrives late, and it
contains noise. A single value proves nothing. Only a deviation that stays is worth learning.

The same relation works in the other direction. If λ must not fall below a wanted value, the air mass
gives the largest useful fuel mass. Too much fuel for the air produces soot. This second use is the
**smoke limitation**.

AUTOSAR names the coordination of air and fuel as a part of the torque management of the engine
(`EXP_AIPowertrain` 5.3.2). It does not list an adaptation as a component of its own.

#### 2. In the Reference Package

Parts 1 and 3 explain the textbook principle. They do not describe a calculation of the product. This part
shows only where the two subjects have their place.

`NeoLamAd` has six C files in four groups:

| Group | Meaning | Tasks |
|---|---|---|
| `NeoFMA_…` (one file) | Fuel mean value adaptation: interface for correction signals | `NeoTask_SyncS0`, `NeoTask_SyncS1` |
| `NeoFMO_…` (one file) | Fuel mass observer: interface for correction signals | 20 ms |
| `NeoSmkLim_…` (three files) | Smoke limitation | 20 ms |
| `NeoCoES_…` (one file) | Service functions for the workshop tester | 100 ms |

> [!NOTE]
> How a product corrects or limits the fuel belongs to its emission strategy. This note leaves it out on
> purpose and shows only the package structure and the signal path.

##### The signal path

```mermaid
flowchart LR
    AIR["Air system<br/>air mass"] --> SL["NeoSmkLim<br/>smoke limitation"]
    FM["NeoFMA, NeoFMO<br/>correction signals"] --> INJ["NeoInjSys<br/>fuel quantity"]
    SL -->|"as fuel"| INJ
    SL -->|"as fuel"| ER["NeoEngReq_SmkLimCalc<br/>in NeoEngDem"]
    ER -->|"as torque"| TQ["Torque limit"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class AIR,SL,FM,INJ,ER,TQ app
```
*Two subjects share one package. Both end at the fuel quantity, and the limit also exists as a torque.*

##### Why an interface has its own component

The component gives a signal a fixed name, a fixed unit and a fixed place in the schedule. A reader in the
injection functions depends only on this interface. It does not need to know how a value is calculated.
Other packages use the same pattern, for example the choice of the signal source in
[note 01](01_combustion_control.md).

##### One limit, two units

Injection thinks in fuel, the torque path thinks in newton metres. So the smoke limit is needed twice.
`NeoEngReq_SmkLimCalc` expresses the fuel limit as a torque
([Engine Coordination](../../06_Engine-Coordination/README.md)).

If a limit acted only at the injector, the torque functions would believe in a torque that the engine cannot
deliver. `EXP_AIPowertrain` 5.3.2 keeps the torque set point, its realization and the determination of the
engine torque in one component. All three must match.

#### 3. Worked Example

All numbers are invented. The cylinder holds 870 mg of air. The fuel needs 14.5 mg of air per mg. The
request is 40 mg, so the expected λ is 870 / (40 × 14.5) = **1.5**.

**Find the error.** The sensor shows λ = 1.4286.

- Real fuel: 870 / (1.4286 × 14.5) = **42 mg**.
- The injector delivers 2 mg too much.

**Learn step by step.** Each step moves the learned offset by a quarter of the remaining difference. The
true error stays 2 mg.

| Step | Learned offset | Delivered fuel | λ |
|---|---|---|---|
| 0 | 0 mg | 42.00 mg | 1.429 |
| 1 | 0.50 mg | 41.50 mg | 1.446 |
| 2 | 0.88 mg | 41.13 mg | 1.459 |
| 3 | 1.16 mg | 40.84 mg | 1.469 |
| 4 | 1.37 mg | 40.63 mg | 1.477 |

The offset approaches 2 mg and λ approaches 1.5. A larger share per step would be faster, but it would
also learn the noise of the sensor.

**Use the relation as a limit.** Assume that λ must not fall below 1.25. The largest fuel mass is
870 / (1.25 × 14.5) = **48 mg**.

**What if the air mass is wrong?** The sensor reads 5 % too much, 913.5 mg. The limit becomes
913.5 / 18.125 = 50.4 mg. With the real 870 mg this gives λ = 870 / (50.4 × 14.5) = **1.19**. The limit is
only as good as the air signal.

#### 4. Elsewhere

A petrol engine with a three-way catalyst must stay close to λ = 1. There the lambda control is a
fast loop, and the adaptation is known as **fuel trim**: a short-term trim is the output of the loop, and a
long-term trim is the learned part.

Another way to find an injector error needs no exhaust gas sensor. The ECU makes a very small test injection and
looks at the reaction of the crankshaft speed. This finds the error of each single injector. A shared lambda
sensor sees the mixture of all cylinders.

**Related**
- [01 · Combustion control](01_combustion_control.md)
- [Fuel and Injection](../../03_Fuel-and-Injection/README.md)
- [Engine Coordination](../../06_Engine-Coordination/README.md)
- [Air System](../../02_Air-System/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
