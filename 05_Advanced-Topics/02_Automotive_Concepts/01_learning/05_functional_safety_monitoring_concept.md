---
id: automotive-concepts-n-05-functional-safety-monitoring-concept
title: Functional safety and the monitoring concept
kind: concept
packages: [NeoMo, NeoSftyHw, NeoWdgS, NeoWdgSApl]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "2, 2.1, 3.4, 3.7.2" }
    - { release: R19-11, document: EXP_AIPowertrain, section: "6.2" }
  code:
    - { package: NeoMo, path: "NeoMo" }
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: NeoWdgS, path: "NeoWdgS" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl" }
status: reviewed
---

# Cornell Notes

## Topic: Functional safety and the monitoring concept

### Cue Column
- What is the main hazard of an engine controller?
- What do severity, exposure and controllability say, and what comes out of them?
- Which question does each of the three levels ask?
- Why is a tolerance needed between permissible and actual torque?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  IN["Pedal and other<br/>sensors"] --> L1["Level 1<br/>function"]
  IN --> L2["Level 2<br/>function monitoring"]
  L1 --> OUT["Power stages<br/>of the injectors"]
  OUT -->|"what is really<br/>injected"| L2
  L2 -->|"permission"| OUT
  L3["Level 3<br/>controller monitoring"] -->|"checks"| L2
  L3 -->|"permission"| OUT
  L3 <-->|"question and answer"| W["External monitoring<br/>unit"]
  W -->|"permission"| OUT
  classDef app fill:#cfe8ff,color:#152f43
  classDef mon fill:#fff3b0,color:#3d3510
  classDef ctl fill:#d9f2d9,color:#193c2c
  classDef hw fill:#e0e0e0,color:#222222
  class L1 app
  class L2 mon
  class L3 ctl
  class IN,OUT,W hw
```
*Level 1 drives the engine. The others only allow it or take the permission away.*

##### The hazard
An engine that gives too little torque is annoying. An engine that gives **more torque than the driver wants** can push the
vehicle forward without control. The first question of an engine safety concept is therefore: how do we notice
torque that nobody asked for, and how do we stop it in time?

##### Words of ISO 26262
ISO 26262 is the standard for the functional safety of electric and electronic systems in road vehicles. Its part 1
(edition 2018) defines the words. This table only explains them:

| Term | Meaning in simple words |
|---|---|
| Item | The system that is examined, for example the engine control |
| Hazard | Possible source of harm caused by wrong behaviour |
| HARA | Hazard analysis and risk assessment: list the hazards and rate them |
| Severity, exposure, controllability | How bad is the harm? How often is the vehicle in such a situation? Can the driver handle it? |
| ASIL | Automotive safety integrity level, A (lowest) to D (highest). It follows from the three ratings. |
| QM | Quality management is enough, no ASIL |
| Safety goal | Top-level safety requirement, for example "avoid unintended acceleration" |
| Safe state | Operating mode without unreasonable risk |
| Fault → error → failure | The cause → the wrong state inside → the lost function outside |
| Fault-tolerant time interval (FTTI) | Shortest time from the fault to a possible hazardous event, if no safety mechanism reacts |
| Freedom from interference | A part with a low ASIL cannot disturb a part with a higher one |

The ASIL belongs to a safety goal, not to a chip or a file. The parts that fulfil the goal inherit it.

A **random hardware fault** can appear at any time, for example a changed RAM bit. A **systematic fault** is a mistake in
specification or code. It is there from the beginning. A concept must deal with both.

##### Three levels
For engine control, a working group of the industry agreed on the **E-Gas monitoring concept**. AUTOSAR
mentions it and says that it is not part of the AUTOSAR standard (EXP_FunctionalSafetyMeasures 3.7.2). AUTOSAR does not
explain the levels. The table follows the common description of the concept:

| Level | Name | Question | Finds |
|---|---|---|---|
| 1 | Function | What should the output be? | Its own sensor and actuator faults, by normal diagnosis |
| 2 | Function monitoring | Is the output still permissible? | Wrong results of level 1 |
| 3 | Controller monitoring | Can I trust the controller? | Faults of memory, core and program flow |

- **Level 2** calculates which torque the driver's demand permits. From the real injection it also rebuilds the
  **actual torque**. Then it compares both. It uses its own code and a simple model.
- **Level 3** tests the hardware and checks that level 2 really runs, in the right order.
- An **external monitoring unit** asks questions, and the controller must answer correctly and in time. A controller that has
  stopped cannot judge itself. So a second piece of hardware is needed.

All permissions act together: the injectors work only if every one is given.

##### What AUTOSAR contributes
AUTOSAR offers building blocks: memory partitioning, timing monitoring, logical supervision and
end-to-end protection (chapter 2 of the same document). It does not deliver a safety concept or a hazard
analysis (3.4). The document on the powertrain interfaces says the same: the
project must supply the safety concept (EXP_AIPowertrain 6.2).

#### 2. In the Reference Package

| Role | Package |
|---|---|
| Level 1 | The application packages for torque, fuel and air |
| Level 2 | `NeoMo` |
| Level 3 | `NeoSftyHw` |
| Task supervision beside the levels | `NeoWdgS`, `NeoWdgSApl` |

The separation is visible in the folders: the monitoring functions are not mixed with the functions they
check. The topic [Safety](../../03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)
describes the structure of these packages.

> [!NOTE]
> This repository is public. Real limits, times and reactions of the package are left out on purpose.

#### 3. Worked Example

The invented engine of [note 01](01_engine_control_basics.md): 4 Nm per mg, and an injector that delivers 50 mg per ms.
The driver's demand means 160 Nm of inner torque. **All values are invented.**

| Step | Healthy | With a fault in level 1 |
|---|---|---|
| Energising time that is really used | 0.8 ms | 1.2 ms |
| Level 2: fuel from this time | 40 mg | 60 mg |
| Level 2: actual torque | 160 Nm | 240 Nm |
| Level 2: permissible torque | 160 + 30 = 190 Nm | 190 Nm |
| Result | 160 ≤ 190, permission stays | 240 > 190, not plausible |

1. The 30 Nm are a **tolerance**. The two models never agree exactly. With no tolerance, a healthy engine would be stopped.
   With 100 Nm the limit would be 260 Nm, and this fault would stay hidden.
2. Level 2 waits a short time, so that one disturbed sample does not stop the engine. This **debouncing** costs time.
3. The times must fit. Suppose the FTTI is 300 ms. Detection with debouncing takes 120 ms, and the reaction 60 ms. The sum is
   180 ms, so 120 ms are left as a reserve.

Now assume another fault: level 2 is no longer called, because a scheduling table is damaged. Level 2 cannot
report its own absence. Level 3 misses the step in the program flow and withdraws the permission.

The invented reaction is to stop the fuel. For an engine this is usually a simple safe state. For a steering
system "off" would be dangerous, so it needs another concept.

#### 4. Elsewhere

| Approach | Idea |
|---|---|
| Lockstep cores | Two cores run the same code and hardware compares them. This finds random core faults, but not a mistake in the code. |
| Two controllers | The second one calculates and compares. It costs more hardware. |
| Fail-operational design | The function continues after a fault, for example in steering |
| Electric drive | The same torque comparison, with phase currents in place of injection times |

**Related**
- [02 · Torque structure](02_torque_structure.md)
- [Watchdog stack](../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md) and [End-to-end protection](../../../02_Software/19_AUTOSAR/15_End-to-End-Protection/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
