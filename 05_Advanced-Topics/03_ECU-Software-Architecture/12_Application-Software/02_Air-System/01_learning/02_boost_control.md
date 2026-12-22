---
id: ecu-asw-air-system-n-02-boost-control
title: Boost control
kind: concept
packages: [NeoBstCtl, NeoDELib]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.3, 6.3.3" }
  code:
    - { package: NeoBstCtl, path: "NeoBstCtl/__NeoBstCtl/neobstctl.h" }
    - { package: NeoBstCtl, path: "NeoBstCtl/__NeoBstCtl/neobstctl_neoparvar.xml" }
    - { package: NeoBstCtl, path: "NeoBstCtl/NeoBstCtl_IfAdpr/neobstctl_ifadpr.c" }
    - { package: NeoBstCtl, path: "NeoBstCtl/NeoTCPrt_ChrgNoiDet/neotcprt_chrgnoidet.c" }
    - { package: NeoBstCtl, path: "NeoBstCtl/NeoTCPrt_ChrgNoiCtl/neotcprt_chrgnoictl.c" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ElecActrCoorr" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ElecActrVdPosnGovrLib" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ElecActrSpArbn" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ActrPwrStgDrvr" }
status: draft
---

# Cornell Notes

## Topic: Boost control

### Cue Column
- What does the pre-control do that the governor cannot?
- Why are there two loops, one inside the other?
- What is compressor surge?
- Which loop belongs to `NeoBstCtl`, and which to `NeoDELib`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  W["Pressure<br/>set point"] --> E(("−"))
  E -->|error| G["Governor<br/>(PI)"]
  W --> F["Pre-control"]
  F --> A(("+"))
  G --> A
  A --> L["Limits"]
  L --> T["Turbocharger<br/>and pipes"]
  T --> Y["Boost<br/>pressure"]
  Y -->|sensor| E
  classDef app fill:#cfe8ff,color:#152f43
  classDef phy fill:#e0e0e0,color:#222222
  class W,E,F,G,A,L app
  class T,Y phy
```
*The pre-control gives the expected position at once. The governor corrects what is left.*

A **turbocharger** uses the energy of the exhaust gas. A **turbine** in the exhaust drives a **compressor** in the
intake. More exhaust energy means more speed and more pressure. An actuator controls how much energy
the turbine takes. Common types are movable vanes in front of the turbine and a **wastegate**, a valve that
leads exhaust past the turbine.

**Closed loop with pre-control** means that two parts add up:

| | Pre-control | Governor |
|---|---|---|
| Input | Set point, engine speed, load | Set point minus measured pressure |
| Reacts | At once | Only after an error exists |
| Knows | The normal engine, from a map or a model | The real engine, with ageing and altitude |
| Weakness | Has no feedback | Can overshoot when it must do all the work |

A **PI governor** has a proportional part, which reacts to the present error, and an integral part, which removes the
remaining error over time. When the output reaches its limit, the integral part must stop growing. Otherwise the
pressure overshoots later. This protection is called **anti-windup**.

The compressor has a limit of its own. If the flow drops suddenly while the pressure is still high, air pushes back
through the wheel. This is **compressor surge**. It makes noise and can damage the turbocharger.

#### 2. In the Reference Package

##### Building blocks

`NeoBstCtl` defines the interfaces and the frame of the boost control, like the air model package
([note 01](01_air_model.md)). Its header `neobstctl.h` names the building blocks:

| Building block | Textbook role in the loop |
|---|---|
| Desired value calculation | Set point, see [note 03](03_boost_setpoint.md) |
| Control value calculation | Pre-control |
| Governor | Closed loop |
| Coordinator | Decides how the parts work together |
| Compressor and turbine model | Physical values for pre-control and limits |
| Monitoring | Diagnosis of the loop |
| Charge air cooling | Temperature of the compressed air |

The algorithm can be an own one or shared software. A project chooses when the software is built. This note does not
describe the control law of a product. The loop of part 1 is the textbook principle.

##### Protection against surge and noise

Two components of the package show a useful split:

1. **`NeoTCPrt_ChrgNoiDet`** detects driving situations in which surge or noise can occur. Its result is a set of
   status bits.
2. **`NeoTCPrt_ChrgNoiCtl`** reads this status and turns it into requested positions for actuators of the air path.

The detector knows *when* something happens, and the handler knows *what to do*. Each part can be tested and
calibrated alone. A third component, `NeoBstCtl_IfAdpr`, is an interface adapter. It reports a status of the boost
control as a signal quality.

##### Two loops, one inside the other

With an electric actuator, the boost loop does not drive the motor directly. Its output is a **position**. A second loop moves the
actuator to this position. Two loops of this kind are called a **cascade**.

```mermaid
flowchart LR
  B["Boost loop"] -->|position| C["Actuator<br/>coordinator"]
  C --> A["Set-point<br/>arbitration"]
  A --> P["Position<br/>governor"]
  P -->|"duty cycle"| S["Power stage"]
  S --> M["Actuator motor"]
  M -->|"measured position"| P
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef phy fill:#e0e0e0,color:#222222
  class B app
  class C,A,P,S ecu
  class M phy
