---
id: ecu-asw-exhaust-aftertreatment-n-04-oxidation-catalyst
title: Oxidation catalyst
kind: concept
packages: [NeoOxiCat]
sources:
  code:
    - { package: NeoOxiCat, path: "NeoOxiCat" }
status: reviewed
---

# Cornell Notes

## Topic: Oxidation catalyst

### Cue Column
- Which three reactions run on an oxidation catalyst?
- What does light-off mean?
- Why does the amount of NOx not change here?
- How much heat do normal CO and HC give, compared with extra fuel?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph IN["In"]
    direction TB
    A["CO"]
    B["HC"]
    C["NO"]
  end
  K["Oxidation catalyst<br/>uses oxygen<br/>of the exhaust"]
  subgraph OUT["Out"]
    direction TB
    X["CO₂"]
    Y["CO₂ and water"]
    Z["part of the NO as NO₂"]
  end
  A --> K
  B --> K
  C --> K
  K --> X
  K --> Y
  K --> Z
  K --> H["Heat"]
  classDef phy fill:#e0e0e0,color:#222222
  classDef dev fill:#d9f2d9,color:#193c2c
  class A,B,C,X,Y,Z,H phy
  class K dev
```
*The catalyst helps gases to react with oxygen that is already in the lean exhaust.*

A **diesel oxidation catalyst** (DOC) is a ceramic or metal brick with many thin channels. The walls carry a porous coating
with platinum and palladium. A catalyst takes part in a reaction but is not used up. It lets the reaction run at a lower temperature.

| Reaction | Equation | Heat |
|---|---|---|
| Carbon monoxide | $CO + \tfrac{1}{2} O_2 \rightarrow CO_2$ | 283 kJ per mol CO |
| Hydrocarbons, here propene | $C_3H_6 + \tfrac{9}{2} O_2 \rightarrow 3\,CO_2 + 3\,H_2O$ | 1926 kJ per mol |
| Nitrogen monoxide | $NO + \tfrac{1}{2} O_2 \rightleftharpoons NO_2$ | 57 kJ per mol NO |

##### Conversion and light-off
The **conversion** is the removed part: 1 − (flow out ÷ flow in). It is small in a cold brick and rises steeply in a narrow
temperature range. The temperature with 50 % conversion is called the **light-off temperature**. The value depends on the gas and on
the coating. With a very high gas flow the conversion falls again, because the molecules have too little time to reach the wall.

##### NO₂: a balance, not a complete reaction
The third reaction can run in both directions. Hot NO₂ breaks up again into NO and oxygen. So the share of NO₂ first rises with
the temperature and then falls. The sum of NO and NO₂ stays the same: **an oxidation catalyst does not remove NOx**.
It only prepares it for the devices behind it:

- NO₂ burns soot in a filter ([note 05](05_particulate_filter.md)).
- A mixture of NO and NO₂ makes the SCR reaction faster ([note 07](07_scr_catalyst_and_control.md)).
- A storage catalyst stores NO₂ more easily than NO ([note 06](06_nox_storage_catalyst.md)).

##### Heater
Fuel that reaches the hot catalyst burns there. So the DOC is also a heater for everything behind it
([note 02](02_exhaust_temperature_management.md)).

##### Ageing
Heat lets the small metal particles grow together. The active surface becomes smaller. Sulphur and ash cover it. An old catalyst
therefore has a higher light-off temperature. Why the law asks for on-board diagnosis is part of the topic
[Automotive Concepts](../../../../02_Automotive_Concepts/README.md).

#### 2. In the Reference Package

The package is `NeoOxiCat`. Its subject is the oxidation catalyst, and it consists mainly of model components.

Models of gas and brick temperatures belong to `NeoExhMod` ([note 01](01_exhaust_model.md)), and the devices for
exhaust temperature to `NeoExhDvT` ([note 03](03_exhaust_devices.md)). Scheduling, calibration and fault management work as in [note 01](01_exhaust_model.md).

#### 3. Worked Example

All flows are invented. The exhaust is the one of [note 01](01_exhaust_model.md): 50 g/s, 55 W/K, 4.41 g/s of oxygen. All CO and HC should react, and
0.4 mmol/s of NO.

| Gas | Flow | Oxygen needed | Heat |
|---|---|---|---|
| CO | 0.5 mmol/s | 0.5 × 0.5 = 0.25 mmol/s | 0.5 × 283 = 142 W |
| C₃H₆ | 0.05 mmol/s | 0.05 × 4.5 = 0.225 mmol/s | 0.05 × 1926 = 96 W |
| NO | 0.4 mmol/s | 0.4 × 0.5 = 0.2 mmol/s | 0.4 × 57 = 23 W |
| Sum | | **0.675 mmol/s** | **261 W** |

1. **Oxygen:** 0.675 mmol/s × 32 mg/mmol = 21.6 mg/s. This is only 0.5 % of the oxygen in the exhaust. Oxygen is never the problem in a lean
   exhaust.
2. **Heat:** 261 W ÷ 55 W/K = 4.7 K. Normal exhaust hardly heats the catalyst.
3. **Compare with fuel:** 0.1 g/s of extra fuel gives 0.1 × 42 kJ/g = 4.2 kW, or 76 K.
4. **NOx balance:** before the catalyst 0.9 mmol/s NO and 0.1 mmol/s NO₂. Behind it 0.5 and 0.5. The sum is 1.0 mmol/s both times.

An old catalyst reaches only 80 % of the CO conversion. Then 0.1 mmol/s of CO leaves the brick.

#### 4. Elsewhere

| Device | Difference to the DOC |
|---|---|
| Three-way catalyst (gasoline) | Works at λ = 1 and also removes NOx |
| Coated particulate filter | Has the oxidation coating on the filter walls, so two devices share one body |
| Ammonia slip catalyst | An oxidation catalyst behind the SCR catalyst. It turns leftover ammonia mostly into nitrogen |

**Related**
- [05 · Particulate filter](05_particulate_filter.md)
- [07 · SCR catalyst and control](07_scr_catalyst_and_control.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
