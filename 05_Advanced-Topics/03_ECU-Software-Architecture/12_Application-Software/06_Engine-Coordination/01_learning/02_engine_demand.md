---
id: ecu-asw-engine-coordination-n-02-engine-demand
title: Engine demand
kind: concept
packages: [NeoEngDem, NeoSpdCtl, NeoTCE]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.1, 5.3.2, 5.4.1, 6.1" }
  code:
    - { package: NeoEngDem, path: "NeoEngDem/NeoHLSDem_NMaxEng/neohlsdem_nmaxeng.c" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_SoftShOff/neoengreq_softshoff.c" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_SmkLimCalc/neoengreq_smklimcalc.c" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_TPMod/neoengreq_tpmod.c" }
    - { package: NeoSpdCtl, path: "NeoSpdCtl/NeoLIGov_PGovr/neoligov_pgovr.c" }
    - { package: NeoTCE, path: "NeoTCE/NeoCoETS_TrqCalc/neocoets_trqcalc.c" }
status: draft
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

`NeoEngDem` has eight component folders. Its name suggests "all demands", but the folder contents show
mostly limits and special cases:

| Component | Purpose | Task |
|---|---|---|
| `NeoHLSDem_NMaxEng` | Publishes the highest allowed engine speed | 10 ms |
| `NeoEngReq_SoftShOff` | Provides a falling torque ramp, so that an engine can be switched off without a jerk | 20 ms |
| `NeoEngReq_SmkLimCalc` | Converts a smoke-related fuel limit into a torque limit | engine-synchronous |
| `NeoEngReq_TPMod` | Speed and torque limits for special modes | 100 ms |
| two overspeed components | Protection against engine overspeed | – |

The other two folders hold axis points for maps and shared headers.

The smoke limitation shows how a limit travels between units. Too much fuel for the available air
produces soot. A function outside `NeoEngDem` works out the related fuel limit. `NeoEngReq_SmkLimCalc`
uses the functions of the torque model to express it as torque. Mainly injection functions read the
result.

A signal name can mislead here. The prefix shows which package owns the interface. The code that
writes the value can be somewhere else. When you look for the origin of a signal, search for the
writer in the generated cross reference.

##### The idle governor

`NeoLIGov_PGovr` in `NeoSpdCtl` holds the proportional part of the idle governor. The textbook form of such
a governor has three steps:

1. `error = desired speed − actual speed`
2. `torque = gain × error`
3. Limit the torque between a lower and an upper bound.

Desired speed, gain and bounds are inputs, read in the 5 ms task. The calculation itself runs in the
engine-synchronous tasks, so it always uses a fresh speed. `NeoCoETS_TrqCalc` adds the governor torque
to the **fast** demand only. The slow demand does not contain it. A small speed correction can be done with
fuel alone, so the air path does not have to follow it.

#### 3. Worked Example

This example continues in notes 03 and 04. All numbers are invented. The drag loss is held at 20 Nm
to keep the calculation simple. In a real engine it changes with speed and temperature.

**Step 1: idle.** Desired speed 800 rpm, actual speed 780 rpm, gain 0.25 Nm per rpm, bounds 0 to 30 Nm.

- Governor: 0.25 × (800 − 780) = 5 Nm. This is inside the bounds.
- Fast demand: 0 Nm from the driver + 5 Nm = 5 Nm at the crankshaft.
- Inner torque, fast path: 5 + 20 = **25 Nm**. Slow path: 0 + 20 = **20 Nm**.

**Step 2: the driver asks for 200 Nm.** The engine now turns at 1,800 rpm.

- Governor: 0.25 × (800 − 1,800) = −250 Nm. The lower bound cuts this to 0 Nm.
- Both paths: 200 + 0 = 200 Nm at the crankshaft.
- Inner torque: 200 + 20 = **220 Nm** in both paths.

The bounds matter. Without the lower bound, the idle governor would cancel the wish of the driver as
soon as the speed rises above idle.

#### 4. Elsewhere

Many textbooks show an idle governor with an integral part as well. The integral part removes the
remaining speed error, but it needs rules for when to hold or reset it. A purely proportional
governor has no memory. It leaves a small error that another function must correct, for example by
adapting the desired speed or the base torque.

Another layout keeps the driver demand in the engine ECU: pedal sensor, driver map, then torque
coordination. That is common when no separate powertrain controller exists.

**Related**
- [01 · Engine coordinator](01_engine_coordinator.md)
- [03 · Torque coordination](03_torque_coordination.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
