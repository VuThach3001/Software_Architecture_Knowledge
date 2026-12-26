---
id: ecu-asw-exhaust-aftertreatment-n-09-exhaust-gas-sensors
title: Exhaust gas sensors
kind: concept
packages: [NeoHEGN, NeoEGSPrepn, NeoEGSDia, NeoEGSPM]
sources:
  code:
    - { package: NeoHEGN, path: "NeoHEGN" }
    - { package: NeoEGSPrepn, path: "NeoEGSPrepn" }
    - { package: NeoEGSDia, path: "NeoEGSDia" }
    - { package: NeoEGSPM, path: "NeoEGSPM" }
status: reviewed
---

# Cornell Notes

## Topic: Exhaust gas sensors

### Cue Column
- What does hot zirconium dioxide do with oxygen?
- How does one sensor measure oxygen and NOx?
- Why is a NOx value behind an SCR catalyst hard to interpret?
- How does a soot sensor turn particles into a current?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  G["Exhaust gas"] --> C1["Chamber 1<br/>pump oxygen out"]
  C1 --> C2["Chamber 2<br/>split NO into<br/>N₂ and O₂"]
  C1 --> I1["Pump current 1<br/>= oxygen"]
  C2 --> I2["Pump current 2<br/>= NOx"]
  classDef phy fill:#e0e0e0,color:#222222
  classDef dev fill:#d9f2d9,color:#193c2c
  classDef val fill:#cfe8ff,color:#152f43
  class G phy
  class C1,C2 dev
  class I1,I2 val
```
*A NOx sensor is two oxygen pumps in a row. The first removes the oxygen of the gas, the second measures the oxygen that was part of the NOx.*

##### The common material
Zirconium dioxide is a ceramic. When it is hot, oxygen ions can move through it. This gives two effects:

- **Cell:** different oxygen pressures on the two sides produce a voltage.
- **Pump:** a current from outside moves oxygen through the ceramic. The current is proportional to the amount of oxygen.

Because of this, these sensors have a **heater**, and the ceramic must keep a constant temperature.

##### Three kinds of sensors

| Sensor | Principle | Output |
|---|---|---|
| Lambda, switching type | Cell | Voltage with a steep step at λ = 1 |
| Lambda, wide-band | Cell and pump | Current, nearly linear over a wide range |
| NOx | Two chambers, see the diagram | Two currents: oxygen and NOx |

The second current of a NOx sensor is tiny, a few microamperes or less. So the electronics usually sit close to the sensor and
send the finished value as a message, for example over CAN.

##### Cross-sensitivity
The second chamber cannot see the difference between NOx and ammonia. Hot ammonia reacts with oxygen inside the sensor and forms NO. So a NOx sensor behind an
SCR catalyst shows roughly **NOx plus ammonia**. A function that reads this value needs a model to interpret it.

##### Soot sensor
Two electrodes lie on a ceramic like two combs. They do not touch. Soot settles between them and forms bridges that conduct current. At first
nothing happens, and then the current rises. The **time until the current rises** tells how much soot is in the gas. Then a heater burns the
soot away, and the next measurement starts. Such a sensor gives one result per cycle and not a continuous value.

##### From the raw signal to a good value
Sensors age. The textbook model has two errors: an **offset** (a wrong value at zero) and a **gain** error (a wrong slope). The offset can be
found when the true value is known. For oxygen, fresh air is such a point, because dry air always contains 20.9 % oxygen.

#### 2. In the Reference Package

| Package | Subject | Kind of building blocks |
|---|---|---|
| `NeoHEGN` | Heated NOx sensor | Device |
| `NeoEGSPrepn` | Preparation of the signals of exhaust gas sensors | Signal processing |
| `NeoEGSDia` | Diagnosis of exhaust gas sensors | Monitor |
| `NeoEGSPM` | Soot sensor (PM: *particulate matter*) | Model and control |

The division follows a general pattern: **device → preparation → use**. Diagnosis is a part of its own or belongs to the
package of the sensor. With this pattern a new sensor type changes mainly the first step.

A project chooses its sensors. Scheduling, calibration and fault management work as in [note 01](01_exhaust_model.md).

#### 3. Worked Example

All values are invented. The exhaust of [note 01](01_exhaust_model.md) has 50 g/s. With 28.9 g/mol this is 1.73 mol/s. Before the catalyst there is 1.0 mmol/s of NOx,
so 1.0 ÷ 1730 = 578 ppm.

**From current to concentration**

1. The sensor behind the catalyst delivers 0.24 µA.
2. Its offset is known: 0.04 µA. Corrected: 0.20 µA.
3. The slope is 0.004 µA per ppm. So the value is 0.20 ÷ 0.004 = **50 ppm**.
4. Without the correction it would be 60 ppm.

**From concentration to mass flow**

1. 50 ppm × 1.73 mol/s = 0.0865 mmol/s.
2. Counted as NO₂: 0.0865 × 46 = **4.0 mg/s**.

**What does the value mean?** Assume that ammonia counts fully, and that 20 ppm of ammonia slip are in the gas.

| | Sensor taken literally | Real |
|---|---|---|
| NOx | 50 ppm | 30 ppm |
| Conversion | 1 − 50 ÷ 578 = 91.3 % | 1 − 30 ÷ 578 = 94.8 % |
| Wrong conclusion | "Dose more ammonia" | There is already too much |

More ammonia would raise the slip and the sensor value. A simple controller would then run in the wrong direction.

#### 4. Elsewhere

| Alternative | Remark |
|---|---|
| Laboratory analyser (chemiluminescence for NOx) | Very accurate, needs calibration gas, is as large as a cupboard |
| Portable system for tests on the road (PEMS) | A small laboratory in the boot |
| Electrochemical ammonia sensor | Reacts mainly to ammonia, so it can separate the two gases |
| Virtual sensor | A model of the raw emissions, without any part in the exhaust |

**Related**
- [03 · Exhaust devices](03_exhaust_devices.md)
- [07 · SCR catalyst and control](07_scr_catalyst_and_control.md)
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
