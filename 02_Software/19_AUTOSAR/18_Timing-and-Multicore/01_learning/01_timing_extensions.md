---
id: ar-timing-and-multicore-n-01-timing-extensions
title: Timing extensions
kind: concept
packages: [NeoCanStack, configuration_output, NeoDELib, Rte]
sources:
  spec:
    - { release: R19-11, document: TPS_TimingExtensions, section: "2, 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 4.1, 4.6, 5, 5.6.1, 6, 6.1, 6.2, 7, 7.1, 7.1.1, 7.2, 7.3, 7.4, 7.5, 7.6, 7.7, 7.8, 8.2.1, 8.2.2, 8.2.3.1" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EOC.arxml", symbols: [BSW-MODULE-TIMING, EXECUTION-ORDER-CONSTRAINT] }
    - { package: configuration_output, path: "_neoout/Com_EOC.arxml", symbols: [Com_BswModuleTiming, EOC_T_xxms] }
    - { package: NeoDELib, path: "NeoDELib", symbols: [ECU-TIMING] }
    - { package: Rte, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: [NeoTask_C2_Q1_10ms] }
status: draft
---

# Cornell Notes

## Topic: Timing extensions

### Cue Column
- What are the three building blocks of the AUTOSAR timing extensions?
- Which five (six) timing views exist, and which model element does each one hang on?
- What is the difference between a *reaction* and an *age* latency constraint?
- When is an `AgeConstraint` used instead of an event chain with a latency constraint?
- What does "net" versus "gross" execution time mean, and where is response time?
- What does Logical Execution Time fix, and for which kind of communication?
- How can an engine ECU express a constraint in crank angle instead of seconds?
- Which constraint type does the reference package actually use?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph V["Timing views and where they are attached"]
        VFB["VfbTiming"] --> SWT["SwComponentType"]
        SWC["SwcTiming"] --> IB["SwcInternalBehavior"]
        SYS["SystemTiming"] --> SY["System"]
        BMT["BswModuleTiming"] --> BIB["BswInternalBehavior"]
        BCO["BswCompositionTiming"] --> BI["one or more BswImplementations"]
        ECU["EcuTiming"] --> EVC["EcucValueCollection"]
    end
    classDef app fill:#cfe8ff,stroke:#333
    classDef bsw fill:#e6d9ff,stroke:#333
    classDef sys fill:#ffe4b3,stroke:#333
    class VFB,SWT,SWC,IB app
    class BMT,BIB,BCO,BI bsw
    class SYS,SY,ECU,EVC sys
```
*Every timing view is a container for timing descriptions and constraints, scoped by the model element it points to: blue for components, purple for basic software, orange for system and ECU.*

The AUTOSAR timing extensions (TIMEX) add *time* to models that otherwise only say *what*
is connected. They have two purposes (TPS_TimingExtensions chapter 2): state timing
**requirements** that guide the design, and give enough timing **information** to analyse and
validate a finished system. A timing view keeps the two apart: it aggregates constraints in the
role of a requirement or of a guarantee (Table 2.1).

Three building blocks carry everything (chapter 2, 4.1):

- **Events** (`TimingDescriptionEvent`, chapter 5) name an observable point: a port is read or
  written, a runnable or BSW entity is activated, starts or ends, a frame is sent. The event
  classes carry a `TD` prefix so they are not confused with RTE or BSW events: `TDEventVfb`,
  `TDEventSwc`, `TDEventCom`, `TDEventBsw`, `TDEventBswInternalBehavior` and `TDEventComplex`.
- **Event chains** (`TimingDescriptionEventChain`, chapter 6) link a *stimulus* to a *response*
  and can be split into segments, top-down or bottom-up (6.1). The patterns are sequence, fork,
  join, alternative and cycle (6.2).
- **Constraints** (chapter 7) put numbers on events, chains or executable entities.

The views follow the methodology (3.1–3.6). `VfbTiming` treats components as black boxes;
`SwcTiming` sees the runnables inside one component; `SystemTiming` adds the deployment, so
chains can name signals, I-PDUs and frames; `BswModuleTiming` covers one module's entities and
`BswCompositionTiming` several implementations, for example a module deployed onto different
cores (3.5.2); `EcuTiming` sees the whole configured ECU and may use every event type (3.6).

| Constraint (chapter 7) | Applies to | Says |
|---|---|---|
| Event triggering: periodic, sporadic, burst, concrete or arbitrary pattern (7.1) | an event | how often it occurs; periodic = period, jitter, minimum inter-arrival time (7.1.1) |
| Latency (7.2) | an event chain | minimum, nominal, maximum delay from stimulus to response |
| Age (7.3) | a received data event | how old the data may be when it arrives, sender unknown |
| Synchronization (7.4) | events or event chains | occurrences must fall within a tolerance to count as simultaneous |
| Synchronization point (7.5) | groups of executable entities | one group finishes before the other group starts |
| Offset (7.6) | two events | minimum and maximum distance from source to target |
| Execution order (7.7) | executable entities or their events | the order in which they run: ordinary, hierarchical or repetitive |
| Execution time (7.8) | one executable entity | minimum or maximum *net* or *gross* time |

**Reaction versus age.** Periodic producers and consumers at different rates lose or duplicate
samples (7.2). A latency constraint therefore has a type. *Reaction* measures from a stimulus to
its *first* response: a button press until the lamp lights. *Age* measures from the *latest*
stimulus that still influenced a response: how fresh the sensor value behind an actuator output
is, which is what control loops care about. When the sender is not yet known, an
`AgeConstraint` on the receiving data event states the same need and is refined into a chain
later (7.3).

**Execution time is not response time.** Net time excludes interruptions and external calls,
gross time includes the calls but still no interruptions (Table 7.24). Response time — with
preemption — is expressed as an event chain from start to end of the entity with a latency
constraint (7.8).

**Logical Execution Time** (4.6) separates when a program reads and writes from when it
computes: inputs are read at the release point, outputs written at the terminate point, even if
the code finished earlier. The output time then no longer depends on load. It applies only to
implicit sender-receiver communication (constr_4558). LET goes back to the Giotto language
(Henzinger, Horowitz and Kirsch, 2001; to verify).

> [!NOTE]
> Engine software thinks in crank angle. Occurrence expressions of a complex event may use a
> function that returns the crankshaft angle, in degrees, since an event last occurred (5.6.1),
> and the standard's own application example is an engine control system (8.2).

#### 2. In the Reference Package

```mermaid
flowchart TB
    PK["46 EOC files in package folders"] --> CP["configuration process"]
    CP --> OUT["91 EOC files written to _neoout"]
    PK --> V["26 BswModuleTiming, 8 SwcTiming, 93 EcuTiming"]
    OUT --> V
    V --> C["495 execution-order constraints, no other constraint type"]
    C -.->|"consumer: to verify"| T["order of calls in generated task bodies"]
    classDef bsw fill:#e6d9ff,stroke:#333
    classDef rte fill:#ffe4b3,stroke:#333
    class PK,CP,OUT,V,C bsw
    class T rte
```
*The reference package uses exactly one part of TIMEX: execution order. Deadlines and latencies live elsewhere.*

- 137 files end in `_EOC.arxml`: 46 in package folders and 91 written to `_neoout` by the
  configuration process (the BSW generation log `_neolog/bsw/oaw.log` names templates such as
  `Com_EOC_arxml`). 127 hold one timing view each; 10 generated ones are empty shells.
- Views: 26 `BswModuleTiming` (for example `NeoCanStack/CanIf/CanIf_EOC.arxml`, one constraint on
  CanIf's init entity), 8 `SwcTiming` (four adapter components under `NeoConf/ConfAr`, two in
  `NeoESC`, two in `NeoFieDataMngt`) and 93 `EcuTiming` (23 in the device-encapsulation library `NeoDELib`, 66 generated into
  `_neoout`, the rest in `NeoSysB` and `NeoOs`).
- 126 of the 127 views hold the 495 `EXECUTION-ORDER-CONSTRAINT`s (one view in `NeoSentStack` is
  empty). No ARXML file in the package uses a latency, age, synchronization, offset,
  execution-time or event-triggering constraint. Of the 180 constraints that state `IS-EVENT`,
  128 order *events* and 52 *executable entities*. 47 files put variation points on constraints,
  conditions on system constants: 39 files bind them at pre-compile time, 9 at code-generation
  time (one file uses both).
- `_neoout/Com_EOC.arxml` orders three receive main functions before three transmit main functions,
  one pair per bus. The generated task bodies place the pairs in different tasks (a 10 ms task on
  core 2, a 5 ms task on core 5, and for FlexRay two separate job tasks on core 2); inside
  `NeoTask_C2_Q1_10ms` the receive call does come before the transmit call. Which tool reads the
  EOC files is not visible in the build lists (to verify).
- Deadlines are checked at run time by measurement instead:
  [Runtime and stack measurement](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md).
  Where the EOC files sit among the package's ARXML kinds:
  [ARXML kinds in the package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/01_arxml_kinds_in_the_package.md).

#### 3. Worked Example
Requirement 1 of the standard's engine example (8.2.2): when the accelerator pedal moves, the
throttle must be actuated within 30 ms. The standard models it in the VFB view (8.2.3.1): the
stimulus is a `TDEventVfb` for data *received* on the pedal sensor component's input port, the
response one for data *sent* on the throttle actuator component's output port, so the sensor
and actuator components are inside the chain. An event chain links them, split into segments
along the path (pedal sensor, voter, throttle controller, actuator and the links between them),
and a `LatencyTimingConstraint` of type *reaction* bounds it: maximum 30 ms (the listing also
sets a minimum of 28 ms).

Now check a design with illustrative numbers: pedal read in a 5 ms task (response time 1 ms),
voter and controller in a 10 ms task on another core (3 ms), actuator output in a 5 ms task
(1 ms). With unsynchronised periodic tasks each stage may just miss the new value, so a common
upper bound is the sum of period plus response time per stage (Davare et al., 2007; to verify):
(5 + 1) + (10 + 3) + (5 + 1) = 25 ms. The chain meets 30 ms with 5 ms margin, before adding the
cross-core copy. With LET intervals equal to the periods the latency would instead be fixed.

#### 4. Elsewhere

| Need | AUTOSAR Classic (TIMEX) | FreeRTOS or Zephyr project | Linux |
|---|---|---|---|
| State a deadline | latency constraint on an event chain | requirement text and tests | `SCHED_DEADLINE` runtime, deadline, period per thread |
| Fix an order | execution-order constraint | call order in the task's code | call order in code |
| Observe timing | tracing tools, for example GLIWA T1 in the reference package | Tracealyzer, SEGGER SystemView | `ftrace`, `perf`, `cyclictest` |
| Load-independent I/O time | LET interval (4.6) | not built in | not built in |

The difference is where timing lives: TIMEX puts it in the model, next to the ports and
runnables it constrains, so tools can check it before the code exists. Most RTOS projects keep
timing in documents and measure it afterwards — which is also, in practice, what the reference
package does for deadlines.

**Related**
- [02 OS applications and partitions](02_os_applications_and_partitions.md) ·
  [03 BSW distribution on multicore](03_bsw_distribution_on_multicore.md)
- [BSW module description template](../../02_Methodology-and-Templates/01_learning/05_bsw_module_description_template.md)
- Reference package: [Processes and rasters](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md) ·
  [Engine-synchronous tasks](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
