---
id: ecu-asw-air-system-n-03-boost-setpoint
title: Boost setpoint
kind: concept
packages: [NeoBstSet, NeoBstCtl]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.3, 5.3.2" }
  code:
    - { package: NeoBstSet, path: "NeoBstSet" }
    - { package: NeoBstSet, path: "NeoBstSet/__NeoBstSet/neobstset.h" }
    - { package: NeoBstSet, path: "NeoBstSet/__NeoBstSet/neobstset_neoparvar.xml" }
    - { package: NeoBstSet, path: "NeoBstSet/NeoBstSet_AxisPoints/neobstset_axispoints_neoparvar.xml" }
    - { package: NeoBstCtl, path: "NeoBstCtl/__NeoBstCtl/neobstctl_neoparvar.xml" }
status: reviewed
---

# Cornell Notes

## Topic: Boost setpoint

### Cue Column
- How does a torque demand become a pressure?
- Why does the set point depend on the ambient pressure?
- What is the difference between a correction and a limit?
- Which changes need a new build, and which only new calibration data?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  D["Torque or fuel<br/>demand"] --> B["Base map"]
  N["Engine speed"] --> B
  B --> K["Corrections<br/>air temperature,<br/>ambient pressure"]
  K --> M["Minimum with<br/>the limits"]
  L["Limits<br/>turbo speed,<br/>part strength"] --> M
  M --> S["Pressure<br/>set point"]
  S --> C["Boost control"]
  classDef app fill:#cfe8ff,color:#152f43
  class D,N,B,K,M,L,S,C app
