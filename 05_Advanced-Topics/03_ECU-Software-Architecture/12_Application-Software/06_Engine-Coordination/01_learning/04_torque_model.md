---
id: ecu-asw-engine-coordination-n-04-torque-model
title: Torque model
kind: concept
packages: [NeoTME, NeoTCE, NeoInjSys, NeoCoEng]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.3.2" }
  code:
    - { package: NeoTME, path: "NeoTME/NeoCnvSet_Trq2Q/neocnvset_trq2q.c" }
    - { package: NeoTME, path: "NeoTME/NeoCnvSet_TrqMICalc/neocnvset_trqmicalc.c" }
    - { package: NeoTME, path: "NeoTME/NeoCnvLead_Trq2Q/neocnvlead_trq2q.c" }
    - { package: NeoTME, path: "NeoTME/NeoPhyMod_GenCur/neophymod_gencur.c" }
    - { package: NeoTME, path: "NeoTME/NeoPhyMod_CalcCor/neophymod_calccor.c" }
    - { package: NeoTME, path: "NeoTME/NeoActMod_Q2Trq/neoactmod_q2trq.c" }
    - { package: NeoTME, path: "NeoTME/NeoTME_SrvLib/neotme_srvlib.c" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCtl_qCo" }
status: draft
---

# Cornell Notes

## Topic: Torque model

### Cue Column
- Which two directions does a torque model calculate?
- What does the efficiency factor say?
- Why must a torque map rise strictly?
- Where does the slow path get its efficiency from?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    T["Set torque<br/>Nm"] --> F["Forward model<br/>map and correction"]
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

`NeoTME` has 29 component folders, seven of them only for shared declarations. The prefix tells you the role:

| Prefix | Role |
|---|---|
| `NeoCnvSet_...` | Forward conversion for the set path |
| `NeoCnvLead_...` | Forward conversion for the lead path |
| `NeoPhyMod_...` | Base maps, corrections and the selection of the map |
| `NeoActMod_...` | Backward conversion: actual torque and power |
| `NeoRngMod_...` | Range of the engine: highest torque over engine speed |

##### Forward, set path

The conversion runs in the engine-synchronous tasks, in these steps:

1. **Remove the shares of other injections.** One combustion can have several injections. Small
   pilot injections before the main injection also produce torque. `NeoCnvSet_TrqMICalc` subtracts
   these shares. What remains is the torque of the main injection. Later injections can contribute too; they are left out here.
2. **Read the base map.** `NeoPhyMod_GenCur` selects the map for the present operating mode.
   `NeoCnvSet_Trq2Q` reads the quantity for torque and speed.
3. **Correct.** `NeoPhyMod_CalcCor` provides a correction factor. The quantity is **divided** by it.
   A factor below 1 means "burns worse than the reference", so more fuel is needed.
4. **Add the pilot quantities again.** The sum is the set quantity.
5. **Calculate the efficiency.** Set torque divided by set quantity.

If the coordinator changes the operating mode, steps 2 to 4 run for the present and for the next mode.
The results are blended with the ramp factor of note 01.

##### Forward, lead path

`NeoCnvLead_Trq2Q` has no map of its own. It divides the lead torque by the efficiency that the set path
calculated in step 5. This is simple and keeps both paths consistent. The air functions get a quantity
that fits the present combustion.

##### Backward

`NeoActMod_Q2Trq` multiplies the set quantity from `NeoInjCtl_qCo` in `NeoInjSys` by the same efficiency.
The result is the actual inner torque. `NeoActMod_TrqCalc` then takes the drag torque into account and
publishes the crankshaft torque. The drag torque is an input of the model. "Actual" is therefore a model value.
It is based on the commanded quantity, not on a measurement.

##### During the start

A cold, slow engine is far away from any map. While the engine is ready or starting, the forward
direction uses one fixed efficiency instead of map and correction. The backward direction reports the
start torque itself.

##### One map for both directions

Some functions need torque from a quantity with the full map. The library `NeoTME_SrvLib` does not store a second map. It searches
the same map backwards. This works only if the quantity rises strictly with the torque. A flat piece
would have several answers. The base maps are checked during initialization. The project map
sets are contributed from `NeoConf/NeoTME`, separate from the code.

#### 3. Worked Example

The example of notes 02 and 03 ends here. All numbers are invented. The base map gives 1 mg for each 5 Nm.
The correction factor is 0.8. A pilot injection of 2.5 mg contributes 10 Nm. The drag loss is 20 Nm.

| Step | Idle | Driver request | Intervention |
|---|---|---|---|
| Set torque, inner | 25 Nm | 220 Nm | 150 Nm |
| Minus pilot share of 10 Nm | 15 Nm | 210 Nm | 140 Nm |
| Base map, divided by 5 | 3 mg | 42 mg | 28 mg |
| Correction, divided by 0.8 | 3.75 mg | 52.5 mg | 35 mg |
| Plus pilot of 2.5 mg | **6.25 mg** | **55 mg** | **37.5 mg** |
| Efficiency | 4.0 Nm/mg | 4.0 Nm/mg | 4.0 Nm/mg |

**Lead path during the intervention:** 220 Nm ÷ 4.0 Nm/mg = 55 mg. The air functions still prepare for
55 mg, while only 37.5 mg are injected.

**Backward check:** 4.0 × 37.5 = 150 Nm inner torque. Minus 20 Nm drag loss gives 130 Nm at the
crankshaft. This is exactly what the gearbox allowed in note 03.

The equal efficiency in all three columns comes from the simple invented map. With a real map it changes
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
