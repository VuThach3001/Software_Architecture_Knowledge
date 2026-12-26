---
id: ecu-asw-exhaust-aftertreatment-n-06-nox-storage-catalyst
title: NOx storage catalyst
kind: concept
packages: [NeoNSC]
sources:
  code:
    - { package: NeoNSC, path: "NeoNSC" }
status: reviewed
---

# Cornell Notes

## Topic: NOx storage catalyst

### Cue Column
- Why can this catalyst work without a second tank?
- What happens in the lean phase and in the rich phase?
- Why is the lambda behind the catalyst close to 1 during the rich phase?
- Why is sulphur a problem?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  direction LR
  state "Lean phase<br/>NOx goes into the store" as L
  state "Rich phase<br/>NOx leaves as nitrogen" as R
  L --> R: then release
  R --> L: then store again
```
*The catalyst works in a cycle: a long lean phase and a short rich phase.*

A **NOx storage catalyst** is also called *lean NOx trap*. In lean exhaust NOx cannot be reduced easily, because there is so much
oxygen. This catalyst solves the problem in time instead of space: it first collects the NOx, and it reduces it later in a short phase
without free oxygen.

##### Lean phase: store
The coating contains platinum and a basic material, for example barium carbonate. Platinum turns NO into NO₂. The NO₂ then reacts with the store:

$$BaCO_3 + 2\,NO_2 + \tfrac{1}{2} O_2 \rightarrow Ba(NO_3)_2 + CO_2$$

The fuller the store, the harder it is for new NOx to find a free place. So the storage efficiency falls slowly, and more and
more NOx passes. A simple model keeps one number, the stored NOx mass:

$$\frac{dm}{dt} = \eta(m, T, \dot m_{gas}) \cdot \dot m_{NOx,in}$$

##### Rich phase: release and reduce
Now the engine gives an exhaust with λ below 1. It contains CO, hydrocarbons and hydrogen, and almost no oxygen. The nitrate breaks up, and the
released NO reacts at once on the noble metal:

$$Ba(NO_3)_2 + 3\,CO \rightarrow BaCO_3 + 2\,NO + 2\,CO_2$$
$$2\,NO + 2\,CO \rightarrow N_2 + 2\,CO_2$$

Together, one mole of stored NOx needs 2.5 moles of CO. The coating also stores some oxygen, which has to be used up first.

##### What two lambda sensors see
In the rich phase the sensor before the catalyst shows λ below 1. The sensor behind it stays near λ = 1 for some time, because the store
gives oxygen to the rich gas. When the store is empty, the rich gas passes. The length of this delay is a measure of the stored amount.

##### Sulphur
Fuel and oil contain a little sulphur. It forms barium sulphate, which is more stable than the nitrate. A normal rich phase does not
remove it. It blocks places in the store, and it needs a much higher temperature together with rich gas to leave. Such a
**desulphation** makes the material age.

##### A task for many functions
A diesel engine normally runs lean. A rich phase changes air, exhaust gas recirculation and injection together, and the torque
should stay the same. So this catalyst needs more coordination with the engine than an SCR system does.

#### 2. In the Reference Package

The package is `NeoNSC`. Its subject is the NOx storage catalyst.

Models of temperature and lambda belong to `NeoExhMod` ([note 01](01_exhaust_model.md)), and the sensors to the packages of
[note 09](09_exhaust_gas_sensors.md). Scheduling, calibration and fault management work as in [note 01](01_exhaust_model.md).

#### 3. Worked Example

All flows, times and efficiencies are invented. The exhaust of [note 01](01_exhaust_model.md) carries 1.0 mmol/s of NOx.

**Store for 60 seconds with an average efficiency of 90 %**

1. Stored: 1.0 × 0.9 × 60 = **54 mmol**. Counted as NO₂ with 46 g/mol, this is 2.48 g.
2. One barium takes two NOx. So 27 mmol of barium carbonate are used. With 197 g/mol this is 5.3 g.
3. Not stored: 6 mmol.

**Empty the store in 5 seconds**

1. CO: 54 × 2.5 = 135 mmol, or 135 × 28 = 3.8 g.
2. Per second: 27 mmol of CO.
3. Oxygen stored in the coating adds to this. If it is 20 mmol of O₂, it needs 40 mmol more CO, because two CO react with one O₂.
4. Sum: 175 mmol of CO, so 35 mmol/s over 5 s.

**Check of the overall equation**

$$Ba(NO_3)_2 + 5\,CO \rightarrow BaCO_3 + N_2 + 4\,CO_2$$

| Element | Left | Right |
|---|---|---|
| Nitrogen | 2 | 2 |
| Carbon | 5 | 1 + 4 = 5 |
| Oxygen | 6 + 5 = 11 | 3 + 8 = 11 |

Two NOx need five CO, so 2.5 per NOx. This is the factor used above.

#### 4. Elsewhere

| | NOx storage catalyst | SCR with urea |
|---|---|---|
| Reducing agent | CO, hydrocarbons and hydrogen from the fuel | Ammonia from a second tank |
| Work | In cycles | Continuous |
| Extra parts | Few | Tank, pump, heaters, valve |
| Noble metal | Much | Little or none |
| Main sensitivity | Sulphur | Balance of the ammonia |

Both can be combined. In a rich phase a storage catalyst can also form some ammonia, and an SCR catalyst behind it can use it (*passive SCR*).

**Related**
- [07 · SCR catalyst and control](07_scr_catalyst_and_control.md)
- [09 · Exhaust-gas sensors](09_exhaust_gas_sensors.md)
- [Fuel and Injection](../../03_Fuel-and-Injection/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
