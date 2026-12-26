---
id: ecu-asw-exhaust-aftertreatment-n-01-exhaust-model
title: Exhaust model
kind: concept
packages: [NeoExhMod]
sources:
  code:
    - { package: NeoExhMod, path: "NeoExhMod" }
status: reviewed
---

# Cornell Notes

## Topic: Exhaust model

### Cue Column
- Which four quantities does an exhaust model describe?
- Why does the gas arrive cooler at the end of a pipe?
- What decides how fast a catalyst follows the gas temperature?
- How do you get the oxygen in the exhaust without a sensor?

### Notes Section

#### 1. Essence

![Five cards. Engine out: 1.00 millimole of NOx and 1.0 milligram of soot. Oxidation catalyst: nitrogen dioxide from 0.1 to 0.5 millimole. Filter: soot from 1.0 to 0.01 milligram. Dosing: 0.95 millimole of ammonia. SCR catalyst: NOx from 1.00 to 0.05 millimole](assets/01_exhaust_model-one-second-of-exhaust.svg)
*One second of an invented exhaust. All notes of this topic use this example. Each card is explained in a note of its own: cards 2 to 5 in notes [04](04_oxidation_catalyst.md), [05](05_particulate_filter.md), [08](08_dosing_control.md) and [07](07_scr_catalyst_and_control.md).*

The [after-treatment basics](../../../../02_Automotive_Concepts/README.md) explain which device removes which pollutant. This note is
about the gas between the devices. An **exhaust model** calculates its state at places where no sensor is, or before
a sensor could react.

| Quantity | Simple textbook idea |
|---|---|
| Mass flow | What goes in must come out: exhaust = air + fuel |
| Temperature | Heat balance of the gas and of the metal around it |
| Composition | Element balance, for example of oxygen |
| Pressure | Start at the tailpipe with ambient pressure and add each pressure drop on the way back to the engine |

##### Temperature along a pipe
The gas gives heat to the pipe, and the pipe gives heat to the air outside. In steady state the gas temperature falls
along the pipe like this:

$$T_{out} = T_{amb} + (T_{in} - T_{amb}) \cdot e^{-\frac{h A}{\dot m \, c_p}}$$

$hA$ describes how well heat passes to the outside. $\dot m\,c_p$ is the heat that the gas flow carries per
kelvin. A small flow therefore cools down more than a large one. The formula treats $hA$ as constant, which is a simplification.

##### Temperature over time
Pipes and catalysts are heavy. A catalyst brick first has to take up heat itself. The simplest model is a **first-order lag**:

$$\frac{dT_{cat}}{dt} = \frac{T_{gas} - T_{cat}}{\tau}, \qquad \tau = \frac{m_{cat} \, c_{cat}}{\dot m \, c_p}$$

The time constant $\tau$ is not constant. With half the gas flow it doubles, because the gas brings only half the heat.
A better model divides the brick into several slices. Then the heat moves through it like a slow wave.

##### Lambda and oxygen
Lambda ($\lambda$) is the air mass divided by the air mass that the fuel needs. A lean exhaust still contains
the unused part of the air. So a model that knows air and fuel also knows the oxygen. Such a **lambda model** gives a
second, independent value beside a sensor.

##### Model and sensor together
A model is fast and gives hidden values, but it drifts away from the real part. A sensor is true at one place, but slow. A common solution is
an **observer**: the model runs all the time, and the difference to a sensor corrects it a little in each step.

#### 2. In the Reference Package

The package is `NeoExhMod`. Its subject is the model of the exhaust gas. The folder names show these kinds of building blocks:

| Building block | Role |
|---|---|
| Models | Calculate temperatures and lambda |
| Coordination and interface | Collect the parts and offer the results to other packages |
| Library | Functions that several components share |

The notes of this topic name the packages and their purpose only. A project chooses devices and functions.
Diagnosis belongs to each package. The general mechanisms are the same for all packages of the topic:

| Question | Where to read |
|---|---|
| How is a function called? | [Process concept](../../../10_RTE-and-Legacy-Processes/01_learning/06_process_concept.md), [processes and rasters](../../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md) |
| How are values tuned? | [Calibration and measurement](../../../11_Basic-Software/15_Calibration-and-Measurement/README.md) |
| Where do faults go? | [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md) |
| How are sensors and actuators wrapped? | [Application architecture](../../01_Application-Architecture/README.md) |

```mermaid
flowchart LR
  I["Air, fuel,<br/>engine state"] --> M["NeoExhMod<br/>exhaust model"]
  S["Sensor values"] --> M
  M --> T["Temperature<br/>management"]
  M --> C["Catalyst and<br/>filter functions"]
  M --> D["Dosing"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  class I,M,T,C,D app
  class S ecu
```
*A general picture: the exhaust model is a supplier of values for the functions behind it.*

#### 3. Worked Example

All values are invented. The engine takes in 48 g/s of air and 2 g/s of fuel. The gas has $c_p$ = 1.1 J/(g·K).

**Flow and oxygen**

1. Exhaust: 48 + 2 = 50 g/s. Per kelvin it carries 50 × 1.1 = 55 W.
2. The fuel needs 2 × 14.5 = 29 g/s of air. So λ = 48 ÷ 29 = 1.66.
3. Unused air: 19 g/s. Air has 23.2 % oxygen by mass, so 4.41 g/s of oxygen are left. This is 8.8 % of the exhaust.

**Pipe.** The gas enters with 400 °C, outside are 20 °C, and $hA$ is 5.5 W/K.

| Gas flow | Exponent | Temperature at the end |
|---|---|---|
| 50 g/s | 5.5 ÷ 55 = 0.1 | 20 + 380 × 0.905 = **364 °C** |
| 25 g/s | 5.5 ÷ 27.5 = 0.2 | 20 + 380 × 0.819 = **331 °C** |

**Catalyst brick.** It has 2.2 kg, 1.0 J/(g·K) and 200 °C. The gas suddenly has 400 °C.

1. τ = 2200 ÷ 55 = 40 s.
2. A program with a step of 1 s adds (400 − 200) ÷ 40 = 5 K in the first step, then 4.9 K, and so on.
3. The exact solution of the formula gives 326 °C after 40 s and 390 °C after 120 s. The program with steps of 1 s is about 1 K away from it.
4. With 25 g/s the time constant is 80 s. The brick needs twice as long for the same change.

#### 4. Elsewhere

| Approach | Strong point | Weak point |
|---|---|---|
| Sensor at every place | No model error | Cost, slow sensors, nothing inside a brick |
| First-order lag | Small and easy to calibrate | No temperature profile |
| Brick in slices | Shows the heat wave | More memory and computing time |
| Detailed simulation on a PC | Used for the design of the devices | Too slow for an ECU |

**Related**
- [02 · Exhaust temperature management](02_exhaust_temperature_management.md)
- [Air System](../../02_Air-System/README.md), the same ideas on the intake side
- [Control theory](../../../../../02_Software/14_Control-Theory/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
