---
id: ecu-asw-exhaust-aftertreatment-n-07-scr-catalyst-and-control
title: SCR catalyst and control
kind: concept
packages: [NeoSCRCat, NeoSCRCtl, NeoDnoxCtl]
sources:
  code:
    - { package: NeoSCRCat, path: "NeoSCRCat" }
    - { package: NeoSCRCtl, path: "NeoSCRCtl" }
    - { package: NeoDnoxCtl, path: "NeoDnoxCtl" }
status: reviewed
---

# Cornell Notes

## Topic: SCR catalyst and control

### Cue Column
- Which three SCR reactions exist, and which one is the fastest?
- What does the ammonia store in the catalyst do?
- Why does a hotter catalyst lose ammonia?
- What do feedforward, model and feedback contribute?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  D["Ammonia<br/>from dosing"] -->|"+"| S["Ammonia stored<br/>on the walls"]
  S -->|"− reaction"| N["NOx becomes<br/>nitrogen"]
  S -->|"− oxidation"| X["Lost by reaction<br/>with oxygen"]
  S -->|"− desorption"| P["Ammonia slip"]
  classDef phy fill:#e0e0e0,color:#222222
  classDef dev fill:#d9f2d9,color:#193c2c
  class D,N,X,P phy
  class S dev
```
*The catalyst is a store with one inflow and three outflows. The control wants the reaction and not the slip.*

**Selective catalytic reduction** (SCR) removes NOx with ammonia (NH₃), also when much oxygen is present. The ammonia first sticks to the wall of the
catalyst. This is called **adsorption**. Then it reacts with NOx from the gas.

##### Three reactions

| Name | Equation | NH₃ per NOx |
|---|---|---|
| Standard | $4\,NO + 4\,NH_3 + O_2 \rightarrow 4\,N_2 + 6\,H_2O$ | 1 |
| Fast | $NO + NO_2 + 2\,NH_3 \rightarrow 2\,N_2 + 3\,H_2O$ | 1 |
| NO₂ | $6\,NO_2 + 8\,NH_3 \rightarrow 7\,N_2 + 12\,H_2O$ | 1.33 |

The fast reaction needs equal parts of NO and NO₂. This explains why the NO₂ from the [oxidation catalyst](04_oxidation_catalyst.md)
is welcome, but only up to one half. More NO₂ leads to the third reaction, which is slower and needs more ammonia.

##### The store
A catalyst can hold much more ammonia than it uses in a second. A fuller store gives a better conversion. The capacity
falls when the catalyst becomes hotter. The balance is:

$$\frac{dS}{dt} = \dot n_{NH_3,in} - \dot n_{reaction} - \dot n_{oxidation} - \dot n_{slip}$$

The store has two effects on control:

- **Good:** a short error in the dosing does not matter. The store fills the gap.
- **Difficult:** the usual sensors of a vehicle cannot measure the stored amount. A wrong amount is noticed only later, as NOx or as ammonia behind the catalyst.

##### Control in three parts

| Part | Question | Tool |
|---|---|---|
| Feedforward | How much NH₃ does the current NOx need? | NOx flow times a ratio |
| Model | How full is the store, and how full should it be? | Balance above, with a capacity that depends on the temperature |
| Feedback | Does the real NOx behind the catalyst fit the model? | Controller or observer with a NOx sensor |

The ratio of ammonia to NOx is often called **alpha**. With alpha = 1 and the first two reactions, all NOx could disappear in theory.

The feedback has a trap. Many NOx sensors react to ammonia too ([note 09](09_exhaust_gas_sensors.md)). A high signal can mean "too little ammonia" or "too much
ammonia". The two cases need opposite answers. So the feedback must be slow and supported by the model.

#### 2. In the Reference Package

| Package | Subject |
|---|---|
| `NeoSCRCat` | The SCR catalyst |
| `NeoDnoxCtl` | Control of the SCR dosing system, see [note 08](08_dosing_control.md) |
| `NeoSCRCtl` | Diagnostic data and support functions of the SCR system |

The three parts of the control in part 1 are textbook knowledge. This note does not describe the control of the packages. Scheduling, calibration and fault management work as in [note 01](01_exhaust_model.md).

#### 3. Worked Example

All values are invented. Oxidation of ammonia is ignored.

**Fill the store.** The catalyst has 250 °C and can hold 200 mmol. It contains 100 mmol.

1. The dosing gives 1.2 mmol/s of NH₃. The reaction uses 0.9 mmol/s.
2. The store grows by 0.3 mmol/s. After 60 s it holds 100 + 18 = **118 mmol**.

**A short gap.** For 20 s no ammonia arrives. The reaction still needs 0.9 mmol/s.

1. The store gives 18 mmol and falls back to 100 mmol.
2. The store is still half full, so the NOx conversion hardly changes.

**The temperature rises.** The catalyst holds 118 mmol again. Now it heats up to 350 °C, and its capacity falls to 110 mmol.

1. At least 118 − 110 = 8 mmol no longer fit.
2. 8 mmol × 17 mg/mmol = **136 mg** of ammonia. What does not react leaves the catalyst as slip.

**Two mixtures.** The gas carries 1.0 mmol/s of NOx.

| Mixture | Reaction | NH₃ needed for all NOx |
|---|---|---|
| 0.5 NO and 0.5 NO₂ | All fast | 1.0 mmol/s |
| 0.2 NO and 0.8 NO₂ | 0.4 fast, then 0.6 NO₂ | 0.4 + 0.6 × 8 ÷ 6 = 1.2 mmol/s |

With too much NO₂ the same NOx needs 20 % more ammonia.

#### 4. Elsewhere

| Field | Difference |
|---|---|
| Power plant | Constant load, large catalyst, often gaseous ammonia. Control is much easier. |
| Ship | Very large engine, urea solution often with 40 % urea |
| Two SCR catalysts in a row | The second one can use the ammonia that slips out of the first one |
| Ammonia sensor behind the catalyst | Solves the trap of the feedback, but it is an extra part |

**Related**
- [04 · Oxidation catalyst](04_oxidation_catalyst.md)
- [08 · Dosing control](08_dosing_control.md)
- [Control theory](../../../../../02_Software/14_Control-Theory/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
