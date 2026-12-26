---
id: ecu-asw-engine-coordination-n-02-engine-demand
title: Engine demand
kind: concept
packages: [NeoEngDem, NeoSpdCtl, NeoTCE]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.1, 5.3.2, 5.4.1, 6.1" }
  code:
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_SoftShOff/neoengreq_softshoff.c" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_SmkLimCalc/neoengreq_smklimcalc.c" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_TPMod/neoengreq_tpmod.c" }
    - { package: NeoSpdCtl, path: "NeoSpdCtl/NeoLIGov_PGovr/neoligov_pgovr.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoCoETS_TrqCalc/neocoets_trqcalc.c" }
status: reviewed
---

# Cornell Notes

## Topic: Engine demand

### Cue Column
- Who may ask the engine for something?
- What is the difference between a demand and a limit?
- How does the idle governor turn a speed error into a torque?
- Why is a torque at the crankshaft smaller than the torque from combustion?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    D["Driver"] --> S["Demand<br/>how much torque?"]
    G["Gearbox, stability<br/>control"] --> S
    I["Idle governor"] --> S
    P["Component<br/>protection"] --> L["Limit<br/>how much at most?"]
    A["Available air"] --> L
    S --> C["Torque<br/>coordination"]
    L --> C
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class D,G,I,P,A,S,L,C app
```
*Two kinds of input reach the torque coordination: demands say what is wanted, limits say what is allowed.*

Several parties want something from the engine at the same time. If each had its own way to the
injectors, the last writer would win. The common language is **torque**. A **demand** asks for a
torque. A **limit** gives the highest torque that is allowed now.

Two torque terms are needed all the time:

- **Crankshaft torque** is what the engine delivers to the outside. This topic gives all requests
  at the crankshaft. The gearbox often uses the torque at the clutch instead (`EXP_AIPowertrain` 3.4).
- **Inner torque** is what the combustion must produce. It is higher, because the engine first has to
  overcome its own friction, the gas exchange and its pumps. This loss is the **drag loss**, also called
  **engine losses**. AUTOSAR calls the inner torque *indicated torque* (`EXP_AIPowertrain` 3.2).

`inner torque = crankshaft torque + drag loss`

At **idle** nobody asks for torque, but the engine must not stall. The **idle governor** compares the
desired speed with the actual speed and adds torque when the engine is too slow.

In the AUTOSAR example architecture the driver request is a component of its own. It converts the
pedal position into a requested torque (`EXP_AIPowertrain` 5.4.1). AUTOSAR also warns that such a
component is not the same as an ECU (6.1). A project decides which control unit holds it. The torque of the
whole powertrain is coordinated one level above the engine (5.1).

#### 2. In the Reference Package

##### Where the demand comes from

The torque path of the engine does not care who asks. Demands and limits can come from own functions, from
shared software or from another ECU. A project chooses. The interface stays the same: `NeoCoETS_TrqCalc` in
`NeoTCE` takes a crankshaft torque for the fast path and one for the slow path (note 03) and converts both
to inner torque.

##### What NeoEngDem contributes

The name of `NeoEngDem` suggests "all demands", but the wish of the driver is not there. The package holds demands
and limits of the engine itself, for special situations. Three examples:

| Component | Purpose |
|---|---|
| `NeoEngReq_SoftShOff` | Helps to switch the engine off without a jerk |
| `NeoEngReq_SmkLimCalc` | Expresses a smoke-related fuel limit as a torque limit |
| `NeoEngReq_TPMod` | Speed and torque limits for special modes |

The smoke limitation shows how a limit travels between units. Too much fuel for the available air
produces soot. The physical limit is therefore a fuel quantity for the present air. The coordination
compares torques, so somebody has to convert the limit with the torque model (note 04). With an invented
engine that gives 4 Nm per mg, a limit of 50 mg is a limit of 50 × 4 = 200 Nm inner torque.

A signal name can mislead here. The prefix shows which package owns the interface. The code that
writes the value can be somewhere else. When you look for the origin of a signal, search for the
writer in the generated cross reference.

##### The idle governor

`NeoSpdCtl` has the job of the idle governor. Its folder `NeoLIGov_PGovr` holds a governor component. The
textbook form of such a governor has four steps:

1. `error = desired speed − actual speed`
2. The **proportional part** reacts at once: `gain × error`.
3. The **integral part** adds up the error over time. It supplies the torque that is needed all the time.
4. The sum of both is limited between a lower and an upper bound.

Where should the governor torque go? The engine slows down within a few combustions, so the correction must
be fast. It has to act on the **fast** demand, because fuel or ignition can change with the next combustion.
The slow demand should know a torque that is needed for a longer time, so that enough air is there. How a
project divides the correction is a design decision. The topic
[Vehicle and Powertrain](../../07_Vehicle-and-Powertrain/README.md) calculates such a governor step by step.

#### 3. Worked Example

This example continues in notes 03 and 04. All numbers are invented. The drag loss is held at 20 Nm
to keep the calculation simple. In a real engine it changes with speed and temperature.

**Step 1: idle.** Desired speed 800 rpm, actual speed 780 rpm, gain 0.2 Nm per rpm, bounds 0 to 30 Nm. The
integral part has reached 1 Nm. In this example both paths get the governor torque.

- Governor: 0.2 × (800 − 780) + 1 = 5 Nm. This is inside the bounds.
- Demand: 0 Nm from the driver + 5 Nm = 5 Nm at the crankshaft.
- Inner torque: 5 + 20 = **25 Nm** in both paths.

**Step 2: the driver asks for 200 Nm.** The engine now turns at 1,800 rpm.

- Governor: 0.2 × (800 − 1,800) + 1 = −199 Nm. The lower bound cuts this to 0 Nm.
- Both paths: 200 + 0 = 200 Nm at the crankshaft.
- Inner torque: 200 + 20 = **220 Nm** in both paths.

The bounds matter. Without the lower bound, the idle governor would cancel the wish of the driver as
soon as the speed rises above idle.

#### 4. Elsewhere

In a hybrid vehicle an electric machine can hold the idle speed. It changes its torque faster than a
combustion engine and can also brake. The combustion engine then runs at a constant torque, or it stands
still. The governor is the same, only the actuator is different.

Another layout keeps the driver demand in the engine ECU: pedal sensor, driver map, then torque
coordination. That is common when no separate powertrain controller exists.

**Related**
- [01 · Engine coordinator](01_engine_coordinator.md)
- [03 · Torque coordination](03_torque_coordination.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
