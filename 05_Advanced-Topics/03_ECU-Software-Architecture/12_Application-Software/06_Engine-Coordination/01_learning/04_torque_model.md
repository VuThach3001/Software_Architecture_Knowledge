---
id: ecu-asw-engine-coordination-n-04-torque-model
title: Torque model
kind: concept
packages: [NeoTME, NeoTCE]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.3.2" }
  code:
    - { package: NeoTME, path: "NeoTME/NeoCnvSet_Trq2Q/neocnvset_trq2q.c" }
    - { package: NeoTME, path: "NeoTME/NeoCnvLead_Trq2Q/neocnvlead_trq2q.c" }
    - { package: NeoTME, path: "NeoTME/NeoPhyMod_CalcCor/neophymod_calccor.c" }
    - { package: NeoTME, path: "NeoTME/NeoActMod_Q2Trq/neoactmod_q2trq.c" }
    - { package: NeoTME, path: "NeoTME/NeoTME_SrvLib/neotme_srvlib.c" }
status: reviewed
---

# Cornell Notes

## Topic: Torque model

### Cue Column
- Which two directions does a torque model calculate?
- What does the efficiency factor say?
- Why must a torque map rise strictly?
- Which value do the two directions share?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    T["Set torque<br/>Nm"] --> F["Forward model<br/>torque ÷ efficiency"]
    F --> Q["Fuel quantity<br/>mg"]
    Q --> I["Injection"]
    Q --> B["Backward model<br/>efficiency × quantity"]
    B --> A["Actual torque<br/>Nm"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class T,F,Q,I,B,A app
```
*The forward direction tells the injection what to do. The backward direction tells other functions what the engine delivers.*

Torque coordination ends with a torque. An injector needs a fuel quantity. The **torque model** connects
the two worlds. It works in both directions:

- **Forward:** which quantity gives the desired torque?
- **Backward:** which torque does the injected quantity give? Most vehicles have no torque sensor on
  the crankshaft, so this calculated value is used as actual torque.

The relation is not constant. It depends on engine speed, on load and on how well the fuel burns. A
**base map** stores it for a reference condition. **Corrections** describe the distance
from the reference, for example a different injection timing or air state. AUTOSAR lists the calculation of the
actual engine torque as a task of the combustion engine (`EXP_AIPowertrain` 5.3.2). The torque that speeds up
the engine's own rotating mass is not part of these torque values (3.2).

In this note, **efficiency** means torque per fuel quantity, in Nm per mg. It is a ratio for the
software and not the thermal efficiency in percent.

#### 2. In the Reference Package

`NeoTME` has many component folders. The prefix tells you the role:

| Prefix | Role |
|---|---|
| `NeoCnvSet_...` | Forward conversion for the set path |
| `NeoCnvLead_...` | Forward conversion for the lead path |
| `NeoPhyMod_...` | Base maps, corrections and the selection of the map |
| `NeoActMod_...` | Backward conversion: actual torque and power |
| `NeoRngMod_...` | Range of the engine: highest torque over engine speed |

##### The textbook calculation

The core of a torque model fits into two lines:

1. `efficiency = efficiency of the base map × correction factor`
2. `quantity = inner torque ÷ efficiency`

The **base map** belongs to a reference condition: warm engine, usual injection timing, usual air state. The
**correction factor** tells how far the present condition is from it. A factor below 1 means "burns worse
than the reference". The same torque then needs more fuel. A model can have several factors, one for each
influence, and multiply them.

An engine with several operating modes needs a base map for each mode. During a change it calculates the
quantity for both modes and blends them with the ramp factor of note 01. An injection system can also split one quantity into
several injections. [Fuel and injection](../../03_Fuel-and-Injection/README.md) explains why.

##### Two forward conversions

The torque coordination delivers two torques (note 03), so there are two conversions. The set path needs the
quantity of the next injection. The lead path needs the quantity for which the air is prepared. Both must use
the same picture of the engine. If they had different models, the air would not fit the fuel even in steady
driving, when both torques are equal.

##### Backward

The backward direction turns line 2 around: `inner torque = efficiency × quantity`. Minus the drag loss, this
gives the crankshaft torque. The `NeoActMod_...` folders have this job. The result is a **model value**. It is only as
good as the map and the knowledge of the quantity. The word "actual" in a signal name does not mean "measured".

##### Both directions must agree

If you go forward and then backward, you must get the torque you started with. There are two ways to
ensure this:

| Way | Advantage | Condition |
|---|---|---|
| One map, searched in both directions | No second map to calibrate | The quantity must rise strictly with the torque |
| Two maps, one per direction | Simple reading in both directions | Somebody must keep the maps consistent |

A flat piece in a curve would give several answers in the backward search. That is why a torque map must rise
strictly. The library `NeoTME_SrvLib` offers model calculations to other functions, so they do not need a torque model of
their own. The maps of a project come from `NeoConf/NeoTME`, separate from the code.

##### Outside the map

A map is calibrated for a running engine. A cold engine at very low speed is far away from the reference
condition. The start therefore needs its own torque and its own data ([note 05](05_engine_start.md)).

#### 3. Worked Example

The example of notes 02 and 03 ends here. All numbers are invented. The base map gives 5 Nm per mg. The
engine burns a little worse than in the reference condition, so the correction factor is 0.8. The drag loss is 20 Nm.

`efficiency = 5 × 0.8 = 4 Nm per mg`

| Step | Idle | Driver request | Intervention |
|---|---|---|---|
| Set torque, inner | 25 Nm | 220 Nm | 150 Nm |
| Without correction, divided by 5 | 5 mg | 44 mg | 30 mg |
| With correction, divided by 4 | **6.25 mg** | **55 mg** | **37.5 mg** |

**Lead path during the intervention:** 220 Nm ÷ 4 Nm/mg = 55 mg. The air functions still prepare for
55 mg, while only 37.5 mg are injected.

**Backward check:** 4 × 37.5 = 150 Nm inner torque. Minus 20 Nm drag loss gives 130 Nm at the
crankshaft. This is exactly what the gearbox allowed in note 03.

**What a wrong factor does.** Assume that the engine really burns with a factor of 0.75, but the model still uses 0.8. The
real efficiency is 5 × 0.75 = 3.75 Nm per mg. The 37.5 mg then give 140.6 Nm and not 150 Nm. The backward
direction still reports 150 Nm, because it uses the same wrong factor. A model cannot see its own error.

The efficiency is the same in all three columns, because the invented map is so simple. With a real map it changes
with the operating point.

#### 4. Elsewhere

A gasoline engine with a fixed air-fuel ratio uses the air mass as main input. Its model multiplies
a best possible torque by efficiencies for ignition angle and mixture. The structure is the same: reference
map, corrections, and an inverse for the set points.

A physical alternative is a cylinder pressure sensor. The inner torque can then be calculated from the
measured pressure, and the model can be corrected during operation. This costs a sensor and much
computing time for each combustion.

**Related**
- [01 · Engine coordinator](01_engine_coordinator.md)
- [03 · Torque coordination](03_torque_coordination.md)
- [Fuel and injection](../../03_Fuel-and-Injection/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
