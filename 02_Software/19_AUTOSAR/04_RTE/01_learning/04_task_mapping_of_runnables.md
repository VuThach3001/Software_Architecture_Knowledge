---
id: ar-rte-n-04-task-mapping-of-runnables
title: Task mapping of runnables
kind: concept
packages: [Rte, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.1, 4.1.3" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6, 4.2.2.8, 8.5.1, 8.5.1.1, 8.5.1.2" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "7.2, 7.2.3, 7.3.2" }
  code:
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Component_SWCD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Rte_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: ["NeoTask_<task>.c"] }
status: reviewed
---

# Cornell Notes

## Topic: Task mapping of runnables

### Cue Column
- How does an event select a runnable and a mapping select its task?
- How often is a 20 ms event due in a 5 ms task?
- What does position in a task tell you about order and timing?
- When can a server run in its caller’s context?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph SW["Component description"]
    E["Timing event · 20 ms"] -->|startOnEvent| R["Runnable · report"]
    R -->|symbol| F["C entry point"]
  end
  subgraph ECU["ECU configuration"]
    M["Mapping for this component instance"] -->|RteMappedToTaskRef| T["OS task · 5 ms"]
    M -->|RtePositionInTask| P["Position 2"]
  end
  M -->|RteEventRef| E
  T -.->|when due| F
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  classDef os fill:#e0e0e0
  class E,R,F app
  class M,P rte
  class T os
```
*A 5 ms task can host a 20 ms runnable. The solid arrows show what to look up, and the dotted arrow represents a call when the runnable is due.*

A task appears in the trace four times. A breakpoint inside one of its runnables fires once. Before
investigating missed deadlines, check how often the runnable was supposed to run.

A **runnable entity** describes a unit of work in a software component. Its `symbol` identifies the C
entry point. An **RTE event** gives a reason to perform that work, such as a recurring timer or the
arrival of data. The event's `startOnEvent` reference identifies the runnable to start. An **OS task**
supplies an execution context for work assigned to it. Several runnables can share that context.

##### Start with the event instance

Imagine a reusable component type called Filter with two instances, Left and Right. Each has the same
periodic behavior in its type description. Looking up the name of the filtering function cannot tell you
which instance appears in a trace. Find the component instance in the ECU configuration first. Within its
`RteSwComponentInstance`, find the `RteEventToTaskMapping` for the event.

| Field | What you learn |
|---|---|
| `RteEventRef` | Which activation of the component you are configuring |
| `RteMappedToTaskRef` | Which OS task supplies the execution context when task mapping is used |
| `RteActivationOffset` | The configured activation offset in seconds |
| `RtePositionInTask` | Where the event belongs in the order for this context |

A runnable can respond to more than one event. For instance, a periodic check and an indication of fresh
data may both lead to the same entry point. Trace each event separately. Conversely, duplicating a
mapping for the **same event instance** to get two task calls is invalid. The generator must reject that
ambiguity under `SWS_Rte_07843`.

The integrator supplies the mapping to an existing OS task. Creating a task in the OS configuration and
generating its body are distinct steps. Giving a timing event a new name cannot create the corresponding
task. The generator uses that decision when constructing the task body, as described in `SRS_Rte_00049`.
If the generated call is in the wrong task, compare the selected instance and event with the inputs to
generation before changing any C source.

##### Check the period

For a timing event, start with the period in the component description. Check whether the instance
supplies its own period through `InstantiationRTEEventProps`. The effective value for this instance
determines the recurrence. Two instances of the same type can therefore require different rates.

When the target task has an `OsTaskPeriod`, the event period must be an integer multiple of it
(`SWS_Rte_CONSTR_09123`). For a task that runs every 5 ms, a 20 ms event fits four task intervals. A 12
ms event fails that check. Rounding the ratio to two intervals silently changes the requested rate. An
integrator could instead choose a suitable task period and reassess the load.

##### Check the order

For periodic work due together, the configured positions put the calls in order. With event-driven work,
a position can tell you when the task **evaluates** whether to run a function. A slot in that sequence
may pass without a call. Positions have no time unit. They do not measure execution costs or set OS
priorities.

When several mappings share a task, use distinct positions across application and BSW entries. A position
in one task gives no ordering guarantee relative to a position in another. If a data producer and its
consumer move to separate tasks, review the synchronization and data visibility assumptions that once
depended on their order.

##### Recognize a direct server call

A synchronous server operation may execute directly in the caller's context when the integration permits
it. The generator still needs to know that the activation was considered. For a directly invoked server,
its mapping omits the task reference and position (`SWS_Rte_06798` and `SWS_Rte_06799`). In that case,
trace the calling API. Searching for another task to host the server would miss the execution path.

#### 2. In the Reference Package

The reference package supplies a useful counterexample to searching by runnable name alone. The generated
wrapper description points from a timing event to `RE_NeoEGRClgLP_Mon_Proc`. The symbol field
gives `NeoEGRClgLP_Mon_Proc`.

In `NeoRteCfgGen_Rte_EcucValues.arxml` the event maps to a task, whose name follows the pattern
`NeoTask_<Core>_<Partition>_<Period>`, and to a position in this task. The
generated task calls the process symbol between its tracing hooks. The period comes from the timing
information. The position only helps locate the call in that task's sequence.

#### 3. Worked Example

Consider two periodic events that share the 5 ms task. Sample is due every 10 ms at position 1. Report is
due every 20 ms at position 2. Assume both are first due at time zero and that nothing disables either
event.

| Nominal task release | Calls due in order |
|---|---|
| 0 ms | Sample, Report |
| 5 ms | Neither |
| 10 ms | Sample |
| 15 ms | Neither |
| 20 ms | Sample, Report |

Over the first four releases, Report runs once. At the fifth release, Sample precedes Report again. The
table predicts which calls are due. To measure when Report starts, account for the actual task start, the
time Sample takes and any interruptions before the second call.

#### 4. Elsewhere

A handwritten cyclic executive might count ticks and call two functions in a fixed sequence. The same
timing review applies. Write down the base interval, each function's recurrence and the order on a shared
tick. AUTOSAR makes those decisions inspectable through the event descriptions, instance mappings and
generated callers.

**Related**
- [01 · RTE role and generation phases](01_rte_role_and_generation_phases.md)
- [05 · BSW scheduler](05_bsw_scheduler.md)
- [Reference package · Processes wrapped as runnables](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
