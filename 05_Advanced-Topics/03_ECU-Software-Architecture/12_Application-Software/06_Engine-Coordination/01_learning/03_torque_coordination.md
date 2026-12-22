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
status: draft
---

# Cornell Notes

## Topic: Torque coordination

### Cue Column
- When does a coordinator take the minimum, and when the maximum?
- Why does one torque request become two values?
- Which path does a short intervention change?
- Which tasks calculate the slow and the fast path?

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

`NeoTCE` is small: six component folders, one of them with shared headers. The names in the package are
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

| Component | Role | Runs in |
|---|---|---|
| `NeoCoETS_TrqCalc` | Adds the idle governor torque to the set demand, converts crankshaft torque to inner torque | A periodic task |
| `NeoPthLead_TrqCalc` | Limits the lead demand, reports the highest possible torque | 5 ms and 10 ms tasks |
| `NeoPthSet_TrqCalc` | Limits the set demand, applies fast corrections | Engine-synchronous tasks |
| `NeoCoETS_StTrqLimCalc` | Reports whether a limit is active, calculates the relative engine load | 20 ms task |
| `NeoPthSet_OvrRunCoord` | Detects overrun, when the wheels drive the engine | Engine-synchronous tasks |

Four points are worth remembering:

1. **The process name is not the schedule.** The process in `NeoCoETS_TrqCalc` has "5 ms" in its name.
   A name does not decide when a process runs. Only the generated schedule shows the task that really calls it.
2. **The rhythm fits the physics.** The set path is calculated in the engine-synchronous tasks. The
   result is ready for the next injection at any speed. The lead path acts on slow air, so a fixed
   time is good enough.
3. **During the start both paths change their source.** While the engine is ready or starting, they use
   the start torque of `NeoEngStrt` (note 05) and not the demand of the driver.
4. **The set torque is a central signal.** The generated cross reference lists more than 100 processes and functions that read
   it. Many of them do not control torque at all. They use it as a measure of engine load.

The limits are inputs of `NeoTCE`. A project decides where they come from (note 02). The exact chain and the order of the
corrections are project data and are left out here.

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
