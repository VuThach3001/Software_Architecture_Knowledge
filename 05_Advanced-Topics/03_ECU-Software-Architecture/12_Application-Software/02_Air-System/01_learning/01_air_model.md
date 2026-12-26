---
id: ecu-asw-air-system-n-01-air-model
title: Air model
kind: concept
packages: [NeoAirMod]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.3" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod" }
    - { package: NeoAirMod, path: "NeoAirMod/__NeoAirMod/neoairmod.h" }
    - { package: NeoAirMod, path: "NeoAirMod/__NeoAirMod/neoairmod_neoparvar.xml" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoAirMod_If/neoairmod_if.c" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoASMod_AxisPoints" }
status: reviewed
---

# Cornell Notes

## Topic: Air model

### Cue Column
- Why calculate the air mass when a sensor measures it?
- What does volumetric efficiency correct?
- What does a pipe volume do to the air flow?
- What does `NeoAirMod` define, and what does a project choose?

### Notes Section

#### 1. Essence

![Five cards: demand from 160 to 220 newton metres, set point from 150 to 200 kilopascals, turbocharger vanes from 40 to 67 percent, sensor from 1200 to 1700 counts, air mass from 882 to 1176 milligrams](assets/01_air_model-demand-to-air-mass.svg)
*The example of all four notes. The values are invented. This note explains card 5, [note 02](02_boost_control.md) card 3, [note 03](03_boost_setpoint.md) card 2 and [note 04](04_air_sensors.md) card 4.*

An **air model** calculates values of the air path that are not measured, or not measured at the right place.
The most important result is the air mass in one cylinder.

##### Why a model beside a sensor

- **Place.** An air mass sensor sits at the start of the intake pipe. The cylinder is at the other end. While the
  pressure rises, part of the measured air stays in the pipes.
- **Number.** A model gives pressures and flows at places without a sensor.
- **Check and substitute.** Two independent values can be compared. If the sensor fails, the model value
  can replace it.

A model has errors too, because real parts age and differ. So the usual solution uses both: the sensor keeps the
model accurate, and the model gives the fast or hidden values.

##### Three textbook equations

| Part | Equation | Meaning |
|---|---|---|
| Cylinder | m = η · p · V / (R · T) | Ideal gas law with a correction |
| Throttle or valve | ṁ = A · p₁ / √(R · T₁) · ψ(p₂/p₁) | Flow through a narrow opening |
| Pipe volume | dp/dt = R · T / V · (ṁ_in − ṁ_out) | Air that does not leave raises the pressure |

- **η** is the **volumetric efficiency**: the real air mass divided by the mass that would fill the cylinder at
  manifold pressure and temperature. It depends mainly on engine speed and pressure.
- **A** is the effective open area. **ψ** depends only on the pressure ratio. Below a ratio of about 0.53 the
  air reaches the speed of sound in the opening. Then a lower pressure p₂ no longer increases the flow.
- **R** is the gas constant of air, 287 J/(kg·K). Pressures are absolute and temperatures are in kelvin.

The pipe equation is an integrator. This is the reason why air is slow. AUTOSAR gives the same reason for the slow torque
response to the throttle: the fluid dynamics in the manifold (`EXP_AIPowertrain` 3.3).

#### 2. In the Reference Package

```mermaid
flowchart LR
  S["Sensor values"] --> B
  P["Actuator positions"] --> B
  subgraph B["Model building blocks"]
    direction TB
    C["Compressor<br/>and turbine"] --> M["Intake volumes"]
    M --> V["Volumetric<br/>efficiency"]
    O["Pressure observer"] --> M
  end
  B --> I["NeoAirMod_If<br/>interface values"]
  B --> U["Boost control,<br/>injection, torque"]
  I --> D["Actuator functions"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef ecu fill:#d9f2d9,stroke:#5b8c5b,color:#193c2c
  class C,M,V,O,I,U app
  class S,P,D ecu
```
*The building blocks follow the physical parts of the air path. The arrows show the textbook principle, not a real signal list.*

##### What the package defines

`NeoAirMod` defines the **interfaces and the frame** of the air model:

