---
id: ecu-mechanisms-in-practice-n-06-analog-sensor-step-by-step
title: An analog sensor, step by step
kind: concept
packages: [NeoIoSrv, NeoDELib, NeoDEDia, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_ADCDriver, section: "1, 10.2.5" }
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.2.2, 7.3.2" }
  code:
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigAdc" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensDdRead" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensDd" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensVdLib" }
    - { package: NeoDEDia, path: "NeoDEDia/NeoDevLib_TransStage" }
    - { package: NeoConf, path: "NeoConf/NeoIoSrv/neo_IoSigAdc" }
    - { package: NeoConf, path: "NeoConf/NeoDELib/NeoDELib_StdSens" }
status: reviewed
---

# Cornell Notes

## Topic: An analog sensor, step by step

### Cue Column
- How does a resistance become a number, and the number a temperature?
- Which voltage do you measure when the line is open?
- Why is a value inside the electrical range not always right?
- What does the application get while a fault is being confirmed?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Pin<br/>1.875 V"] --> A["ADC<br/>1536 counts"]
  A --> U["Voltage<br/>1875 mV"]
  U --> E{"Electrical<br/>range?"}
  U --> C["Curve<br/>61.8 °C"]
  C --> R{"Plausible<br/>range?"}
  C --> F["Filter"]
  F --> D["Choose<br/>the output"]
  E -.->|"bad"| D
  R -.->|"bad"| D
  D --> V["Value and<br/>quality"]
  classDef hw fill:#ffd6d6,color:#512321
  classDef dev fill:#d9f2d9,color:#193c2c
  classDef app fill:#cfe8ff,color:#152f43
  class P,A hw
  class U,E,C,R,F,D dev
  class V app
