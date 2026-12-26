---
id: ecu-mechanisms-in-practice-n-08-actuator-with-position-control
title: An actuator with position control
kind: concept
packages: [NeoDELib, NeoIoSrv, NeoIoExtDev, NeoDEDia, NeoDSMApl, NeoConf]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.8.1, 3.8.2, 3.8.4.1" }
    - { release: R19-11, document: SWS_PWMDriver, section: "7.7" }
  code:
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ElecActrCoorr" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ElecActrSpArbn" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ElecActrVdPosnGovrLib" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ActrPwrStgDrvr" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigHlfBr" }
    - { package: NeoConf, path: "NeoConf/NeoDELib/NeoDELib_ElecActr" }
status: reviewed
---

# Cornell Notes

## Topic: An actuator with position control

### Cue Column
- Which steps lie between the wanted position and the motor current?
- Why does the software learn the end stops of each flap?
- What do pre-control, P part and I part each do?
- Why does the monitoring compare with an expected position and not with the set point?
- In which order do I search when the flap does not move?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  R["Request"] --> S["Set point<br/>limits, speed limit"]
  S --> G["Governor<br/>pre-control + P + I"]
  G --> O["Output<br/>duty and direction"]
  O --> M["Motor and flap"]
  M --> V["Sensor voltage"]
  V --> P["Position<br/>learned end stops"]
  P --> G
  S --> D["Deviation<br/>monitoring"]
  P --> D
  D -.->|"fault: reaction"| G
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef hw fill:#e0e0e0,color:#222222
  class R,S,G,P,D app
  class O,V ecu
  class M hw
