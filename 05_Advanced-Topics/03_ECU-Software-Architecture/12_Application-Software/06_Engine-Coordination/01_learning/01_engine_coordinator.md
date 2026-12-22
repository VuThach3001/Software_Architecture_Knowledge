---
id: ecu-asw-engine-coordination-n-01-engine-coordinator
title: Engine coordinator
kind: concept
packages: [NeoCoEng, NeoEngStrt, NeoPwrTrn, NeoTME]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.3.2" }
  code:
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StEng/neocoeng_steng.c" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StAdpr" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEOM_Trans/neocoeom_trans.c" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEOM_Co/neocoeom_co.c" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEOM_SwtTSync/neocoeom_swttsync.c" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEOM_SwtNSync/neocoeom_swtnsync.c" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEOM_Lib" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoCoPOM_OpMode" }
status: draft
---

# Cornell Notes

## Topic: Engine coordinator

### Cue Column
- Which question does the engine state answer, and which one the operating mode?
- Which inputs move the engine state machine?
- Why do two engine state signals exist side by side?
- How do other functions change smoothly from one operating mode to the next?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> Standby
    Standby --> Ready
    Ready --> Starting: start detected
    Starting --> Running: end of start
    Running --> AutoStopping: automatic stop
    AutoStopping --> Starting: restart
    Running --> Stopping: stop
    Stopping --> Finish
```
*The engine state follows the life of the engine from key-on to key-off. The figure is simplified and shows only the normal way through the states.*

Many functions need the same two facts before they can work:

| Question | Answered by | Example of use |
|---|---|---|
| Is the engine standing, starting, running or stopping? | **Engine state** | The torque path uses a start torque while the engine is starting. |
| In which way does the running engine burn its fuel? | **Operating mode** | The torque model selects the map that belongs to the mode. |

If every function answered these questions alone, two functions could disagree for a moment. A
**coordinator** decides once and publishes the result.

AUTOSAR describes the same split in its example architecture. Management of the engine modes
(overall mode, start and stop modes, combustion modes) belongs to the combustion engine
(`EXP_AIPowertrain` 5.3.2). Start and stop management of the whole powertrain belongs to the
powertrain coordinator above it (5.1). For the general terms see
[Automotive Concepts](../../../../02_Automotive_Concepts/README.md).

#### 2. In the Reference Package

`NeoCoEng` has 24 component folders (counted on disk, two of them hold only shared headers). Most
belong to one of two groups:

| Group | Prefix | Task |
|---|---|---|
| Engine state | `NeoCoEng_...` | State machine, start and stop demands and enables |
| Operating mode | `NeoCoEOM_...` | Collect mode demands, decide, switch, blend |

##### The engine state machine

`NeoCoEng_StEng` holds the engine state machine and runs in the 10 ms task. The inputs come from four
directions:

1. **System control** gives the phase of the ECU: before, during or after driving.
2. **`NeoEpm`** gives the engine speed and tells whether the engine stands.
3. **`NeoEngStrt`** reports the two events "start detected" and "end of start" (note 05).
4. **`NeoCoPOM_OpMode`** in `NeoPwrTrn` passes the start and stop request of the powertrain.

The component does more than publish a state. It keeps a **time per state**, and also sums over
related states, for example the total time in ready and starting. Functions can ask "how long has the
engine been running?" without an own timer. It also stores a reason when the engine stalls. While
the engine is still turning down, it asks system control to stay awake.

##### Two state signals

A second component, `NeoCoEng_StAdpr`, maps the state to an older and coarser state signal. An
engine in automatic stop still counts as "running" there. Both signals are in wide use: the
generated cross reference lists more than 100 reading processes for each. The adapter lets old
functions stay unchanged while new ones use the finer state. When you read a component, check first
which of the two signals it uses.

##### The operating mode chain

```mermaid
flowchart LR
    D["Demands of<br/>other functions"] --> T["NeoCoEOM_Trans<br/>collect"]
    T --> C["NeoCoEOM_Co<br/>decide"]
    C --> S["Switch and<br/>update the ramp"]
    S --> R["Present mode,<br/>next mode, ramp factor"]
    R --> F["Injection, air,<br/>torque model"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class D,T,C,S,R,F app
```
*Demands go in on the left. Every consumer sees the same present mode, next mode and ramp factor.*

- `NeoCoEOM_Trans` collects the demands. Each demand carries a wish for a mode and a ramp time. The
  list of demanders is configuration, held in `NeoConf/NeoCoEng`, so a project can change it without
  touching the coordinator code.
- `NeoCoEOM_Co` selects one demand. The modes, their order and their conditions are project data and
  are left out here.
- The switch has two parts. `NeoCoEOM_SwtTSync` carries out the change of the mode in the 20 ms task.
  `NeoCoEOM_SwtNSync` updates the ramp factor in the engine-synchronous tasks. An **engine-synchronous**
  task is started by the crankshaft position and not by a clock, so the ramp moves in step with the injections.
- `NeoCoEOM_Lib` is a small library. Consumers call it to compare modes and to blend values.

##### Blending instead of jumping

A new mode often needs other set points. A hard jump would be felt as a torque step. The coordinator
therefore publishes a **ramp factor** that runs from 0 to 1 during the change. A consumer calculates
its value for the present and for the next mode and blends the two:

`value = present + factor × (next − present)`

All consumers start from the same factor, so air, fuel and torque model change together. A consumer can
still shape the factor with a curve of its own.

#### 3. Worked Example

The numbers are invented. The engine holds 140 Nm from the main injection. The present mode needs
35 mg of fuel for it, the next mode needs 39 mg. The ramp time is 400 ms.

| Time after the start of the change | Factor | Calculation | Fuel |
|---|---|---|---|
| 0 ms | 0.00 | 35 + 0.00 × 4 | 35 mg |
| 100 ms | 0.25 | 35 + 0.25 × 4 | 36 mg |
| 300 ms | 0.75 | 35 + 0.75 × 4 | 38 mg |
| 400 ms | 1.00 | 35 + 1.00 × 4 | 39 mg |

The torque stays at 140 Nm during the whole change, because both values are correct for the same torque.
Only the way to reach it changes. The engine state stays "running" all the time. State and mode are
independent answers. Notes 02 to 04 follow one torque request through the running engine.

#### 4. Elsewhere

A smaller engine controller can use one flat state variable that mixes both questions, for example
"starting", "idle", "part load", "overrun". That is easy to read, but each new combustion mode
multiplies the number of states. In a pure AUTOSAR design, the states could be mode declaration
groups, and the RTE would start runnables on a mode switch. In the reference package the state is an ordinary signal that
each consumer reads and compares.

**Related**
- [02 · Engine demand](02_engine_demand.md)
- [04 · Torque model](04_torque_model.md)
- [05 · Engine start](05_engine_start.md)
- [Application architecture](../../01_Application-Architecture/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