```
*Two jobs run side by side: calculate the value, and decide whether you may trust it.*

All names and numbers of FanDemo are invented.

A temperature sensor of the type NTC is a resistor that gets **smaller** when it gets warmer. The ECU puts a fixed
resistor, the **pull-up**, between 5 V and the pin. The sensor sits between the pin and ground. Both form a voltage divider:

$$U = 5\,\text{V} \cdot \frac{R}{R + R_\text{pull-up}}$$

A warm sensor therefore gives a low voltage, and a cold one a high voltage.

The ADC (analog-to-digital converter) compares this voltage with its reference voltage and returns a number, the **counts**. The software turns the counts back into a
voltage. A **characteristic** (a curve with a few points) then gives the temperature. Between two points the software
interpolates on a straight line.

A broken wire also gives a voltage, and the curve turns every voltage into some temperature. So two checks are needed:

- The **electrical range check** looks at the voltage. Can a healthy sensor produce it at all?
- The **plausible range check** looks at the temperature. Can the oil have this temperature now?

If a check fails, the application gets a **substitute value** and a quality that says so.

#### 2. In the Reference Package

##### Where each step is configured

| Step | What you set | Where |
|---|---|---|
| Pin and channel | ADC channel, trigger, resolution | Signal container in `NeoConf/NeoIoSrv/neo_IoSigAdc` |
| Counts to voltage | Reference voltage of the signal | Same place |
| Device | Name, kind of sensor, wanted features | Device list in `NeoConf/NeoDELib/NeoDELib_StdSens` |
| Curve, limits, filter time, substitute value | Numbers of this sensor | Calibration data |
| Fault checks and their effect | Debounce, links to reactions | Fault configuration, notes [04](04_from_bad_signal_to_stored_fault.md) and [05](05_find_what_blocks_a_function.md) |
| Run order | Task and position in the task | Schedule configuration |

From the signal container the build generates the tables of the signal service, the ADC driver and the port driver. From the
device list, templates in `NeoDELib` become one set of C files per sensor. Do not edit the generated files.

##### What happens at run time

1. **Convert.** A trigger starts a group of ADC channels. The results go to a RAM buffer and wait there.
2. **Read.** The read stage of the device asks the signal service `neo_IoSigAdc` by signal name. It gets a voltage and does not
   know the channel.
3. **Check and convert.** The driver stage compares the voltage with the electrical limits and uses the curve.
4. **Provide.** The evaluation stage forms the value for the application. `NeoDevLib_TransStage` in `NeoDEDia` controls the change
   between measured and substitute value.
5. **Monitor.** One more stage asks whether the measured temperature is plausible. The order in the task decides whether its answer acts
   in the same run or in the next one.

The application reads only the result of the evaluation stage: a value and its quality
([note 03](03_signal_quality_and_substitute_values.md)).

##### What each fault does to the voltage

This table is valid for the circuit above: pull-up in the ECU, sensor to ground.

| State of the line | Voltage at the pin | The curve alone would say |
|---|---|---|
| Healthy | Between the limits | The right temperature |
| Short circuit to ground | 0 V | Very hot |
| Open line | 5 V, because no current flows through the pull-up | Very cold |
| Short circuit to the 5 V supply | 5 V | Very cold |
| Bad contact (extra resistance) | Too high, but often inside the limits | Too cold |

Open line and short circuit to 5 V look the same here. One voltage cannot separate them. With a pull-**down** resistor the open line
would give 0 V instead. So look at the circuit before you name a fault.

##### Find the cause

Go from the pin to the application and stop at the first wrong value.

| Symptom | First look | Reason |
|---|---|---|
| Counts do not follow the voltage at the pin | Channel, pin and trigger in the generated ADC report | Another pin is converted, or none |
| Counts at the maximum | Plug and wire | Open line or short circuit to supply |
| Counts at 0 | Voltage at the pin with a meter | 0 V: short circuit to ground. Otherwise: wrong channel or no conversion |
| Voltage right, temperature constant at an end point | Unit and range of the curve axis | mV and V are mixed up, so each input is outside the curve |
| Temperature too low, no fault | Resistance of plug and wire | Extra resistance looks like a cold sensor |
| Temperature right, but late | Filter time | A long filter hides noise and also real changes |
| Curve output moves, final value does not | Quality of the value | The output is held or replaced |

#### 3. Worked Example

The oil temperature `FanDemo_tOil` uses a pull-up of 1 kΩ to 5.0 V and a 12-bit ADC with 5.0 V reference. The sensor runs
in `NeoTask_Demo_20ms`, so every 20 ms.

| Curve point | 1 | 2 | 3 | 4 | 5 |
|---|---:|---:|---:|---:|---:|
| Voltage in mV | 500 | 1200 | 2500 | 3500 | 4500 |
| Temperature in °C | 120 | 80 | 45 | 20 | −10 |

**A healthy sensor with 600 Ω**

1. Voltage: 5.0 × 600 ÷ (600 + 1000) = **1.875 V**.
2. Counts: 12 bits have 4096 steps, from 0 to 4095. 1.875 ÷ 5.0 × 4096 = **1536**.
3. Back to voltage: 1536 × 5000 ÷ 4096 = **1875 mV**.
4. Electrical check: the limits are 200 mV and 4800 mV. The value is good.
5. Curve, between points 2 and 3: 80 + (1875 − 1200) × (45 − 80) ÷ (2500 − 1200) = 80 − 18.2 = **61.8 °C**, stored as
   618 with 0.1 °C per bit.

One count is 1.22 mV. In this part of the curve that is 0.03 °C.

**The filter.** A first-order filter adds a part of the difference in each step: new = old + (input − old) × 20 ms ÷ 100 ms.
A single wrong sample that is 3 °C too high moves the output by only 0.6 °C. After a real change of 10 °C
the output has moved by 2.0, 3.6 and 4.9 °C after one, two and three runs, and by 6.7 °C after five.

**The wire breaks.** The fault check `FanDemo_TOilHi` runs every 20 ms and needs 100 ms to confirm.

| Time | Voltage | Output | Quality |
|---|---|---|---|
| 0 ms | 1875 mV | 61.8 °C | OK |
| 20 ms | 4095 counts = 4999 mV, first bad sample | 61.8 °C, last good value | Frozen |
| 120 ms | Fault confirmed | Ramp to 100 °C starts, 20 °C per second | Replacement |
| 2.03 s | Still bad | 100 °C: (100 − 61.8) ÷ 20 = 1.91 s after the start | Replacement |

Why 100 °C? Without the check, the curve would hold its end point: −10 °C. The fan would stop although the oil may be hot. A substitute
value should lead to the harmless side, and for a fan this is "hot". The way back needs 200 ms of good samples
and then uses the ramp too.

**A filter in front of the check.** Now assume that the same 100 ms filter smooths the voltage before the electrical check. The filtered voltage passes 4800 mV
only with the 13th bad sample. So the debounce starts 240 ms after the first bad sample, not at once. If you filter the voltage before the check, the filter time must
be short compared with the debounce time.

**A fault that the electrical check cannot see.** A corroded plug adds 2 kΩ. The voltage is 5.0 × 2600 ÷ 3600 = 3.611 V, well
inside the limits. The curve gives 16.7 °C instead of 61.8 °C. Only knowledge about the system helps. Example rule: "after ten minutes of fan operation the oil
is above 30 °C". 16.7 °C breaks this rule.

#### 4. Elsewhere

In AUTOSAR, the ADC driver converts **channel groups** (SWS ADCDriver 1). The I/O hardware abstraction offers the input as an ECU
signal and gives each signal a filter attribute and a maximum age (SWS IOHardwareAbstraction 7.3.2). A sensor component above the RTE contains the curve.

If the sensor supply and the ADC reference come from the same source, a small error of the 5 V cancels out. The ADC measures a ratio. This is called a **ratiometric** measurement.

A digital sensor does the conversion itself. Then a checksum replaces the electrical range check: see
[note 07](07_sent_sensor_from_the_data_sheet.md).

**Related**
- [02 · From raw value to physical value](02_raw_value_to_physical_value.md)
- [I/O services](../../11_Basic-Software/11_IO-Services/README.md) and [application architecture](../../12_Application-Software/01_Application-Architecture/README.md) in the package
- General: [ADC and DAC](../../../../02_Software/03_Microcontrollers/02_ADC-DAC/README.md) · [Sensors](../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
