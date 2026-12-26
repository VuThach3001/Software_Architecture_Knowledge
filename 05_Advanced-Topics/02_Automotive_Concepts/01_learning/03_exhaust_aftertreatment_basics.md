---
id: automotive-concepts-n-03-exhaust-aftertreatment-basics
title: Exhaust after-treatment basics
kind: concept
packages: [NeoExhMod, NeoExhMgT, NeoOxiCat, NeoPFlt, NeoNSC, NeoSCRCat, NeoDnoxCtl, NeoDosCpt]
sources:
  code:
    - { package: NeoExhMod, path: "NeoExhMod" }
    - { package: NeoExhMgT, path: "NeoExhMgT" }
    - { package: NeoOxiCat, path: "NeoOxiCat" }
    - { package: NeoPFlt, path: "NeoPFlt" }
    - { package: NeoNSC, path: "NeoNSC" }
    - { package: NeoSCRCat, path: "NeoSCRCat" }
    - { package: NeoDnoxCtl, path: "NeoDnoxCtl" }
    - { package: NeoDosCpt, path: "NeoDosCpt" }
status: reviewed
---

# Cornell Notes

## Topic: Exhaust after-treatment basics

### Cue Column
- Which four pollutants does a diesel engine produce, and which device handles each one?
- Why does a three-way catalyst not work on a diesel?
- Why must a particulate filter be cleaned while driving?
- Why does the software calculate temperatures that a sensor could measure?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E["Engine"] --> D["Oxidation catalyst<br/>CO and HC"]
  D --> F["Particulate filter<br/>soot"]
  F --> M["Mixing section"]
  U["Dosing valve<br/>urea solution"] --> M
  M --> S["SCR catalyst<br/>NOx"]
  S --> T["Tailpipe"]
  classDef phy fill:#e0e0e0,color:#222222
  classDef dev fill:#d9f2d9,color:#193c2c
  classDef act fill:#fff3b0,color:#3d3510
  class E,T,M phy
  class D,F,S dev
  class U act