```
*The inner loop runs all the time. The monitoring watches it from outside.*

An application says which position it wants. It does not say how strongly the motor must push, because friction, springs and air forces change.
So the software closes a loop: it measures the position, compares it with the **set point** and corrects the motor.

The **governor** (position controller) adds three values:

- **Pre-control**: the duty that the flap probably needs at this set point. It comes from a curve and does not wait for an error.
- **P part**: proportional to the deviation. It reacts at once and is zero when the deviation is zero.
- **I part**: the sum of all past deviations. It grows until the remaining deviation is gone.

A positive result pushes in one direction, a negative result in the other. The amount is the **duty**: the part of
the PWM period in which the motor gets voltage.

The general theory is in [Control Theory](../../../../02_Software/14_Control-Theory/README.md).

#### 2. In the Reference Package

##### Who takes part

| Package | Part |
|---|---|
| `NeoDELib` | Coordination, set point, governor, conversion of the position, monitoring, power-stage driver |
| `NeoIoSrv` | Services for the analog signal and for the half bridges |
| `NeoIoExtDev` | Driver of the bridge chip |
| `NeoDEDia` | Electrical diagnosis of the output |
| `NeoDSMApl` | Rules: which fault takes which permission away |
| `NeoConf` | The device list, the IO signals, the schedule |

A project adds the device with its features to a list in `NeoConf`. A generator then writes one C file per stage to `_neoout`.
These files connect the names of the device with fixed library code. So all positioned actuators share the same method and differ in features and calibration.

##### The mechanism, step by step

1. **Coordinate.** Several functions may want the actuator, for example a tester. One stage chooses the request.
2. **Limit.** The set point must stay inside the usable range. It also gets a **speed limit**, so that the flap does not hit an end stop hard.
3. **Measure.** The IO service delivers a voltage. A range check decides whether it can be true.
4. **Convert.** A line through two points turns voltage into position. The points are the two **end stops**.
5. **Govern.** Deviation = set point − position. Pre-control, P and I are added and limited.
6. **Drive.** The sign selects the direction, the amount becomes the duty. A pair of half bridges needs both.
7. **Monitor.** A slower process asks whether the flap follows.

##### Why end stops are learned

Every flap and every sensor is a little different. The data sheet gives nominal voltages only.
So the software presses the flap gently against a stop, waits until the voltage is constant and stores an average.
It accepts the new value only inside a window. Without a window, a flap that is blocked half-way would teach the software a wrong stop,
and then **every** position would be wrong.

##### Why the I part needs a limit

If the flap is blocked, the deviation stays and the I part grows in each step. After the release it would push much too long. Therefore the
I part must stop when the output is at its limit. This is called **anti-windup**.

##### Deviation monitoring

A healthy flap is always a little behind its set point. A direct comparison would report each fast movement.
The monitoring therefore compares the position with an **expected position**: the set point, delayed like a healthy flap. A deviation counts only if it is
larger than a limit **and** lasts longer than a time.

The reaction is a design decision. Typical choices are: report a fault, stop driving, or continue with a reduced function.
If the *sensor* is the problem, the position is replaced by a fixed value, the last valid value or a model value, and the signal quality says so
([note 03](03_signal_quality_and_substitute_values.md)). A loop must not treat a replacement value like a measured one: the deviation would not
belong to the real flap.

##### Several enable levels

An actuator can move something, so a good design switches it on at several levels. All must say yes:

| Level | Question | Where to look |
|---|---|---|
| Build | Is the function in the program? | Feature list, link map |
| Schedule | Does its process run? | Generated task |
| Calibration | Is it switched on? | Switch word of the device |
| Permission | Does a fault block it? | Function identifier ([note 05](05_find_what_blocks_a_function.md)) |
| Condition | Is the supply good, is the start-up finished? | Status word |
| Output | Is the power stage requested and healthy? | [Note 09](09_power_stage_faults_and_test_pulses.md), [note 10](10_smart_chip_registers_and_start_up.md) |

##### Find the cause

Measure the chain in one recording: request, set point, position, governor output, duty. The first value that is wrong shows the stage.

| Symptom | First look | Reason |
|---|---|---|
| Request changes, set point does not | Coordination, limits | Another source won, or the value is cut |
| Set point is good, duty is 0 | Enable levels, from top to bottom | One level says no |
| Duty is good, no current | Power stage and wires | Stage not released, or open load |
| Current flows, position is constant | Flap by hand, then sensor voltage | Blocked flap or dead sensor |
| Position moves away from the set point | Direction | Motor wires or sign swapped |
| Constant error against a gauge | Learned end stops | Wrong stop learned |
| Flap swings around the set point | P and I part | Gain too high |
| New gain has no effect | [Note 01](01_why_a_change_has_no_effect.md) | Another table or data set is used |

#### 3. Worked Example

All names and numbers are invented. `FanDemo_Flap` has a sensor with 0.5 V closed and 4.5 V open (nominal).
The learned stops of this flap are 0.70 V and 4.50 V. The governor runs in `NeoTask_Demo_10ms`, the monitoring in `NeoTask_Demo_100ms`.

**Voltage to position.** The sensor gives 1.65 V.

- Nominal line: (1.65 − 0.5) / (4.5 − 0.5) = 28.75 %
- Learned line: (1.65 − 0.70) / (4.50 − 0.70) = **25 %**

Without learning the error is 3.75 percentage points here.

**One governor step.** The set point is 40 %. The sensor gives 2.03 V, so the position is (2.03 − 0.70) / 3.80 = 35 %. The deviation is +5 %.
The gains are Kp = 2 (duty % per position %) and Ki = 4 per second. The I part was 6.0 %.

| Part | Calculation | Duty |
|---|---|---|
| Pre-control | curve: 6 + 0.15 × 40 | 12.0 % |
| P | 2 × 5 | 10.0 % |
| I | 6.0 + 4 × 5 × 0.01 s | 6.2 % |
| Sum | inside the limits of ±80 % | **+28.2 %** |

Plus means "open". The AUTOSAR PWM scale uses 0x8000 = 32768 for 100 %, so 28.2 % is 9240 (0x2418).

A little later the flap has overshot and stands at 52 %. The I part is again 6.0 %. Now the deviation is −12 %: P = −24, I = 6.0 − 0.48 = 5.52,
pre-control = 12. The sum is **−6.48 %**: direction "close", duty 6.48 %.

**A blocked flap.** The flap is stuck at 12 %. At 0 ms the request jumps from 12 % to 40 %. The speed limit is 2 % per 10 ms, so the set point needs
28 / 2 = 14 steps, 140 ms. The expected position is the set point 100 ms ago. The deviation in this table is expected minus measured position. The limit is 8 %, the time is 400 ms.

| Time | Set point | Expected | Position | Deviation | Timer |
|---|---|---|---|---|---|
| 0 ms | 12 % | 12 % | 12 % | 0 % | – |
| 100 ms | 32 % | 12 % | 12 % | 0 % | – |
| 200 ms | 40 % | 32 % | 12 % | 20 % | starts |
| 300 ms | 40 % | 40 % | 12 % | 28 % | 100 ms |
| 600 ms | 40 % | 40 % | 12 % | 28 % | 400 ms: **fault** |

Look at 100 ms. A direct comparison would already show 32 − 12 = 20 %, also for a healthy flap that is 100 ms behind.

#### 4. Elsewhere

The AUTOSAR catalogue of application design patterns names the same building blocks. It puts a request from a tester and the switching on and off into a virtual device coordinator, and
pre-control, closed loop, limits and deviation monitoring into the actuator device driver (sections 3.8.1 and 3.8.2). It also describes special movements such as
cleaning. Its section 3.8.4.1 describes the change between a measured and a replacement value.

A common alternative is a **smart actuator**: motor, sensor and governor sit in one housing. The ECU sends only the set point over a bus and receives position and status.
The ECU software becomes smaller, but it must then watch the bus message instead of the sensor voltage.

A **stepper motor** can work without a sensor. The software counts steps and needs a reference run, because lost steps are not visible.

**Related**
- [06 · An analog sensor, step by step](06_analog_sensor_step_by_step.md)
- [12 · Actuator tests and end-of-line tests](12_actuator_and_end_of_line_tests.md)
- [IO services](../../11_Basic-Software/11_IO-Services/README.md) · [Integration recipes](../../15_Integration-Recipes/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
