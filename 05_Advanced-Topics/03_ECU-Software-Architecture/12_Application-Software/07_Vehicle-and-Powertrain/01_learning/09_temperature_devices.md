---
id: ecu-asw-vehicle-and-powertrain-n-09-temperature-devices
title: Temperature devices
kind: concept
packages: [NeoTDev]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.3" }
    - { release: R19-11, document: EXP_AIChassis, section: "2.5.4" }
  code:
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_DD/neocengdst_dd.c" }
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_VD/neocengdst_vd.c" }
    - { package: NeoTDev, path: "NeoTDev/NeoEngDa_TEng/neoengda_teng.c" }
status: reviewed
---

# Cornell Notes

## Topic: Temperature devices

### Cue Column
- How does a resistance become a temperature?
- Why does the software use a curve and not the formula?
- What does a virtual temperature device add to the driver?
- Why is there one "engine temperature" next to all the measured ones?

### Notes Section

#### 1. Essence

![Four steps from the resistance of a thermistor to one temperature for many functions](assets/09_temperature_devices-from-resistance-to-value.svg)
*An invented thermistor at about 79 °C: the resistance becomes a voltage, the voltage a temperature, and the temperature one value for all readers.*

Most temperature sensors in an engine are **thermistors** of the type NTC (negative temperature coefficient).
Their resistance falls when they get warm. An ECU cannot measure a resistance directly. It connects the sensor
in series with a known resistor and measures the **voltage** between them. The way back has three steps:

1. An analogue-to-digital converter turns the voltage into a number.
2. A **curve** turns this number into degrees.
3. A **virtual device** decides which value the functions get.

```mermaid
flowchart LR
    U["Voltage"] --> D["Device driver<br/>curve and filter"]
    D --> V["Virtual device<br/>choose a value"]
    M["Model value"] --> V
    V --> E["One temperature<br/>for all readers"]
    classDef eab fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class U,D eab
    class V,M,E app
```
*The driver knows the sensor. The virtual device knows what the functions need.*

AUTOSAR lists the engine temperature among the common data of the engine (`EXP_AIPowertrain` 5.3.3). The steps
from raw to fused signal are described for the chassis domain (`EXP_AIChassis` 2.5.4), and they fit here as
well.

#### 2. In the Reference Package

##### Many folders, few patterns

`NeoTDev` has many component folders. It looks confusing until you read the names. The first part of the name says
**where** the temperature is, the second part says **what** the component does.

| First part | Place |
|---|---|
| `NeoCEngDsT` | Coolant after the engine |
| `NeoOilSwmpT` | Engine oil in the sump |
| `NeoEnvT` | Air around the vehicle |

| Second part | Job |
|---|---|
| `_DD` | Device driver: raw value to degrees |
| `_VD` | Virtual device: one value for all functions |
| `_VDMdl`, `_VDReplMdl` | Model that calculates a temperature |

With these two tables you can read most of the names. A folder shows what the software can support. A project
chooses which sensors it uses.

##### The coolant temperature as a pattern

The coolant after the engine shows the levels:

- `NeoCEngDsT_DD` is the device driver. It makes degrees out of the voltage.
- `NeoCEngDsT_VD` is the virtual device. It provides the value for the functions.
- A folder with `Mdl` in its name holds a model.

A virtual device usually also publishes the **quality** of its value: is it a measurement or a replacement? A reader can use
this information. Most readers only take the temperature.

##### What a temperature model does

A model calculates a temperature without a sensor. The textbook form is a **heat balance**:

`change of temperature = (heat in − heat out) × time step / heat capacity`

The software adds this change to the last value in each step. The start value is the difficult part: after a short stop the
engine is still warm, after a long one it is as cold as the air. [Note 08](08_thermal_system.md) calculates such a balance.

A model has three uses. It replaces a sensor that is not there, it replaces a sensor that is broken, and it tells whether
a measured value is plausible. Heat is slow, so a slow task is enough for it.

##### One engine temperature

`NeoEngDa_TEng` goes one step further. It offers one **engine temperature**. Functions that only want to know
"how warm is the engine?" do not have to decide between coolant, oil and metal.

This is more than comfort. In a cold start the coolant can be warm while the oil is still cold. If each function took
another temperature, one would treat the engine as warm and another one as cold. How the common value is built is a
choice of the project.

##### The same outside for each sensor type

Not each temperature comes from a thermistor. Some sensors contain electronics and send a number. In both cases
the virtual device offers the same thing: one temperature in degrees and its quality. The topic
[Air System](../../02_Air-System/README.md) explains device driver and virtual device in more detail and shows how
standard sensors are generated.

#### 3. Worked Example

An invented sensor has 2,000 Ω at 25 °C and a Beta value of 3,500 K. It is connected to ground, with a
resistor of 1,000 Ω to 5 V. The ECU measures **1.25 V**.

**Step 1: resistance.** The voltage divider gives

`R = 1,000 × 1.25 / (5 − 1.25) = 333 Ω`

**Step 2: temperature with the Beta formula** (temperatures in kelvin):

`1/T = 1/298.15 + ln(333.3 / 2,000) / 3,500 = 0.0033540 − 0.0005119 = 0.0028421`

`T = 351.9 K = 78.7 °C`

**Step 3: the same with a curve.** A logarithm in each call costs time. The ECU stores some points and
interpolates between them:

| Voltage | Temperature |
|---|---|
| 1.84 V | 60 °C |
| 1.22 V | 80 °C |
| 0.79 V | 100 °C |

1.25 V lies between the first two points: 80 − 20 × (1.25 − 1.22) / (1.84 − 1.22) = 80 − 0.97 = **79.0 °C**.

The error of the curve is 0.3 K. More points make it smaller. A few points are enough where the curve is almost
straight. More are needed where it bends.

**Step 4: resolution.** A 12-bit converter has 4,096 steps over 5 V, so one step is 1.2 mV. Between 60 °C and
80 °C the voltage falls by about 31 mV per kelvin. One step is then 0.04 K. That is much better than the
accuracy of the sensor itself.

#### 4. Elsewhere

Very hot places need other sensors. A **thermocouple** delivers a small voltage by itself, and a platinum
resistor (**PTC** behaviour) rises almost linearly. Both need another curve, but the pattern of driver and
virtual device stays.

Some sensors contain their own converter and send a digital value. The curve then sits in the sensor. The ECU
software loses the first two steps and keeps the virtual device.

**Related**
- [03 · Vehicle devices](03_vehicle_devices.md)
- [08 · Thermal system](08_thermal_system.md)
- [Sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
