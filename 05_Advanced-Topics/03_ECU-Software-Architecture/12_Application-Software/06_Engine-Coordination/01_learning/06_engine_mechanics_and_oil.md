---
id: ecu-asw-engine-coordination-n-06-engine-mechanics-and-oil
title: Engine mechanics and oil
kind: concept
packages: [NeoEngM, NeoOil, NeoTDev, NeoCoEng]
sources:
  spec: []
  code:
    - { package: NeoOil, path: "NeoOil/NeoOilPCtl_DesOilP/neooilpctl_desoilp.c" }
    - { package: NeoOil, path: "NeoOil/NeoOilPCtl_PreCtrl/neooilpctl_prectrl.c" }
    - { package: NeoOil, path: "NeoOil/NeoOilPCtl_PidCtrl/neooilpctl_pidctrl.c" }
    - { package: NeoOil, path: "NeoOil/NeoOilPCtl_CoorrPrioEnerVal/neooilpctl_coorrprioenerval.c" }
    - { package: NeoOil, path: "NeoOil/NeoOilP_VD/neooilp_vd.c" }
    - { package: NeoOil, path: "NeoOil/NeoOilLvl_VD/neooillvl_vd.c" }
    - { package: NeoEngM, path: "NeoEngM/NeoLub_PtnClg/neolub_ptnclg.c" }
    - { package: NeoEngM, path: "NeoEngM/NeoOilLfT_Cal/neooillft_cal.c" }
    - { package: NeoEngM, path: "NeoEngM/NeoOilQl_ParSet/neooilql_parset.c" }
status: draft
---

# Cornell Notes

## Topic: Engine mechanics and oil

### Cue Column
- Why does an engine need a controlled oil pressure and not simply the highest one?
- What do the feedforward part and the controller part each contribute?
- What is the difference between a device driver and a virtual device?
- Which functions of `NeoEngM` are really about oil?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    W["Desired pressure<br/>speed, load,<br/>temperature"] --> E["Deviation"]
    W --> F["Feedforward"]
    M["Measured<br/>pressure"] --> E
    E --> P["PID controller"]
    F --> S["Sum, selection<br/>and limits"]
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
A pump with adjustable delivery lets the software choose the pressure that the operating point needs.

The control has two parts:

- **Feedforward** (also called pre-control) predicts the actuator value from the operating point. It acts at
  once, but it does not know wear or tolerances.
- **Feedback** compares desired and measured pressure. A PID controller reacts to the deviation, sums it
  up over time and watches its change.

The oil itself also changes. It ages, its level falls, and it can take up fuel. Service functions estimate this
and tell the driver when a change is due.

#### 2. In the Reference Package

Two packages share the topic. Their names suggest "mechanics" and "oil", but the border runs differently:

| Package | Contents |
|---|---|
| `NeoOil` | Sensors for pressure and level, control of the oil pressure |
| `NeoEngM` | Piston cooling, engine mounts, crankcase heater, oil ageing and service interval |

`NeoEngM` has 15 component folders. Six of them are about oil: piston cooling, overfill detection, oil life
time, oil quality and two for the service display. A search in the folder shows no component for
friction or engine speed. The drag torque is an input of the torque path (note 04) and the speed comes from `NeoEpm`.
Oil temperature is in neither package. It is measured and modelled in `NeoTDev`, together with the other temperatures.

##### Sensors: device driver and virtual device

The sensor components follow a pattern that you meet in the whole package:

- A **device driver** (suffix `_DD`) reads one real sensor and converts the electrical value.
- A **virtual device** (suffix `_VD`) gives the application one physical value, whatever the source is.

`NeoOilLvl_VD` shows the benefit. It publishes the oil level together with a **signal quality**. If the
sensor gives no valid value, the component can hold the last level or use a substitute. The label tells
the reader whether the value is measured, frozen or replaced. The readers do not need to know the sensor type.

##### The pressure control chain

Twelve folders in `NeoOil` belong to the pressure control. The main chain is:

1. `NeoOilPCtl_DesOilP` finds the desired pressure from engine speed, oil temperature and load. It smooths
   changes with a ramp.
2. `NeoOilPCtl_DeChk` calculates the deviation from the measured pressure and filters it.
3. `NeoOilPCtl_PreCtrl` provides the feedforward value.
4. `NeoOilPCtl_PidCtrl` adds the controller parts to it.
5. `NeoOilPCtl_CoorrPrioEnerVal` selects the final value, corrects it for the battery voltage and limits it.

Step 5 is a selection because other sources can replace the controller, for example a value for the
time in special situations. The other folders prepare inputs, handle diagnosis and provide
these alternative values.

##### Rhythm

Most oil functions run in the 100 ms task. Oil is slow compared with combustion. Some parts are faster: the pressure
sensor components run in the 1 ms task, the engine mounts in the 10 ms task, and one process of the feedforward in an
engine-synchronous task. Compare this with the set path of note 03: the physics decides the rhythm.

##### Other functions in NeoEngM

- **Piston cooling** (`NeoLub_PtnClg`) switches oil jets that cool the pistons from below. It uses engine state, load,
  speed and temperatures. The pressure control reads the result, because open jets need more oil.
- **Engine mounts** (`NeoEMCtl_ValCalc`, `NeoEMDmp_DD`) can be switched between soft and stiff, so that idle
  vibrations do not reach the body.
- **Crankcase heater** (`NeoCrCsHtCtl_Co`) keeps the crankcase ventilation free in the cold.
- **Oil ageing** (`NeoOilQl_ParSet`, `NeoOilLfT_Cal`, `NeoSLmpCtl_SrvIntrvExtn`): one component keeps a balance of the
  fuel that enters and leaves the oil. The others use distance, days and load-based ageing indices to calculate the remaining
  distance and time until service. After an oil change the sums start again.

Not every project uses all of them. The software supports them, and the configuration decides.

#### 3. Worked Example

All numbers are invented. The pump actuator takes a value from 0 to 100 %. Desired pressure 3.0 bar, measured
2.6 bar. The feedforward gives 40 %. The proportional gain is 10 % per bar. The integral part has reached 2 % so
far. The differential part is zero.

| Part | Calculation | Value |
|---|---|---|
| Deviation | 3.0 − 2.6 | 0.4 bar |
| Feedforward | from the operating point | 40 % |
| Proportional | 10 × 0.4 | 4 % |
| Integral | sum so far | 2 % |
| **Actuator** | 40 + 4 + 2 | **46 %** |

Some seconds later the pressure is 3.0 bar. The deviation and the proportional part are zero. The integral part has
grown to 6 %. The actuator stays at 40 + 0 + 6 = 46 %.

The 6 % is now the error of the feedforward. The package can learn such a lasting correction in a map over speed and
temperature and add it to the feedforward. The integral part then starts closer to zero in the same operating point.

#### 4. Elsewhere

Many engines have a purely mechanical pump with a relief valve. The pressure follows the speed, and the software only
reads a pressure switch for a warning. This is cheap and robust, but the pump takes more energy at
high speed.

A switchable pump with two pressure levels is between the two. It needs a decision with hysteresis and no PID controller.

**Related**
- [01 · Engine coordinator](01_engine_coordinator.md)
- [04 · Torque model](04_torque_model.md)
- [IO hardware abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