```
*The outer loop is slower and belongs to the air system. The inner loop is faster and belongs to the actuator library.*

The inner part comes from `NeoDELib`, the device library. It contains a template for each stage:

| Stage | Job |
|---|---|
| Coordinator | Turns the request into a position set point. A diagnostic tester can also ask for a position. |
| Set-point arbitration | Prepares the set point for the governor, for example with a filter |
| Position governor | Compares set point and measured position, calculates a duty cycle |
| Power stage driver | Passes the duty cycle to the output |

The configuration names an actuator and lists its features. The build generates one set of components per actuator.
All of them call common library functions.

Different speeds of the two loops fit the physics. The pressure changes in tenths of a second. A small motor moves in
milliseconds. So the outer loop can run in a slower raster than the inner one.

**To change something**, first ask which loop is wrong. If the position follows its set point but the pressure does not,
look at the boost loop. If the position itself lags behind, look at the inner loop.

#### 3. Worked Example

All values are invented. The example of [note 01](01_air_model.md) continues. The set point jumps from 150 to 200 kPa.
100 % vane position means "vanes closed, most boost".

- Pre-control for the new demand: 60 %. The old position was 40 %.
- Governor: 0.4 % per kPa, and 0.8 % per kPa and second. One step is 25 ms.
- Simple plant at the new demand: the steady pressure is 100 kPa + 1.5 kPa per %. The time constant is 0.5 s. Before the jump
  there was less exhaust energy, and 40 % gave only 150 kPa.

First step: the error is 200 − 150 = 50 kPa.

- Proportional part: 0.4 × 50 = 20 %
- Integral part: 0.8 × 50 × 0.025 = 1.0 %
- Output: 60 + 20 + 1.0 = **81.0 %**

| Time | Pressure | Proportional | Integral | Output |
|---|---|---|---|---|
| 0 s | 150.0 kPa | 20.0 % | 1.0 % | 81.0 % |
| 0.1 s | 163.0 kPa | 14.8 % | 4.3 % | 79.1 % |
| 0.5 s | 191.6 kPa | 3.4 % | 10.5 % | 73.9 % |
| 1.0 s | 201.9 kPa | −0.8 % | 11.2 % | 70.4 % |
| 5.0 s | 200.1 kPa | 0.0 % | 6.7 % | 66.7 % |

Read the last line. With 60 % the plant would reach only 190 kPa. The integral part has learned the missing
6.7 %. The proportional part is almost zero, because hardly any error is left. The pressure overshoots by about 3 kPa,
because the integral part grew while the pressure was still rising.

At the start the pressure rises by (221.5 − 150) ÷ 0.5 = 143 kPa per second. This fits the 145 kPa per second of the pipe
equation in note 01.

#### 4. Elsewhere

| Alternative | Idea | Compared with pre-control plus PI |
|---|---|---|
| Governor only | No map of expected positions | Less calibration, but slower or with more overshoot |
| Model-based control | An inverse turbocharger model gives the position | Fewer maps, more knowledge of the parts needed |
| Model predictive control | Calculates the best future positions in each step | Handles several actuators and limits together, needs more computing time |
| Electric compressor | A motor builds up the pressure | Does not wait for exhaust energy, needs electric power |

**Overboost** is a related term. AUTOSAR describes it as a state in which the engine can deliver a higher maximum
torque for a limited time, for example with more boost pressure (`EXP_AIPowertrain` 6.3.3). For the boost loop it is only a
different set point.

**Related**
- [03 · Boost setpoint](03_boost_setpoint.md)
- [04 · Air sensors](04_air_sensors.md)
- [PID controller](../../../../../02_Software/14_Control-Theory/01_PID-Controller/README.md)
- [Actuators](../../../../../02_Software/12_Sensors-and-Actuators/02_Actuators/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
