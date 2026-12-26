---
id: ecu-asw-exhaust-aftertreatment-n-03-exhaust-devices
title: Exhaust devices
kind: concept
packages: [NeoExhDvP, NeoExhDvT, NeoSCRDev]
sources:
  code:
    - { package: NeoExhDvP, path: "NeoExhDvP" }
    - { package: NeoExhDvT, path: "NeoExhDvT" }
    - { package: NeoSCRDev, path: "NeoSCRDev" }
status: reviewed
---

# Cornell Notes

## Topic: Exhaust devices

### Cue Column
- What is a device in the software?
- How does a temperature become a number in the ECU?
- Why does a differential pressure sensor need an offset correction?
- Which package wraps which group of devices?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Hot gas"] --> S["Sensor<br/>resistance"]
  S --> C["Input circuit<br/>voltage"]
  C --> A["ADC<br/>raw counts"]
  A --> D["Driver part<br/>physical value"]
  D --> V["Value part<br/>checked value"]
  V --> F["Functions"]
  classDef phy fill:#e0e0e0,color:#222222
  classDef hw fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef app fill:#cfe8ff,color:#152f43
  class P,S phy
  class C,A hw
  class D,V ecu
  class F app
```
*From the hot gas to a value that a function can trust. An actuator uses the same chain in the other direction.*

A **device** is a sensor or an actuator together with the software that hides its details. A function wants "the temperature
before the filter in °C". It should not know the type of the sensor, the pin or the voltage. This is called **device encapsulation**. If
the hardware changes, only the device component changes.

##### Temperature sensors

| Type | Principle | Remarks |
|---|---|---|
| Platinum resistor | The resistance rises with the temperature, nearly in a straight line | Accurate, needs a pull-up resistor in the ECU |
| Thermocouple | Two different metals give a small voltage | Very wide range, needs an amplifier and the temperature of the cold end |

The sensor tip has mass. So the signal follows the gas like the brick in [note 01](01_exhaust_model.md), only faster. A
model can correct this delay.

##### Differential pressure sensors
Two thin hoses lead to the points before and behind a filter. A membrane bends with the difference. The circuit gives a voltage in proportion to the
pressure, often from 0.5 V to 4.5 V. The free ranges below and above show a broken wire or a short circuit.

The measured pressures are small. A small **offset** is therefore a large relative error. The offset is easy to find in principle: without gas
flow the true difference is zero, so any reading is the offset.

##### Devices of a urea system
A dosing system can add sensors for the tank and the pressure, heaters, a pump and a valve.
The solution consists of 32.5 % urea and water, and it freezes at about −11 °C. This is the physical reason for
the heaters.

> [!NOTE]
> A concentration sensor can measure the speed of sound. This speed depends on the concentration *and* on the temperature.
> So one signal is useless without the other.

#### 2. In the Reference Package

| Package | Subject |
|---|---|
| `NeoExhDvP` | Devices for exhaust pressure |
| `NeoExhDvT` | Devices for exhaust temperature |
| `NeoSCRDev` | Devices of the SCR system |
| `NeoDosCpt` | Complex driver of the dosing system |
| `NeoHEGN` | NOx sensors, see [note 09](09_exhaust_gas_sensors.md) |

Names of device components often end with **DD** or **VD**. The device driver (DD) knows the hardware. The virtual device (VD) knows the
signal and offers the checked value to the functions. Diagnosis of the devices belongs to the packages.

A project chooses its sensors and actuators. The layers of the dosing driver are part of the topic
[Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md), and the general idea of the device layer belongs to
[Application architecture](../../01_Application-Architecture/README.md).

#### 3. Worked Example

All values are invented.

**Temperature.** The resistance is R = 200 Ω × (1 + 0.0038 × T), with T in °C. A pull-up resistor of 1000 Ω leads to 5 V. The ADC has 12 bits
and uses the same 5 V as its reference.

1. The gas has 300 °C: R = 200 × 2.14 = 428 Ω.
2. Voltage: 5 × 428 ÷ (1000 + 428) = 1.50 V.
3. ADC: 4095 × 428 ÷ 1428 = 1227 counts.

The software goes back:

1. R = 1000 × 1227 ÷ (4095 − 1227) = 427.8 Ω.
2. T = (427.8 ÷ 200 − 1) ÷ 0.0038 = 299.8 °C.

The supply voltage does not appear in the result, because sensor and ADC share it. Such a measurement is called **ratiometric**.
One degree changes the result by about 1.5 counts, so the ADC is just fine enough. An extra 10 Ω in a bad plug would add
10 ÷ 0.76 = 13 °C.

**Pressure.** A sensor gives 0.5 V at 0 kPa and 4.5 V at 100 kPa, so 25 kPa per volt.

| Situation | Voltage | Reading |
|---|---|---|
| No gas flow | 0.54 V | 1.0 kPa, this is the offset |
| Gas flow | 0.77 V | 6.75 kPa |
| Corrected | | 6.75 − 1.0 = **5.75 kPa** |

Without the correction the reading would be 17 % too high.

#### 4. Elsewhere

| World | Name of the same idea |
|---|---|
| AUTOSAR | *Sensor-actuator software component* above the I/O hardware abstraction |
| Linux | Device driver with a common interface, for example `hwmon` for temperatures |
| Smart sensors | The first part of the chain moves into the sensor, which sends a finished value over SENT or CAN |

**Related**
- [IO hardware abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md)
- [08 · Dosing control](08_dosing_control.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