```
*One common order of the devices. Other orders and combinations exist. Each device removes another pollutant.*

**After-treatment** cleans the exhaust gas after it has left the cylinder. It is needed because no
combustion is perfect:

| Pollutant | Origin | Device |
|---|---|---|
| Carbon monoxide (CO) and hydrocarbons (HC) | Fuel that burned only partly | Diesel oxidation catalyst (DOC) |
| Soot, part of the particulate mass (PM) | Zones with too little oxygen | Diesel particulate filter (DPF) |
| Nitrogen oxides (NOx: NO and NO₂) | Nitrogen of the air at high flame temperature | SCR catalyst or NOx storage catalyst |

There is a conflict inside the engine. A cooler combustion, for example with EGR, produces less NOx but more soot.
After-treatment gives the engineer more freedom in this choice.

A gasoline engine at λ = 1 can use one three-way catalyst, which takes the oxygen out of the NOx to burn CO and HC.
Diesel exhaust is full of free oxygen. CO and HC react with that oxygen, and the NOx stays. So NOx
needs a method of its own.

##### Oxidation catalyst
The DOC burns CO and HC without a flame. Two side effects are useful. It turns part of the NO into NO₂, which helps
the devices behind it. And it can produce heat on purpose: when extra fuel reaches the catalyst, it burns there.

##### Particulate filter
The gas flows through porous walls, and the soot stays. The filter fills up, and the back pressure rises. So the soot
must be burned. This is the **regeneration**:

| Kind | How it works |
|---|---|
| Passive | NO₂ oxidises the soot whenever the normal exhaust gas is hot enough |
| Active | The ECU heats the exhaust to roughly 600 °C, and the soot burns with oxygen |

The ECU has to estimate the **soot load**, because no simple sensor weighs the filter. It can use the pressure difference over
the filter and a model of soot production. Ash from the engine oil also remains in the filter, and
regeneration does not remove it.

##### Selective catalytic reduction
**SCR** uses ammonia (NH₃) as the reducing agent. *Selective* means that the ammonia reacts with the
NOx although much oxygen is present. The vehicle carries a urea solution with 32.5 % urea
(a known trade name is AdBlue). In the hot exhaust it becomes ammonia. The basic reaction is:

$$4\,NO + 4\,NH_3 + O_2 \rightarrow 4\,N_2 + 6\,H_2O$$

So one ammonia molecule removes one NO molecule. The catalyst can also **store** ammonia. This buffer helps
when the engine load changes quickly. Too much ammonia leaves the tailpipe, which is called **ammonia slip**. Too little
leaves NOx. The control must hold the balance.

##### NOx storage catalyst
This catalyst first stores NOx. From time to time the engine runs for a few seconds with λ below 1. The
rich exhaust then releases the stored NOx and reduces it to nitrogen. No second tank is needed, but fuel is.

##### Temperature decides
Every catalyst needs a minimum temperature. After a cold start the software may heat the exhaust, for example with later
injection. It needs temperatures at many places, also inside a catalyst, where no sensor is.
So a **model** calculates them, and a few sensors keep the model honest. Thermal mass
makes everything slow: seconds to minutes, not milliseconds.

#### 2. In the Reference Package

| Question | Package |
|---|---|
| How hot is the gas along the pipe? | `NeoExhMod` |
| How is the exhaust temperature managed? | `NeoExhMgT` |
| What do the catalysts and the filter do? | `NeoOxiCat`, `NeoPFlt`, `NeoNSC`, `NeoSCRCat` |
| How does the reducing agent reach the pipe? | `NeoDnoxCtl` (process of the dosing system) and `NeoDosCpt` (complex driver for pump and valve) |

The software can support several device types. Which ones a vehicle uses is the choice of a project. The details are in
the topic [Exhaust after-treatment](../../03_ECU-Software-Architecture/12_Application-Software/05_Exhaust-Aftertreatment/README.md)
and in the [package atlas](../../03_ECU-Software-Architecture/18_Package-Atlas/04_Exhaust-System/README.md).

#### 3. Worked Example

The invented engine of [note 01](01_engine_control_basics.md) delivers 45.5 g/s of exhaust. It burns 40 mg × 50 = 2 g/s of fuel.
All values below are invented too.

**How much urea solution?** The gas contains 46 mg/s of NOx, counted as NO₂ (46 g/mol). The SCR catalyst should remove 90 %.

1. NOx flow: 46 ÷ 46 = 1.0 mmol/s. To remove: 0.9 mmol/s.
2. Ammonia: one per NOx, so 0.9 mmol/s.
3. Urea: one molecule gives two ammonia, so 0.45 mmol/s × 60 mg/mmol = 27 mg/s.
4. Solution with 32.5 % urea: 27 ÷ 0.325 = 83 mg/s, or about 0.3 kg per hour.
5. NOx after the catalyst: 4.6 mg/s.

**How much fuel to heat the filter?** The exhaust has cooled to 300 °C on its way to the
catalyst and should reach 600 °C. Assume that all the extra fuel burns in the oxidation catalyst and that no heat is lost.

1. Heat flow: 45.5 g/s × 1.1 J/(g·K) × 300 K = 15.0 kW.
2. Fuel at 42 kJ/g: 15.0 ÷ 42 = 0.357 g/s.
3. Per combustion: 0.357 g/s ÷ 50 = 7.1 mg as a post injection.
4. Oxygen check: 7.1 × 14.5 = 103 mg of air. At λ = 1.5 one third of 870 mg is left, so 290 mg. This is enough.

During regeneration the engine needs 0.357 ÷ 2 = 18 % more fuel, and the driver should feel nothing. So
regenerations should be rare, and the soot estimate has to be good.

#### 4. Elsewhere

| Engine or method | Typical cleaning |
|---|---|
| Gasoline, λ = 1 | Three-way catalyst, often with a particulate filter |
| Diesel with urea | DOC, DPF and SCR; filter and SCR coating can share one body |
| Diesel without urea | DOC, DPF and NOx storage catalyst |
| Less cleaning, better combustion | EGR and high rail pressure reduce the raw emissions first |

**Related**
- [01 · Engine control basics](01_engine_control_basics.md)
- [06 · OBD legislation basics](06_obd_legislation_basics.md): why these devices are monitored
- [Control theory](../../../02_Software/14_Control-Theory/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
