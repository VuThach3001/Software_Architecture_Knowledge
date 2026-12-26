---
id: ecu-asw-vehicle-and-powertrain-n-05-speed-control
title: Speed control
kind: concept
packages: [NeoSpdCtl]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.3.2" }
    - { release: R19-11, document: EXP_AIChassis, section: "4.1.3, 4.5" }
  code:
    - { package: NeoSpdCtl, path: "NeoSpdCtl" }
    - { package: NeoSpdCtl, path: "NeoSpdCtl/NeoLIGov_PGovr/neoligov_pgovr.c" }
status: reviewed
---

# Cornell Notes

## Topic: Speed control

### Cue Column
- Which two speeds can "speed control" mean?
- What do the proportional and the integral part of a controller do?
- Which speed does `NeoSpdCtl` work with?
- Why does the sample time belong in the formula of the integral part?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Set speed"] --> E(("−"))
    A["Actual speed"] --> E
    E --> P["Proportional part<br/>reacts now"]
    E --> I["Integral part<br/>removes the rest"]
    P --> T["Torque or<br/>acceleration"]
    I --> T
    T --> V["Engine or vehicle"]
    V --> A
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class S,A,E,P,I,T,V app
```
*The same loop works for the engine speed and for the vehicle speed. Only the plant is different.*

"Speed control" has two meanings in a vehicle:

| | Engine speed control | Vehicle speed control |
|---|---|---|
| Controlled value | rpm of the crankshaft | km/h of the vehicle |
| Typical case | Idle, or speed match during a shift | Cruise control |
| Output | Torque of the engine | Acceleration or torque at the wheels |
| Reaction of the plant | Tenths of a second | Several seconds |
| Set value from | Software functions | Driver |

Both use the same loop. The **error** is the set speed minus the actual speed. A **proportional** part reacts
at once to the error. An **integral** part adds up the error over time, until nothing is left.

AUTOSAR puts the two in different places. Engine speed control belongs to the torque and mode management
of the engine (`EXP_AIPowertrain` 5.3.2). The powertrain coordinator collects the
speed wishes from all sources (5.1). Cruise control belongs to the chassis domain. It turns the set speed into
a wanted acceleration (`EXP_AIChassis` 4.1.3), and the longitudinal control of the vehicle turns this into
torque requests (4.5).

#### 2. In the Reference Package

##### The name means the engine

`NeoSpdCtl` is about the **engine** speed. It holds the desired engine speed at idle and the idle governor.
It holds no cruise control. The vehicle speed control in this note is general knowledge.

##### Set value and controller are separate

The package shows a clean split:

- **Which speed is wanted?** One component publishes the lower desired engine speed, in other words the idle set
  speed. The value has a fixed name and a fixed unit in the software.
- **How is the speed reached?** `NeoLIGov_PGovr` compares a desired speed with the actual speed and calculates a
  torque.
- **Who adds everything?** The torque coordination of the engine.

This split has a practical effect. The idle speed can be tuned without a change of the governor, and the governor
can be tuned without a change of the idle speed.

Functions that do not control the speed can use the set speed as well. It tells them where idle is.

##### Several wishes, one value

Several functions can have a wish about the idle speed. A cold engine, a consumer such as the generator, or a
gearbox may want a higher one. In general the **highest** wish wins, because it fulfils all the others too.
[Note 07](07_electrical_supply.md) shows such a wish from the electrical supply.

##### How often should a governor calculate?

A combustion engine changes its torque only with a combustion. This sets the natural rhythm of an engine speed governor. An
invented four-stroke engine with three cylinders turns at 900 rpm:

- 900 rpm are 15 turns per second. Each cylinder burns once in two turns, so there are 15 / 2 × 3 = 22.5 combustions per second.
- The time between two combustions is 1 / 22.5 = 0.044 s, or 44 ms. At 3,000 rpm it is only 13 ms.

```mermaid
flowchart LR
    N["Speed after the<br/>last combustion"] --> E["Error"]
    E --> G["Governor<br/>torque"]
    G --> C["Next<br/>combustion"]
    C --> N
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class N,E,G,C app
```
*The loop closes once per combustion. A governor that runs more often sees no new effect.*

A calculation in a fixed time either runs too often at low speed or too rarely at high speed. A calculation in step with the
engine fits at each speed, but then its time step changes. The formula of the integral part must know this.

The neighbour topic shows where the governor torque goes: [Engine Coordination](../../06_Engine-Coordination/README.md).

#### 3. Worked Example

A PI controller for an engine speed. This is a textbook form with invented numbers. It describes no product.

- Set speed: 900 rpm, sample time: 0.1 s (long, so that a change is visible in each step)
- Proportional gain: 0.1 Nm per rpm
- Integral gain: 0.2 Nm per (rpm · s)
- Integral part before the first step: 3.0 Nm

In each step: `integral = integral + 0.2 × error × 0.1`, then `torque = 0.1 × error + integral`.

| Step | Actual speed | Error | Proportional | Integral | Torque |
|---|---|---|---|---|---|
| 1 | 860 | 40 | 4.0 | 3.80 | **7.80 Nm** |
| 2 | 877 | 23 | 2.3 | 4.26 | **6.56 Nm** |
| 3 | 888 | 12 | 1.2 | 4.50 | **5.70 Nm** |
| 4 | 895 | 5 | 0.5 | 4.60 | **5.10 Nm** |

What the table shows:

- The proportional part is largest at the beginning and disappears with the error.
- The integral part grows slowly and keeps its value. After step 4 it gives 4.60 Nm, also when the error becomes
  zero. The engine needs such a constant torque to hold the speed.
- With a proportional part alone the torque at zero error would be 0 Nm. The engine would then settle below
  900 rpm.

**The sample time matters.** If the same code runs every 0.2 s but still multiplies by 0.1, the integral part
grows only half as fast. Good code takes the real time step as an input.

A real controller also stops the integral part when the output cannot follow any more. Otherwise the integral
grows without use and the speed overshoots later. This effect is called **wind-up**.

#### 4. Elsewhere

Vehicle speed control is usually built as two loops. The outer loop turns the speed error into a wanted
acceleration. The inner part turns the acceleration into torque, with the driving resistance as a pre-control.
The next note follows this path: [06 · Driver assistance interface](06_driver_assistance_interface.md).

Instead of a PI controller, many projects use a pre-control with a model and leave only a small rest to the
controller. The better the model, the less the controller has to do.

**Related**
- [01 · Powertrain coordination](01_powertrain_coordination.md)
- [07 · Electrical supply](07_electrical_supply.md)
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
