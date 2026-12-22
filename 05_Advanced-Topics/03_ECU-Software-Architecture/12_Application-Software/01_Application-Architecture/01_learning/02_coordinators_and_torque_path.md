---
id: ecu-asw-application-architecture-n-02-coordinators-and-torque-path
title: Coordinators and torque path
kind: concept
packages: [NeoCoEng, NeoEngDem, NeoTCE, NeoTME, NeoInjSys, NeoEngStrt, NeoAirMod, NeoBstCtl]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 3.3, 5.1, 5.3.2, 6.3.5" }
  code:
    - { package: NeoTCE, path: "NeoTCE/NeoCoETS_TrqCalc/neocoets_trqcalc.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthLead_TrqCalc/neopthlead_trqcalc.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthSet_TrqCalc/neopthset_trqcalc.c" }
    - { package: NeoTME, path: "NeoTME/NeoCnvLead_Trq2Q/neocnvlead_trq2q.c" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCtl_qCo/neoinjctl_qco.c" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StEng/neocoeng_steng.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: draft
---

# Cornell Notes

## Topic: Coordinators and torque path

### Cue Column
- What does a coordinator do, and why are there so many of them?
- Why is torque the common language between vehicle and engine?
- Why does one demand become a lead value and a set value?
- Which package takes which step from the demand to air and fuel?
- Why do the two paths run in different kinds of tasks?

### Notes Section

#### 1. Essence

![Four stages show an invented wish of 150 newton metres soon and 110 newton metres now. The losses add 30. The slow path gets 180 for the air, the fast path 140 for the fuel](assets/02_coordinators_and_torque_path-demand-to-set-points.svg)

*One demand becomes two set points. All values are invented and are calculated in part 3.*

A **coordinator** is a component that receives several demands for the same thing and gives out one result.
The driver, the gearbox and the idle controller all want something from one engine. Only one value can
be used. So the decision needs one place and one owner.

**Torque** is the common language. A gearbox function does not know how much fuel gives 150 Nm, and it does not have to.
It asks for torque. The conversion to fuel happens once, near the end of the chain.

One demand then becomes two values, because air and fuel react at different speeds:

- The **lead value** (slow path) says which torque will be needed soon. It prepares the air.
- The **set value** (fast path) says which torque the next combustion must give. It decides the fuel.

AUTOSAR uses the words *slow* and *fast* for such requests and explains them with the gasoline engine, where
the throttle is slow and the ignition is fast (EXP_AIPowertrain 3.3). For conventional diesel engines it calls only the fast
requests relevant, but says that future ones could use both. The general terms are in
[Automotive Concepts](../../../../02_Automotive_Concepts/README.md).

#### 2. In the Reference Package

##### The chain as a map

```mermaid
flowchart LR
  D["Demands<br/>vehicle functions"] --> C["NeoCoETS_TrqCalc<br/>to inner torque"]
  L["Limits<br/>source chosen<br/>by the project"] --> PL
  L --> PS
  C --> PL["NeoPthLead_TrqCalc<br/>slow path"]
  C --> PS["NeoPthSet_TrqCalc<br/>fast path"]
  PL --> A["Air and boost<br/>functions"]
  PL --> QL["NeoTME<br/>lead quantity"]
  QL --> Q
  PS --> QS["NeoTME<br/>set quantity"]
  QS --> Q["NeoInjCtl_qCo<br/>final quantity"]
  Q --> A
  Q --> I["Injection<br/>functions"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef lim fill:#fff3b0,color:#3d3510
  class D,C,PL,PS,A,QL,QS,Q,I app
  class L lim
```
*The path from the demand to air and fuel. The engine state from `NeoCoEng` influences many of these blocks and is left out here.*

| Step | Package | What happens |
|---|---|---|
| 1. Demand | Vehicle functions | They ask for a torque at the crankshaft: one value for the slow and one for the fast path. A project chooses where these functions run |
| 2. Limits | `NeoEngDem` and other sources | Say what the engine is allowed to give, for example to protect parts or to avoid smoke |
| 3. Coordination | `NeoTCE` | Adds the losses to both values and the share of the idle controller to the fast one, then applies limits in both paths |
| 4. Conversion | `NeoTME` | Turns torque into a fuel quantity with a model of the engine |
| 5. Quantity | `NeoInjSys` | `NeoInjCtl_qCo` publishes the final set quantity for the injection and the lead quantity for the air side |
| 6. Feedback | `NeoTME` | Calculates the actual torque back from the quantity, for the vehicle functions |

Next to the chain stand two packages that say *when* and *how*, not *how much*:

- `NeoCoEng` owns the engine state and the operating mode. 71 other components read the state
  from `NeoCoEng_StEng`.
- `NeoEngStrt` gives the torque for the start, because during a start the driver demand is not yet meaningful.

The details of each step belong to [Engine Coordination](../../06_Engine-Coordination/README.md).

##### Who listens to which path?
The import lists of the components confirm the idea of two paths:

- The results of `NeoPthLead_TrqCalc` are read by only 9 other components. Among them are components of the boost control
  and of the air sensors.
- The **lead quantity** goes from `NeoTME` to `NeoInjCtl_qCo` only. The air side reads it there, for example the air
  model `NeoAirMod`.
- The **set torque** of `NeoPthSet_TrqCalc` is read by 45 other components. 24 of them are in the fuel system. Many of the others
  do not control torque. They use the value as a measure of the engine load.

##### One path, several tasks
The steps do not run one after the other in one task. The generated task files show two kinds:

- The conversion to inner torque and the lead path run in **periodic tasks**.
- The set path and the conversion to fuel run mainly in **engine-synchronous tasks**. The crankshaft position starts
  them, not a clock.

This follows from physics. The fuel for the next injection must be ready at a certain crank angle, so
the set path ends in an engine-synchronous task. Air is slow, so a fixed time is good enough for the lead path.

The price is that values cross tasks, and on a multicore controller also cores. A reader can get a value that is one cycle
old. The message copies described in
[Message-based data exchange](../../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md) keep each
value consistent, but they do not make it newer.

##### Coordinators repeat
The pattern is not limited to torque. In the domains 11 component folders in 8 packages end with `_Co`. Look for the same three parts
in each of them: a list of demands, a rule that selects, and one output with one owner. The selection rule is mostly a
minimum, a maximum or a priority. AUTOSAR shows such a chain for driver and chassis requests, and says that it is only
an example (6.3.5).

#### 3. Worked Example
All numbers are invented. The engine model is reduced to one factor: 5 Nm for each milligram of fuel per
combustion.

**Step 1: the demand.** The driver has just pressed the pedal. The vehicle functions want 150 Nm at the crankshaft soon. They
shape the fast value so that the car does not jerk. At this moment it has reached 110 Nm.

**Step 2: to inner torque, with limits.** Friction and pumping cost 30 Nm. The idle controller adds nothing here,
because the pedal is pressed. The limit is 240 Nm, so it changes nothing.

- Lead: min(150 + 30, 240) = **180 Nm** inner torque
- Set: min(110 + 30, 240) = **140 Nm** inner torque

**Step 3: to fuel.**

- Lead quantity: 180 / 5 = **36 mg**
- Set quantity: 140 / 5 = **28 mg**

**Step 4: to air.** One milligram of fuel needs 14.5 mg of air for a complete combustion. The invented engine should run with
1.3 times this amount.

- Air set point from the lead quantity: 36 × 14.5 × 1.3 = **678.6 mg** per combustion
- Air that the present quantity needs: 28 × 14.5 × 1.3 = **527.8 mg** per combustion

The air set point is about 29 % above the present need. The turbocharger gets time to speed up. When the
set path reaches 180 Nm, the air should be there already.

**What if the air is late?** Suppose the set path reaches 180 Nm, but only 600 mg of air have arrived, and at least 1.1 times the air is required. Then the largest
allowed quantity is 600 / (14.5 × 1.1) = 37.6 mg. The wanted 36 mg are allowed. With 550 mg of air the limit would be
34.5 mg, and the coordinator would reduce the fuel. This is the idea of a smoke limit.

#### 4. Elsewhere

| Question | Torque structure | Direct pedal-to-fuel map | Vehicle motion control in an electric car |
|---|---|---|---|
| Common quantity | Torque | Fuel quantity | Torque |
| New demand | One more input at a coordinator | Changes in the map and in special cases | One more input at a coordinator |
| Two paths needed | Yes, air is slow | No, the air simply follows | No, the motor reacts at once |
| Fits | Engine with many demands | Small, simple engine | Electric drive |

An electric drive keeps the coordinator but loses the lead path. This shows that coordination comes from
the number of demands, while the two paths come from the slow air.

**Related**
- General: [Automotive Concepts](../../../../02_Automotive_Concepts/README.md)
- Specific: [Engine Coordination](../../06_Engine-Coordination/README.md) · [Air System](../../02_Air-System/README.md) · [Fuel and Injection](../../03_Fuel-and-Injection/README.md) · [Engine-synchronous tasks](../../../09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md)
- This topic: [Domain structure](01_domain_structure.md) · [Application supervisor](04_application_supervisor.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
