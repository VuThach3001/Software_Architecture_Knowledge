---
id: ecu-asw-engine-coordination-n-03-torque-coordination
title: Torque coordination
kind: concept
packages: [NeoTCE, NeoEngDem, NeoTME, NeoEngStrt]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.3, 3.4, 5.1, 6.3.5" }
  code:
    - { package: NeoTCE, path: "NeoTCE/NeoCoETS_TrqCalc/neocoets_trqcalc.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoCoETS_StTrqLimCalc/neocoets_sttrqlimcalc.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthLead_TrqCalc/neopthlead_trqcalc.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthSet_TrqCalc/neopthset_trqcalc.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthSet_OvrRunCoord" }
status: reviewed
---

# Cornell Notes

## Topic: Torque coordination

### Cue Column
- When does a coordinator take the minimum, and when the maximum?
- Why does one torque request become two values?
- Which path does a short intervention change?
- Which rhythm fits the slow path, and which one the fast path?

### Notes Section

#### 1. Essence

![Four stages show a driver demand of 200 newton metres, the conversion to inner torque, the split into a high slow path and a reduced fast path, and the fuel quantity](assets/03_torque_coordination-demand-to-quantity.svg)

*One request on its way to the injectors. The values are invented and are the ones used in notes 02 to 04.*

Torque coordination turns many demands and limits into one result. Two operations are enough for
most cases:

- **Minimum selection** applies a limit or a reducing request. The smaller value wins.
- **Maximum selection** applies an increasing request. The larger value wins, for example when a
  drag torque control wants to prevent locked wheels in overrun.

The order matters. The last operation has the last word. A design therefore puts a limit that must
always hold at the end of the chain. AUTOSAR shows such a chain of minimum and maximum steps for
the driver, the longitudinal control of the vehicle and the stability control. It says clearly that this is
an example and not a standard (`EXP_AIPowertrain` 6.3.5). The same idea exists one level higher, where the
powertrain coordinator ranks and distributes torque (5.1).

##### Slow and fast path

Torque can be changed at two speeds. Air has to flow and a turbocharger has to turn faster. That
takes many engine cycles. The fuel quantity, or the ignition angle, can change from one combustion to
the next. So one request becomes two values:

| | Slow path (lead) | Fast path (set) |
|---|---|---|
| Question | What will be needed soon? | What must the next combustion deliver? |
| Acts on | Air, boost pressure | Fuel quantity or ignition |
| During a short intervention | Stays high | Drops at once |

AUTOSAR uses the words *Slow* and *Fast* for this (3.3). It explains them for gasoline engines, where
the difference between the two values is called **torque reserve**.

An **intervention** is a request from another ECU for a short time. During a gear change the gearbox
asks for less torque. If the slow path followed, the boost pressure would fall and would be missing
after the gear change. AUTOSAR lists typical signal sets for this case (3.4). The request can be absolute
("reduce **to** this torque") or relative ("reduce **by** this torque").

#### 2. In the Reference Package

`NeoTCE` is small. The names in the package are
**lead path** for the slow and **set path** for the fast value.

```mermaid
flowchart LR
    N["Demands"] --> C["NeoCoETS_TrqCalc<br/>to inner torque"]
    C --> L["NeoPthLead_TrqCalc<br/>slow path"]
    C --> S["NeoPthSet_TrqCalc<br/>fast path"]
    M["Limits"] --> L
    M --> S
    L --> A["Air and boost<br/>functions"]
    S --> Q["NeoTME<br/>torque to quantity"]
    S --> O["NeoPthSet_OvrRunCoord<br/>overrun"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class N,C,L,S,M,A,Q,O app
```
*After the conversion to inner torque, the two paths are separate components with separate limits.*

| Component | Role |
|---|---|
| `NeoCoETS_TrqCalc` | Converts the demands from crankshaft torque to inner torque |
| `NeoPthLead_TrqCalc` | Lead path: applies the limits to the slow demand |
| `NeoPthSet_TrqCalc` | Set path: applies the limits to the fast demand |
| `NeoCoETS_StTrqLimCalc` | Reports whether a limit is active |
| `NeoPthSet_OvrRunCoord` | Handles overrun, when the wheels drive the engine |

Four general points help when you read such a package:

1. **The rhythm should fit the physics.** The fast torque must be ready for the next combustion at any speed. An
   engine-synchronous task fits this, because the crankshaft starts it. Air is slow, so a fixed time is good
   enough for the slow path.
2. **A name is not a schedule.** The name of a process can contain a period. Only the generated schedule shows
   the task that really calls it.
3. **The start is a special case.** While the engine is starting, the driver demand has no meaning yet. A start
   torque takes its place. `NeoEngStrt` has this job (note 05).
4. **Torque is also a measure of load.** Many functions do not control torque at all. They read it, because it
   tells them how hard the engine works.

The limits are inputs of `NeoTCE`. A project decides where they come from (note 02). The exact chain is project
data and is left out here.

#### 3. Worked Example

The example of note 02 continues. All values are invented. The driver asks for 200 Nm at the crankshaft,
which is 220 Nm inner torque. The general limit is 300 Nm inner torque in both paths. Now the gearbox
wants to shift and allows only 130 Nm at the crankshaft in the fast path.

First convert the intervention to the same quantity: 130 + 20 = 150 Nm inner torque.

| Moment | Lead path | Set path |
|---|---|---|
| Before the shift | min(220, 300) = **220 Nm** | min(220, 300) = **220 Nm** |
| During the shift | min(220, 300) = **220 Nm** | min(220, 300, 150) = **150 Nm** |
| After the shift | min(220, 300) = **220 Nm** | min(220, 300) = **220 Nm** |

The difference of 70 Nm is the reserve. The air for 220 Nm is still there. When the intervention
ends, the fast path can return to 220 Nm with the next injections. The driver feels a short gap and no slow
build-up.

A typical mistake is to compare 130 Nm with 220 Nm directly. One value is at the crankshaft and the other
is inner torque. Convert before you select.

#### 4. Elsewhere

In a gasoline engine the fast path uses the ignition angle. A late ignition lowers the torque while the
air stays, but it wastes fuel and heats the exhaust. Where the fuel quantity sets the torque, as in a
diesel engine, less fuel lowers the torque without this loss. AUTOSAR therefore says that only
the fast interfaces are relevant for conventional diesel engines, and that future ones could use both (3.3).

An older approach has no common torque quantity. Each function changes the injection or the ignition
directly. Every new function then has to know all the others.

**Related**
- [02 · Engine demand](02_engine_demand.md)
- [04 · Torque model](04_torque_model.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
