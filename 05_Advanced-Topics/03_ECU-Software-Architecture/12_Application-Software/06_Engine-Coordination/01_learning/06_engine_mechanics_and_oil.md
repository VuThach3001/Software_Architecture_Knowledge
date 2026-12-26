---
id: ecu-asw-engine-coordination-n-06-engine-mechanics-and-oil
title: Engine mechanics and oil
kind: concept
packages: [NeoEngM, NeoOil, NeoTDev]
sources:
  spec: []
  code:
    - { package: NeoOil, path: "NeoOil" }
    - { package: NeoOil, path: "NeoOil/NeoOilP_VD/neooilp_vd.c" }
    - { package: NeoOil, path: "NeoOil/NeoOilLvl_VD/neooillvl_vd.c" }
    - { package: NeoEngM, path: "NeoEngM" }
status: reviewed
---

# Cornell Notes

## Topic: Engine mechanics and oil

### Cue Column
- Why does an engine need a controlled oil pressure and not simply the highest one?
- What do the feedforward part and the controller part each contribute?
- What is the difference between a device driver and a virtual device?
- How do `NeoOil` and `NeoEngM` share the work?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    W["Desired pressure<br/>for the<br/>operating point"] --> E["Deviation"]
    W --> F["Feedforward"]
    M["Measured<br/>pressure"] --> E
    E --> P["Controller"]
    F --> S["Sum<br/>and limits"]
    P --> S
    S --> V["Pump<br/>actuator"]
    V --> O["Engine<br/>oil circuit"]
    O --> M
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class W,E,F,M,P,S,V,O app
```
*Oil pressure control: a feedforward value does most of the work, the controller removes the rest.*

Oil lubricates the bearings, cools the pistons and moves hydraulic parts. The pressure must be high enough
for all of them. A pump that always delivers the highest pressure wastes energy, because the engine drives it.
A pump with adjustable delivery lets the software choose the pressure that the operating point needs. Fast
turning bearings need more pressure than slow ones. Hot oil is thin and leaves the bearings faster than cold oil.

The control has two parts:

- **Feedforward** (also called pre-control) predicts the actuator value from the operating point. It acts at
  once, but it does not know wear or tolerances.
- **Feedback** compares desired and measured pressure. The controller reacts to the deviation (proportional part) and
  sums it up over time (integral part).

The oil itself also changes. It ages, its level falls, and it can take up fuel. Service functions estimate this
and tell the driver when a change is due.

#### 2. In the Reference Package

Two packages share the topic. Their names suggest "mechanics" and "oil", but the border runs differently:

| Package | Contents |
|---|---|
| `NeoOil` | Device components for the oil, control of the oil pressure |
| `NeoEngM` | Functions around the mechanical parts of the engine, service functions for the oil |

So a part of the oil functions is in the "mechanics" package. Do not look there for friction or engine
speed: the drag loss is an input of the torque path (note 04) and the speed comes from `NeoEpm`.
Oil temperature is in neither package. It belongs to `NeoTDev`, together with the other temperatures.

##### Sensors: device driver and virtual device

The sensor components follow a pattern that you meet in the whole package:

- A **device driver** (suffix `_DD`) reads one real sensor and converts the electrical value.
- A **virtual device** (suffix `_VD`) gives the application one physical value, whatever the source is.

`NeoOilP_VD` and `NeoOilLvl_VD` are examples for pressure and level. A virtual device usually publishes a **signal
quality** next to its value. This label tells the reader whether the value can be trusted. The readers do not need to
know the sensor type, and not even whether a sensor exists.

##### The pressure control chain

The folders with the prefix `NeoOilPCtl_` in `NeoOil` have the job of the pressure control. In general such a chain has
five steps:

1. **Set value.** Find the pressure that the operating point needs. Change it slowly, so that the pump can follow.
2. **Deviation.** Subtract the measured pressure. A filter removes the pulsation of the pump.
3. **Feedforward.** Take the actuator value that normally gives this pressure.
4. **Controller.** Add a correction for the rest.
5. **Output.** Limit the sum to the range of the actuator. When the limit is active, the integral part must wait.
   Otherwise it grows without effect, and the pressure overshoots later (**wind-up**).

The order explains the folder structure of such a package: each step can be tested and calibrated alone. This note
explains the principle. The details of the control are left out on purpose.

##### Rhythm

How often must such a control run? Compare it with the set path of note 03. A torque must fit the next
combustion. An oil circuit is slower: the pump first has to fill the pipes, and the temperature of the oil changes
over minutes. A control should run several times faster than its plant reacts, but not more. Running faster costs
computing time and brings no better pressure.

##### Oil as a wearing part

The second oil topic is service. Oil ages with heat, with time and with the fuel and water that get into it.
There are two textbook ways to find the date of the next oil change:

| Way | Idea | Weak point |
|---|---|---|
| Fixed interval | Change the oil after a fixed distance or time | Must fit the hardest use, so most drivers change too early |
| Flexible interval | Estimate the ageing from the way the engine is used | Needs a model of the ageing |

`NeoEngM` has this job in the package. A project chooses the way and the limits.

#### 3. Worked Example

All numbers are invented. The pump actuator takes a value from 0 to 100 %. Desired pressure 3.0 bar, measured
2.6 bar. The feedforward gives 40 %. The proportional gain is 10 % per bar. The integral part has reached 2 % so
far.

| Part | Calculation | Value |
|---|---|---|
| Deviation | 3.0 − 2.6 | 0.4 bar |
| Feedforward | from the operating point | 40 % |
| Proportional | 10 × 0.4 | 4 % |
| Integral | sum so far | 2 % |
| **Actuator** | 40 + 4 + 2 | **46 %** |

Some seconds later the pressure is 3.0 bar. The deviation and the proportional part are zero. The integral part has
grown to 6 %. The actuator stays at 40 + 0 + 6 = 46 %.

The 6 % is now the error of the feedforward. The pump may be worn, or the oil may be thinner than expected. The
controller hides this error, but it has to find the 6 % again after each change of the operating point.
With a feedforward of 46 % the integral part would be zero. A good feedforward is therefore worth more than a fast controller.

#### 4. Elsewhere

Many engines have a purely mechanical pump with a relief valve. The pressure follows the speed, and the software only
reads a pressure switch for a warning. This is cheap and robust, but the pump takes more energy at
high speed.

A switchable pump with two pressure levels is between the two. It needs a decision with hysteresis and no continuous control.

**Related**
- [01 · Engine coordinator](01_engine_coordinator.md)
- [04 · Torque model](04_torque_model.md)
- [IO hardware abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
