---
id: ecu-asw-air-system-n-04-air-sensors
title: Air sensors
kind: concept
packages: [NeoAirSnsr, NeoDELib, NeoTDev, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.3" }
  code:
    - { package: NeoAirSnsr, path: "NeoAirSnsr" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoAFS_SnsrIf/neoafs_snsrif.c" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoAFS_DD/neoafs_dd.c" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoCACDsP_DD/neocacdsp_dd.c" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr/NeoCACDsP_VD/neocacdsp_vd.c" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensDd" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensVdLib/neodelib_stdsensvdlib.c" }
    - { package: NeoConf, path: "NeoConf/NeoDELib/NeoDELib_StdSens" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: draft
---

# Cornell Notes

## Topic: Air sensors

### Cue Column
- Which steps lie between a raw count and a pressure in kPa?
- What is the job of DD, and what is the job of VD?
- What does a signal quality tell the reader of a value?
- When is a sensor component written by hand, and when is it generated?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  H["Sensor and<br/>driver"] -->|raw| D["DD<br/>raw to physical"]
  D -->|"kPa, °C, kg/h"| V["VD<br/>check, substitute,<br/>filter"]
  V -->|"value + quality"| A["Application"]
  M["Model or<br/>default value"] --> V
  classDef mcal fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef app fill:#cfe8ff,color:#152f43
  class H mcal
  class D,V ecu
  class A,M app
```
*Each step removes one kind of dependency: first the electrical one, then the faults and the noise.*

An application function wants to know "the charge air pressure in kPa". It does not want to know the sensor
type, the pin or the plug condition. Two layers hide this:

| Layer | Name | Job |
|---|---|---|
| **DD** | Device driver | Knows the device. Converts the raw value to a physical value. |
| **VD** | Virtual device | Knows the signal. Checks it, replaces it when it is bad, filters it and reports the quality. |

##### Typical sensors of the air path

| Sensor | Principle | Used for |
|---|---|---|
| Air mass flow | Hot film: flowing air cools a heated surface | Air mass, correction of the model |
| Charge air pressure | Membrane that bends | Boost control, air model |
| Ambient pressure | Same, often on the circuit board of the ECU | Altitude correction |
| Temperature | Resistor that changes with temperature | Air density |
| Humidity | Capacitance | Water content of the air |

A raw value can arrive as a voltage at an **ADC** (analog-to-digital converter), as a pulse pattern, or as a digital
message. **SENT** is a common one-way digital protocol for sensors. It sends numbers in groups of four bits over
one wire.

##### Three words

- **PT1 filter**: a first-order low-pass filter. It smooths noise and adds a delay.
- **Substitute value**: the value that is used in place of a bad one. It can be the last good value, a model
  value or a fixed default.
- **Signal quality**: a small status beside the value, for example "measured", "model" or "invalid". A
  function can then decide how far it trusts the value.

#### 2. In the Reference Package

`NeoAirSnsr` holds the sensor components of the air path. The folder names show groups:

| Group | Content |
|---|---|
| Air mass flow | Hardware interface, DD, VD and helpers |
| Charge air pressure, ambient pressure, humidity | A DD and a VD folder each |
| Cross checks | Components that compare pressure values with each other |
| Helper libraries | Common functions, for example filter and gradient |

A folder shows what the software supports. A project chooses which sensors it uses.

Air **temperatures** are not in this package. Their components are in `NeoTDev`, the package for temperature
devices. So the folder structure follows two ideas: the place in the engine and the kind of device.

##### Two ways to build a sensor component

**Way 1: written for one sensor.** The air mass sensor has its own components:

1. `NeoAFS_SnsrIf` is the hardware interface. For a digital sensor, a callback takes each new message, writes
   value, status and time stamp into a ring buffer and starts the fast part of the DD.
2. `NeoAFS_DD` converts the raw value to a mass flow with a characteristic curve. Then it filters and averages.
3. `NeoAFS_VD` selects the measured or a substitute value. It also calculates the air mass per cylinder.

This sensor is special, because the flow pulses with the engine. So part of its evaluation is engine-synchronous.

**Way 2: generated from a template.** Many sensors differ only in details. `NeoDELib` holds templates of a *standard
sensor*, with placeholders in place of the sensor name:

```mermaid
flowchart LR
  C["Configuration<br/>sensor name and<br/>feature list"] --> G["Generator"]
  T["Templates<br/>DD and VD"] --> G
  G --> I["Components of<br/>this sensor"]
  I -->|call| L["Common library<br/>in NeoDELib"]
  classDef cfg fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  class C,T,G cfg
  class I,L ecu
```
*A new standard sensor is a new entry in the configuration. Nobody writes a new driver.*

The feature list says for example: ADC or SENT input, pressure or temperature, with or without gradient. The
common library contains one algorithm for all these sensors.

##### Follow the charge air pressure

Here both ways meet:

| Step | Component | Action |
|---|---|---|
| 1 | Generated standard sensor, DD | Takes the raw value and applies the curve. The result is a floating-point pressure. |
| 2 | Generated standard sensor, VD | Calculates the pressure gradient, beside its own filtered value |
| 3 | `NeoCACDsP_DD` | Converts the pressure of step 1 and the gradient of step 2 to fixed-point numbers. It does **not** read hardware. |
| 4 | `NeoCACDsP_VD` | Limits steps, substitutes, filters, reports the quality |
| 5 | Functions of the air system and others | Read the final value |

So a component with "DD" in its name can be an adapter between a new and an older interface. Older functions still
find their variable, although the raw value is now handled by the generated component. One generated task calls
steps 1 to 4 in this order, so a new value passes all four steps in one cycle.

`NeoCACDsP_VD` provides more than one version of the result: filtered, unfiltered and with high resolution. A
governor may prefer a quick value, and a display a calm one.

#### 3. Worked Example

All values are invented. The sensor sends a 12-bit number N by SENT. The curve is a straight line:
p = 30 kPa + 0.1 kPa × N.

| Situation | N | Pressure |
|---|---|---|
| Before the demand | 1200 | 150 kPa |
| After the build-up | 1700 | 200 kPa |

**One step during the rise.** The step is 5 ms and the filter time constant is 20 ms. The simple form of the filter
is: new = old + (5 ÷ 20) × (input − old).

1. The sensor sends N = 1370.
2. DD: 30 + 0.1 × 1370 = **167 kPa**.
3. VD, gradient: the value before was 166.5 kPa. A change of 0.5 kPa in 5 ms is 100 kPa per second. This fits the rise in
   [note 02](02_boost_control.md).
4. VD, filter: the old output is 165 kPa. New output = 165 + 0.25 × (167 − 165) = **165.5 kPa**, quality "measured".
5. The air model takes 165.5 kPa: 0.9 × 165.5 × 0.6 ÷ (0.287 × 320) = **0.973 g** per filling.

The filter output is 1.5 kPa behind the input. This is the price of a calm signal.

**The plug falls off** after the build-up, at 200 kPa. The messages stop. A virtual device can react like this:

1. DD reports that no valid raw value exists.
2. VD holds the last good value of 200 kPa for a moment, because short gaps can happen.
3. The gap stays. VD moves in small steps to a substitute value, here a model value of 196 kPa, and sets the quality to "model".
4. The application still reads the same variable. It sees the changed quality and can act more carefully.

#### 4. Elsewhere

| Approach | Difference |
|---|---|
| AUTOSAR ECU abstraction and sensor component | The same idea with standard ports. The RTE carries the value. See [sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md). |
| Smart sensor on a bus | The sensor converts and checks by itself. The ECU receives a physical value with a status. |
| Small microcontroller project | One function reads the ADC and scales it. This is quick, but every user must handle faults. |

AUTOSAR lists ambient air pressure among the common engine data of its application interfaces. It leaves open how these
interfaces are used (`EXP_AIPowertrain` 5.3.3).

**Related**
- [01 · Air model](01_air_model.md)
- [02 · Boost control](02_boost_control.md)
- [Application Architecture](../../01_Application-Architecture/README.md), for the device encapsulation layer
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md), for the signal quality functions

### Summary Section
<!-- Written by me, from memory, after practising. -->
