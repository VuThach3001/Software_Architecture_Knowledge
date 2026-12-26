---
id: ecu-asw-exhaust-aftertreatment-n-02-exhaust-temperature-management
title: Exhaust temperature management
kind: concept
packages: [NeoExhMgT, NeoExhMod]
sources:
  code:
    - { package: NeoExhMgT, path: "NeoExhMgT" }
    - { package: NeoExhMod, path: "NeoExhMod" }
status: reviewed
---

# Cornell Notes

## Topic: Exhaust temperature management

### Cue Column
- Which physical ways lead to a hotter exhaust?
- Why does less gas become hotter with the same heat?
- Why does one coordinator stand between many wishes and few actuators?
- What does the inner loop of a cascade do better than the outer loop?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  W["Wishes of the<br/>devices"] --> C["Coordinator<br/>one target"]
  C --> O["Outer loop<br/>slow: brick temperature"]
  O --> I["Inner loop<br/>fast: gas temperature"]
  I --> H["Heat source"]
  H --> P["Gas, then brick"]
  P -->|"gas temperature"| I
  P -->|"brick temperature"| O
  classDef app fill:#cfe8ff,color:#152f43
  classDef phy fill:#e0e0e0,color:#222222
  class W,C,O,I app
  class H,P phy
```
*A textbook cascade: the slow outer loop gives the fast inner loop its target.*

A catalyst works well only in a range of temperatures. If it is too cold, the reactions are too slow. If it is too hot, the
material ages, and some catalysts lose what they have stored. **Exhaust temperature management** brings the devices into their
range with as little extra fuel as possible.

##### Three physical ways

| Way | Examples | Price |
|---|---|---|
| More heat per second | Later main combustion, extra fuel after it, fuel that burns on the oxidation catalyst, electric heater | Fuel or electric energy |
| The same heat in less gas | Less air, for example with a throttle valve | Less oxygen, more work for the gas exchange |
| Keep the heat | Insulated pipes, devices close to the engine | Space, cost |

The second way looks strange at first. The formula explains it: $\Delta T = \dot Q / (\dot m\,c_p)$. Half the mass
flow gives double the temperature rise.

The place matters too. A late combustion heats everything behind the cylinder. Fuel that burns on the oxidation catalyst heats
only the parts from there on.

##### Why a coordinator
Each device has its own ideal temperature. A filter, a storage catalyst and an SCR catalyst can ask for different values at the
same time. The engine has only one exhaust stream. So one function has to collect the wishes, choose one target
and share the work between the heat sources. This is the same pattern as in the torque path, where many requests lead
to one torque ([Engine Coordination](../../06_Engine-Coordination/README.md)).

##### Why a cascade
The brick reacts slowly, with a time constant of many seconds ([note 01](01_exhaust_model.md)). A single controller that only sees the brick
would notice a disturbance much too late. In a **cascade** two controllers work together:

- The **inner loop** controls the gas temperature in front of the brick. It is fast and removes disturbances, for example
  from a changing engine load.
- The **outer loop** compares the slow brick temperature with its target. It corrects the target of the inner loop.

A good **feedforward** helps both. It calculates the heat from the balance in part 3, and the controllers only
remove the rest of the error. The target and the outputs also need limits, because fuel costs
money and hot parts age.

#### 2. In the Reference Package

The package is `NeoExhMgT`. Its subject is the temperature of the exhaust. It consists mainly of control components, and
diagnosis belongs to the package. The model of the exhaust temperatures is in `NeoExhMod`
([note 01](01_exhaust_model.md)).

The cascade of part 1 is textbook knowledge. This note does not describe the control of the package.
Scheduling, calibration and fault management work as in [note 01](01_exhaust_model.md).

#### 3. Worked Example

All values are invented. The exhaust of [note 01](01_exhaust_model.md) has 50 g/s and 250 °C. The outside air has 20 °C, and
fuel has 42 kJ/g. The gas should reach 330 °C.

**Way 1: only more heat**

1. Missing: 80 K × 55 W/K = 4.4 kW.
2. Fuel: 4.4 ÷ 42 = 0.105 g/s. The engine burns 2 g/s, so this is 5.2 % more.

**Way 2: first less gas, then heat**

1. The gas carries 230 K × 55 W/K = 12.65 kW more than outside air.
2. With less air the flow is 40 g/s. We assume that the heat stays the same. The flow now carries 40 × 1.1 = 44 W/K.
3. New temperature: 20 + 12 650 ÷ 44 = 307.5 °C, without extra fuel.
4. Missing: 22.5 K × 44 W/K = 0.99 kW, or 0.024 g/s of fuel.

| | Flow | Extra fuel |
|---|---|---|
| Way 1 | 50 g/s | 0.105 g/s |
| Way 2 | 40 g/s | 0.024 g/s |

Way 2 needs less than a quarter of the extra fuel. The real difference is smaller, because the engine works harder to breathe. Less gas also
brings less heat into the brick, so τ of [note 01](01_exhaust_model.md) rises from 40 s to 50 s.

**One step of the cascade.** The brick should have 330 °C and has 322 °C. The outer loop has an invented gain of 0.5. It raises the
target of the inner loop by 8 × 0.5 = 4 K, to 334 °C.

#### 4. Elsewhere

| Alternative | Idea |
|---|---|
| One controller with a model of the delay (*Smith predictor*) | Predicts the slow answer instead of measuring a fast one |
| Model predictive control | Calculates the cheapest mix of heat sources for the next minutes, but needs much computing time |
| Electrically heated catalyst | Heat without a change of the combustion, if enough electric power is available |

**Related**
- [01 · Exhaust model](01_exhaust_model.md)
- [05 · Particulate filter](05_particulate_filter.md)
- [PID controller](../../../../../02_Software/14_Control-Theory/01_PID-Controller/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