```
*First the wish, then the corrections, then the limits. The limits come last, so they always hold.*

The **boost set point** is the pressure that the air system should reach. The [boost control](02_boost_control.md) then
tries to reach it. The two tasks are separate: one decides *what* is needed, the other *how* to get there.

##### Where the number comes from

The way back from the demand to the pressure has three steps:

1. The torque demand needs a fuel mass.
2. The fuel mass needs an air mass, so that λ is high enough. **Lambda** (λ) is the real air mass divided by the
   air mass that is needed to burn the fuel.
3. The air mass needs a pressure. This is the cylinder equation of [note 01](01_air_model.md), solved for p.

Engineers do not calculate this chain in every step from physics alone. They measure the best pressure on a test bench
for many points of speed and load. The result is a **base map**. The software interpolates between the points.

##### Corrections and limits

| | Correction | Limit |
|---|---|---|
| Purpose | Keep the wanted air mass when conditions change | Protect parts or keep the compressor in its working range |
| Example | Warm air is thinner, so it needs more pressure | Maximum turbocharger speed |
| Operation | Factor or offset | Minimum selection |
| When it is wrong | Too little or too much air | Damage is possible |

The ambient pressure appears in both columns. In the mountains the compressor starts from thinner air. To reach the same
absolute pressure it must turn faster. So the maximum pressure is lower at high altitude.

A set point can also **jump**, for example when the engine changes to another operating mode with another base map. A
**ramp** moves the value from the old to the new number in small steps. This avoids a step in the torque.

#### 2. In the Reference Package

##### What the package defines

`NeoBstSet` defines the interfaces and the frame of the set-point calculation:

| File in `NeoBstSet` | Job |
|---|---|
| `neobstset.h` | Collects the public headers of the set-point building blocks, behind build-time switches |
| `neobstset_neoparvar.xml` | Puts the processes of these blocks into the schedule |
| `neobstset_axispoints_neoparvar.xml` | Fixes the number of support points of the maps |
| A small configuration file | Marks places where a test tool can replace a value during development |

```mermaid
flowchart TB
  H["neobstset.h<br/>which blocks"] --> X["Build of the<br/>set-point blocks"]
  A["Axis-point file<br/>which map sizes"] --> X
  P["Parameter file<br/>which raster"] --> O["Generated<br/>task"]
  X --> O
  O --> V["Pressure set point"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  class H,A,P,X,V app
  class O os
```
*The package describes blocks, map sizes and raster. The algorithm in the blocks can be an own one or shared software.*

A project chooses the source of the algorithm when the software is built. So this note does not describe how the blocks
calculate. The base map, corrections and limits of part 1 are the textbook principle.

##### Building blocks

The schedule file lists the processes of the building blocks. Each block has one process for the initialization and one that runs
periodically. A set-point calculation usually needs these parts:

| Part | Job |
|---|---|
| Coordinator | Decides how the parts work together |
| Desired value calculation | Base map, corrections and limits: the set point itself |
| Functions for the air temperature | Belong to the same subject, because air mass depends on pressure *and* temperature. Cooler air needs less pressure for the same mass |

The schedule file of `NeoBstCtl` is built in the same way. The border between "set point" and "control" is a border of
folders. A block can be useful on both sides, so look into the schedule files of both packages when you search for one.

##### Map size and map value

A curve or a map has two kinds of data, and they live in different places:

- The **number of support points** of each axis is a constant for the compiler. It fixes the size of the array. These
  constants are in the axis-point file.
- The **axis values and map values** are calibration data. An engineer can change them with a calibration tool.

The axis-point file contains only the first kind. The number of points is a compromise: more points follow a
curved shape better, but they cost memory and calibration work.

##### How to change a set point

| Wish | Place | New build? |
|---|---|---|
| Another pressure at one point | Map value, calibration data | No |
| More support points | Axis-point constant | Yes |
| Another raster | Schedule in the parameter file | Yes |
| Another correction | Source of the algorithm | Yes |

#### 3. Worked Example

All values are invented. The engine is the one of [note 01](01_air_model.md) at a constant 2,000 rpm. The inner torque demand rises from 160 to 220 Nm.

**Base map at this speed**

| Demand | 160 Nm | 200 Nm | 240 Nm |
|---|---|---|---|
| Pressure (absolute) | 150 kPa | 180 kPa | 220 kPa |

1. The demand of 220 Nm lies in the middle between 200 and 240 Nm.
2. Interpolation: 180 + (220 − 200) ÷ (240 − 200) × (220 − 180) = **200 kPa**.
3. Limit: the compressor may raise the pressure to 2.4 times the ambient pressure.

| | Sea level | Mountains |
|---|---|---|
| Ambient pressure | 100 kPa | 80 kPa |
| Base value | 200 kPa | 200 kPa |
| Limit | 2.4 × 100 = 240 kPa | 2.4 × 80 = 192 kPa |
| Set point | min(200, 240) = **200 kPa** | min(200, 192) = **192 kPa** |
| Air per filling | 1.176 g | 1.129 g |

**Cross-check with λ.** Take 4 Nm per mg of fuel, so 220 Nm need 55 mg. Diesel fuel needs about 14.5 mg of air per mg.

- Sea level: 1,176 ÷ (55 × 14.5) = 1.47
- Mountains: 1,129 ÷ (55 × 14.5) = 1.42
- Without the new set point, at 150 kPa: 882 ÷ (55 × 14.5) = 1.11

The last line shows the moment after a fast pedal movement. The demand is new, but the pressure is still old. With all the
fuel at once, λ would be low and soot would form. This is one reason why the fuel must wait for the air.

#### 4. Elsewhere

| Approach | Set point | Remark |
|---|---|---|
| Pressure map, as here | Pressure over speed and demand | Easy to measure and to calibrate |
| Air mass set point | Air mass, then converted to a pressure by the model | Temperature and altitude corrections follow from physics |
| Gasoline engine | Often a little more pressure than needed, throttled away | The reserve gives a fast response but costs fuel |
| Prediction | Uses the expected demand from route or gear | Pressure can build up earlier |

AUTOSAR does not define a boost set point function. In its application interfaces, coordination of air, fuel and
ignition belongs to the general task of the engine torque management (`EXP_AIPowertrain` 5.3.2). It also separates a *slow*
from a *fast* torque request, and it says that a conventional diesel needs only the fast one (3.3). A diesel ECU can still
have a slow path of its own ([torque coordination](../../06_Engine-Coordination/README.md)). A boost set point naturally follows the
slow one.

**Related**
- [01 · Air model](01_air_model.md)
- [02 · Boost control](02_boost_control.md)
- [Engine Coordination](../../06_Engine-Coordination/README.md), the source of the demand
- [Processes and rasters](../../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
