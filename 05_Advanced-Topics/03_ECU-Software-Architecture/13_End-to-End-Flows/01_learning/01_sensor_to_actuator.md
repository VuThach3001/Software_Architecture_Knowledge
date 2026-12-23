---
id: ecu-end-to-end-flows-n-01-sensor-to-actuator
title: Sensor to actuator
kind: flow
packages: [Mcal, NeoIoSrv, NeoTDev, NeoInjSet, NeoInjSys, NeoInjHyd, NeoInjVlv, NeoEpm, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.2.1" }
  code:
    - { package: Mcal, path: "Mcal/neo_IoMcuAdc" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigIfAdapt" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigAdc" }
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_DD" }
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_VD" }
    - { package: NeoTDev, path: "NeoTDev/NeoEngDa_TEng" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjSys_Co" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjSys_CorLib" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_ProgInj" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoInjVlv_ProgmEner" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoInjVlv_Sched" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_100ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data/neomsgcp/neomsgcp_adaptrefs.txt" }
status: draft
---

# Cornell Notes

## Topic: Sensor to actuator

### Cue Column
- How often does the coolant temperature change the core before the injection uses it?
- Which step of the chain runs by time, and which by crank angle?
- Why is an old temperature harmless, but an old crank position not?
- The pulse is too short. Which four values do you read, and in which order?

### Notes Section

#### 1. Essence

![Four stages from the sensor voltage to the injector pulse: 1.22 volts, 80 degrees Celsius, 4 milligrams and 6 degrees, 0.8 milliseconds](assets/01_sensor_to_actuator-voltage-to-pulse.svg)
*One value on its way. The first two stages run by time, the last two by crank angle.*

Inside an engine controller one quantity changes its form many times:
voltage, number, temperature, correction, angle, time. This note follows the **coolant temperature** until it changes an
injection pulse.

The I/O hardware abstraction hides the pin from the application (SWS IOHardwareAbstraction 7.2.1). The parts are
explained in
[MCAL](../../11_Basic-Software/10_MCAL/README.md), [I/O services](../../11_Basic-Software/11_IO-Services/README.md),
[fuel and injection](../../12_Application-Software/03_Fuel-and-Injection/README.md) and
[complex drivers](../../11_Basic-Software/12_Complex-Drivers/README.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant A as ADC and its interrupt
  participant S as Core 0, 100 ms and 20 ms
  participant V as Core 2, 10 ms
  participant Y as Core 0, sync tasks
  participant D as Injector driver
  A->>A: copy results to the RAM buffer
  S->>A: device component reads the voltage
  S->>V: sensor temperature
  V->>S: valid coolant temperature
  S->>S: engine temperature, then injection inputs
  S->>Y: selected engine temperature
  Y->>Y: correct, limit, plan the pulses
  Y->>D: desired start angle of each pulse
  D->>D: angle to time, set the timer
```
*The temperature goes from core 0 to core 2 and back before the injection uses it.*

##### The step table

| # | Package and component | Task, core | The value here | What starts the next step |
|---|---|---|---|---|
| 1 | `Mcal`: an ADC unit | Hardware, started by a timer | Counts | End of the conversions |
| 2 | `Mcal/neo_IoMcuAdc` | ADC interrupt, on the core that the project chooses | Counts in a RAM buffer | Nothing. The value waits |
| 3 | `NeoIoSrv/neo_IoSigAdc` | Called by step 4 | Voltage | Return of the call |
| 4 | `NeoTDev/NeoCEngDsT_DD` | 100 ms, core 0 | Filtered voltage, then the temperature from the curve | Message send at the task end |
| 5 | `NeoTDev/NeoCEngDsT_VD` | 10 ms, core 2 | Value for all functions, or a replacement | Message send |
| 6 | `NeoTDev/NeoEngDa_TEng` | 100 ms, core 0 | One engine temperature and a field of temperatures | Message send |
| 7 | `NeoInjSet/NeoInjSys_Co` | 20 ms, core 0 | The field entry that a parameter selects | Message send |
| 8 | `NeoInjSet`, correction components with `NeoInjSys_CorLib` | SyncS1 and SyncS0, core 0 | Factor, corrected quantity and angle | Order in the task |
| 9 | `NeoInjSys` | Same tasks | Final quantity of each pulse | Order in the task |
| 10 | `NeoInjHyd/NeoInjVlv_ProgInj` | Same tasks | Desired start angle | Call into the driver |
| 11 | `NeoInjVlv` | Interrupts | Start and end as absolute times | Compare match in the timer |

##### Hand-over 1: from counts to volts

Steps 2 and 3 are joined by a **pull**. The interrupt stores its result and tells nobody. When the 100 ms task
comes, `NeoCEngDsT_DD` calls the read function of the older signal interface (`neo_IoSigIfAdapt`). This one calls
`neo_IoSigAdc`. The device table of the service leads to `neo_IoMcuAdc`, which reads the RAM buffer. So the
value is at most about one scan period old, plus the short time of the copy. The period is a choice of the project. The
ADC note of the general topic [MCAL](../../../../02_Software/19_AUTOSAR/11_MCAL/README.md) calculates an example.

##### Hand-over 2: from core to core

Steps 4 to 7 exchange **messages**. A task takes a private copy of its inputs at the start and publishes its
results at the end. The generated file `neomsgcp_adaptrefs.txt` shows the copies. The suffix names the priority and
the core of the task: `NeoCEngDsT_VD` writes the coolant temperature to the copy `__C8_2`, and `NeoEngDa_TEng` reads the
copy `__C3_0`.

[Note 02](02_can_signal_bus_to_application.md) and the note on
[message-based data exchange](../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md) show the
mechanism.

##### Hand-over 3: from time to angle

The first seven steps run by the clock. From step 8 on, the crank signal starts the chain, once per combustion:
`NeoEpm` handles the crank interrupt on core 4, and a software interrupt on core 0 starts the chain of
[engine-synchronous tasks](../../09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md). The
injection takes the last temperature and does not wait for a new one.

##### Hand-over 4: from function to driver

`NeoInjVlv_ProgInj` belongs to the application package `NeoInjHyd`. It calls the driver with cylinder, pulse and
start angle. Later there is a call in the other direction: if the plan has not set a duration yet, the scheduling part
of the driver asks `NeoInjHyd/NeoInjVlv_CalcET` for it, with the newest fuel pressure. So the start and the duration
are normally fixed at different moments.

##### Where would I look?

| Symptom | First place |
|---|---|
| Voltage wrong | RAM buffer of `neo_IoMcuAdc`, then the pin with a meter |
| Voltage right, sensor temperature wrong | Filter and curve in `NeoCEngDsT_DD` |
| Sensor temperature right, coolant temperature differs | `NeoCEngDsT_VD`: it may use a replacement |
| Coolant right, injection uses another number | Selection parameter of `NeoInjSys_Co`. A few functions of `NeoInjSet` read the coolant message directly |
| Set point right, pulse length wrong | Pressure and learned factor in `NeoInjHyd` |
| Length right, moment wrong | Crank position in `NeoEpm`, plan in `NeoInjVlv` |

#### 3. Worked Example

All numbers are **invented**. They are the numbers of the topics linked above. The engine has three cylinders and turns with
2,000 rpm, so it moves 12° per ms. TDC is at 360°. The note on temperature devices uses 1.25 V and 79 °C. That is another
point of the same invented curve.

**The value on its way**

| Step | Calculation | Result |
|---|---|---|
| Counts | 1.22 V ÷ 5 V × 4,096 | 999 |
| Curve | Point at 1.22 V | 80 °C |
| Factor | (100 − 80) ÷ (100 − 20) | 0.25 |
| Pilot quantity | 3 mg + 0.25 × 4 mg | 4 mg |
| Main start | 5° + 0.25 × 4° | 6° before TDC = 354° |
| Main quantity | 160 Nm ÷ 4 Nm/mg = 40 mg, minus the pilot | 36 mg |
| Balancing for this cylinder | 40 + 2 = 42 mg in the same ratio: 4.2 and 37.8 | 37.8 mg |
| Volume | 37.8 mg ÷ 0.8 mg/mm³ | 47.25 mm³ |
| Duration | 47.25 ÷ 62.5 mm³/ms, then ÷ 0.945 (learned) | **0.800 ms** |

**How old is the temperature?** We add the longest wait before each step, without the filter and the run times.

| Wait for | Longest time |
|---|---|
| Next ADC scan | 2 ms |
| 100 ms task, step 4 | 100 ms |
| 100 ms task again, step 6 | 100 ms |
| 20 ms task, step 7 | 20 ms |
| Next combustion, 240° | 20 ms |
| **Sum** | **242 ms** |

Step 5 adds nothing. The 10 ms task runs several times between two runs of the 100 ms task.

Coolant changes by perhaps 0.5 °C per second, so by 0.12 °C in 242 ms. The crank angle changes by 2,904° in the same time.
This is why the slow path may use tasks, but the last step needs a timer.

**The end of the chain.** The plan at 288° stores the angle 354°. With a lead time of 1.5 ms the driver wakes up at
354° − 18° = 336°. It then fixes the start 1.5 ms later and the end 0.8 ms after the start. The pulse ends at 354° + 9.6° = 363.6°.

#### 4. Elsewhere

A small controller can do all this in one loop. Every value is then of the same age, and there is no copy between cores.
It works as long as the slowest calculation fits between two combustions.
In a pure AUTOSAR design, steps 4 to 9 would be software components with ports, and the RTE would make the copies.

**Related**
- [02 · CAN signal bus to application](02_can_signal_bus_to_application.md)
- [05 · NV data write to flash](05_nv_data_write_to_flash.md): where the learned factor 0.945 is stored
- [06 · Process from schedule to task](06_process_from_schedule_to_task.md): how step 5 got into its task
- [Temperature devices, in Vehicle and Powertrain](../../12_Application-Software/07_Vehicle-and-Powertrain/README.md)
- [Cross-core communication](../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