| Part of the package | What it does |
|---|---|
| `__NeoAirMod` | Common headers and the schedule of the package |
| `NeoAirMod_If` | Adapts model results for other functions, for example a pressure difference across a valve |
| Axis-point folders, for example `NeoASMod_AxisPoints` | Fix the size of the maps |
| Monitor components | Diagnosis functions of the air path |

The main header `neoairmod.h` names the building blocks of the model. The list reads like a drawing of the air path:

| Building block in the header | Textbook part |
|---|---|
| Compressor, turbine | The two halves of the turbocharger |
| Induction volume, intake manifold | Pipe volumes |
| Volumetric efficiency | Cylinder filling |
| Exhaust gas recirculation | Exhaust led back into the intake |
| Observer | Corrects a modelled pressure with a measured one |
| Coordination, library | Common functions for the other blocks |

The right column is the textbook meaning of the names. This note does not describe how a block calculates in the
software. The equations of part 1 are the general principle.

##### Own algorithm or shared software

The algorithm behind such a frame can be an own one or **shared software**, which a partner develops and the project
integrates. A project chooses when the software is built. The include list in the header is therefore placed
behind a **build-time switch**.

The frame makes this choice possible. Other packages read the values of the interface, for example the
manifold pressure. They do not need to know who calculates them.

##### Schedule and calibration

The schedule in `neoairmod_neoparvar.xml` puts the interface component into a faster raster and the monitors into a
slower one. These functions are **processes**: functions without parameters that a generated task calls in a
fixed order ([process concept](../../../10_RTE-and-Legacy-Processes/01_learning/06_process_concept.md)).

The axis-point folders contain constants for the **number** of support points of each map. They set the array sizes
when the software is compiled. The map values are calibration data. They can change later without a new build.

#### 3. Worked Example

All values are invented. The engine is the one of
[Engine control basics](../../../../02_Automotive_Concepts/README.md): cylinders of 0.6 litres
and 2,000 rpm, so 50 cylinder fillings per second. The charge air has 320 K and η is 0.9. The units kPa, litre and
J/(g·K) fit together and give grams.

**Steady state**

| | Before | After |
|---|---|---|
| Manifold pressure | 150 kPa | 200 kPa |
| Air per filling | 0.9 × 150 × 0.6 ÷ (0.287 × 320) = **0.882 g** | 0.9 × 200 × 0.6 ÷ (0.287 × 320) = **1.176 g** |

**During the rise**

1. At 150 kPa the cylinders take 0.882 g × 50 = 44.1 g/s.
2. The turbocharger speeds up. The sensor at the pipe inlet now reads 52 g/s.
3. The difference of 7.9 g/s fills the pipes. They have a volume of 5 litres.
4. The pressure rises by 0.287 × 320 ÷ 5 × 7.9 = 145 kPa per second, which is 3.6 kPa in 25 ms.
5. The sensor value alone gives 52 ÷ 50 = 1.04 g per filling. The cylinder gets only 0.882 g.

A function that trusts the inlet sensor at this moment would assume 18 % too much air. The model does not make
this error, because it knows the pipe volume.

The general example needs only 125 kPa for nearly the same air (870 mg). It assumes a full cylinder (η = 1) and
air of 300 K. With η = 0.9 and 320 K the same air needs 125 ÷ 0.9 × 320 ÷ 300 = 148 kPa. Both numbers fit together.

#### 4. Elsewhere

| Approach | Strong point | Weak point |
|---|---|---|
| Air mass sensor only | Direct, no model to calibrate | Wrong for the cylinder while the pressure changes |
| Pressure sensor and volumetric efficiency (*speed-density*) | Close to the cylinder | Depends on a good efficiency map |
| Physical model with observer | Works in transients, gives hidden values | More calibration and computing time |
| Data-based model, for example a neural network | Learns effects that are hard to describe | Needs much data and is hard to check outside of it |

**Related**
- [02 · Boost control](02_boost_control.md)
- [04 · Air sensors](04_air_sensors.md)
- [Engine control basics](../../../../02_Automotive_Concepts/README.md), for air mass and lambda
- [Application Architecture](../../01_Application-Architecture/README.md), for the domains of the application

### Summary Section
<!-- Written by me, from memory, after practising. -->
