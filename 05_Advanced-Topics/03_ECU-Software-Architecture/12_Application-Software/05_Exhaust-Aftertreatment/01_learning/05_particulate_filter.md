---
id: ecu-asw-exhaust-aftertreatment-n-05-particulate-filter
title: Particulate filter
kind: concept
packages: [NeoPFlt, NeoExhDvP]
sources:
  code:
    - { package: NeoPFlt, path: "NeoPFlt" }
    - { package: NeoExhDvP, path: "NeoExhDvP" }
status: reviewed
---

# Cornell Notes

## Topic: Particulate filter

### Cue Column
- How does a filter with closed channels let the gas pass?
- Which two gases can burn soot, and what is the difference?
- Why does the pressure alone not tell the soot mass?
- What stays in the filter for ever?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E["Soot from<br/>the engine"] -->|"+"| L["Soot load<br/>in grams"]
  N["Burned by NO₂"] -->|"−"| L
  O["Burned by O₂"] -->|"−"| L
  L --> M["Load estimate"]
  P["Pressure difference<br/>and gas flow"] --> M
  M --> R["Filter<br/>functions"]
  classDef phy fill:#e0e0e0,color:#222222
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  class E,N,O,L phy
  class M,R app
  class P ecu
```
*The soot load is a balance. Two independent ways lead to an estimate: a model of the balance and a pressure measurement.*

A **diesel particulate filter** (DPF) is a ceramic brick with many channels. Every channel is closed at one end, and
the neighbours are closed at the other end. The gas has to pass through the porous wall. The soot stays on the wall and forms a layer. This
layer filters even better than the wall, so a good filter holds nearly all particles.

##### Burning the soot
Soot is mostly carbon. Two gases can burn it:

| | With NO₂ | With oxygen |
|---|---|---|
| Equation | $C + 2\,NO_2 \rightarrow CO_2 + 2\,NO$ | $C + O_2 \rightarrow CO_2$ |
| Usual name | Passive regeneration | Active regeneration |
| Temperature, order of magnitude | From about 250 °C | From about 550 to 600 °C |
| Speed | Slow | Fast, and it heats itself |

The first way needs NO₂, which the oxidation catalyst makes. The NO₂ becomes NO again, so the sum of NOx does not change.

The second way releases heat: 394 kJ for each mole of carbon. A filter with too much soot could become so hot that the ceramic
breaks. This is the main reason for a good estimate of the load. If soot burns too often, fuel is wasted. If it burns too late, the filter
is in danger.

##### Two estimates of the soot load
- **Balance model:** add the soot from the engine, subtract the burned soot. It is always available, but the
  errors add up over hours.
- **Pressure model:** the soot layer resists the flow. The pressure difference grows with the load **and** with the gas flow. So the
  software has to divide by the flow. With a small flow the pressure is small and the result is uncertain.

The two methods have different errors. A combination is better than each one alone.

##### Ash
Engine oil contains metals. They form **ash**, which cannot burn. It stays in the filter after every regeneration, fills the channels from the end and
raises the pressure slowly over the whole life. A load model that ignores ash reads too much soot.

#### 2. In the Reference Package

The package is `NeoPFlt`. Its subject is the particulate filter. It contains control components and shared functions, and
diagnosis belongs to the package.

The devices for exhaust pressure are in `NeoExhDvP` ([note 03](03_exhaust_devices.md)), and the temperature of the exhaust is the subject
of `NeoExhMgT` ([note 02](02_exhaust_temperature_management.md)). The two estimates of part 1 are textbook
knowledge. This note does not describe the functions of the package. Scheduling, calibration and fault management work as in [note 01](01_exhaust_model.md).

#### 3. Worked Example

All values and the pressure formula are invented. The filter has 2.5 litres.

**Balance model**

1. Start: 8.0 g of soot. The engine makes 1.0 mg/s, so 3.6 g per hour.
2. NO₂ burns 1.2 g per hour. The rest is 2.4 g per hour.
3. After 2 hours: 8.0 + 2 × 2.4 = **12.8 g**, or 5.12 g per litre.

**Pressure model.** The gas has 300 °C and 105 kPa.

1. Density: 105 000 ÷ (287 × 573) = 0.638 kg/m³. The flow of 50 g/s is 282 m³/h.
2. The sensor shows 5.75 kPa after the offset correction of [note 03](03_exhaust_devices.md).
3. Resistance: 5.75 ÷ 282 = 0.0204 kPa per m³/h.
4. The invented filter follows: resistance = 0.010 + 0.002 × load. So the load is 0.0104 ÷ 0.002 = 5.2 g per litre, or **13.0 g**.

The two methods differ by 0.2 g. This is a good result. After 100 g of ash the clean resistance could be 0.012 instead of 0.010. The
same pressure would then mean only 4.2 g per litre.

**Heat.** 12.8 g of carbon are 12.8 ÷ 12.01 = 1.07 mol. They release 1.07 × 394 = 420 kJ and need 34 g of oxygen. If all this heat stayed in a filter with 3 kJ/K, the
filter would become 140 K hotter. The gas flow normally carries most of it away.

**How much could NO₂ burn?** With 0.5 mmol/s of NO₂ the equation allows 0.25 mmol/s of carbon, so 3 mg/s. The example assumes about a ninth of it. The
rest of the NO₂ passes the filter without meeting soot.

#### 4. Elsewhere

| Alternative | Idea |
|---|---|
| Gasoline particulate filter | Less soot and hotter gas. Oxygen is often the missing part, because the engine runs at λ = 1 |
| Fuel additive | A metal in the fuel lets the soot burn at a lower temperature, but it leaves more ash |
| Filter with SCR coating | One body for soot and NOx. The soot and the SCR reaction compete for the NO₂ |

**Related**
- [04 · Oxidation catalyst](04_oxidation_catalyst.md)
- [02 · Exhaust temperature management](02_exhaust_temperature_management.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
