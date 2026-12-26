---
id: ar-rte-n-05-bsw-scheduler
title: BSW scheduler
kind: concept
packages: [Rte, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.1, 4.1.4, 4.1.5, 4.1.12" }
    - { release: R19-11, document: SWS_RTE, section: "4.1.8, 4.2.2.10, 4.2.6.5, 4.6.1.1, 4.6.1.2, 4.6.1.4, 4.6.1.5, 6.3.1, 6.3.2, 6.5.1, 6.5.2, 8.10.2.2" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.6.1, 7.1.12" }
  code:
    - { package: configuration_output, path: "_neoout/NvM_Cfg_BSWMD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Rte_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/SchM_NvM.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: ["NeoTask_<task>.c"] }
status: reviewed
---

# Cornell Notes

## Topic: BSW scheduler

### Cue Column
- What gives a module another chance to advance a job?
- How does a BSW event reach the OS task that runs it?
- Which work can continue after `Rte_Stop`?
- What determines how an exclusive area is protected?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph BSW["Basic software module description"]
    E["BSW event"] -->|starts| S["Schedulable entity"]
    S -->|implements| F["Main function entry"]
  end
  subgraph CFG["ECU configuration"]
    M["BSW event mapping"] -->|RteBswMappedToTaskRef| T["OS task"]
  end
  M -->|RteBswEventRef| E
  T -.->|generated call| F
  H["Module interlink header"] -->|declares| F
  classDef svc fill:#e6d9ff
  classDef rte fill:#ffe4b3
  classDef os fill:#e0e0e0
  class E,S,F svc
  class H,M rte
  class T os
```
*Trace the event to find the work, the mapping to find its caller and the header to check the declaration. This example uses a task for dispatch.*

A driver accepts a job and returns to its caller. The job still has several steps left. Who will give the
driver another opportunity to advance it? One option is to expose a main processing function that the
**Basic Software Scheduler** (SchM) arranges to call.

SchM connects the scheduling needs of basic software (BSW) modules to the execution contexts available on
an ECU. The OS schedules tasks. The RTE generator constructs the task bodies that call the relevant
functions. A task may contain BSW work, application work or a mixture of both. The requirement for
interleaving them, `SRS_Rte_00219`, allows the integrator to place related work in one sequence.

##### Identify what can run

Follow a module description from its internal behavior out to the interface. A `BswSchedulableEntity`
represents work that SchM can schedule. Its implemented entry identifies a `BswModuleEntry`, the callable
operation. A `BswEvent` specifies a reason to run the entity. One module can expose several such
entities. A client can submit a job through a service API while a different function advances it. In a
partitioned ECU, `SRS_Rte_00241` addresses routing a service call to a local or remote partition. The
scheduled worker still needs its own activation and mapping.

| Activation | What to check |
|---|---|
| Timing event | Recurrence and configured activation offset |
| Background event | Which background execution strategy the integrator chose |
| External trigger | Which source provides the trigger |
| Mode switch | Which transition or mode entry makes the work eligible |

A background event is easy to misread. It specifies recurring work without a fixed period of its own. A
generator can use a real background task at the lowest priority on its core or arrange a regular
recurrence selected by the integrator. A trace showing regular calls under light load cannot distinguish
those choices. Check the configuration before relying on a fixed service interval.

##### Locate the caller

For a task-based call, find the `RteBswEventToTaskMapping` whose `RteBswEventRef` points to the event. In
that mapping, follow `RteBswMappedToTaskRef` and look at `RteBswPositionInTask`. The position lets the
generator order work within the task. As in the application case, an event may require an eligibility
check before the entity actually runs.

The event is the starting point for this lookup. Several events can activate the same entity. Finding one
caller establishes one execution path. To assess concurrent access to module state, inspect the other
activations and the APIs that can touch the same state.

##### Separate the scheduler and application lifetimes

The ECU state manager initializes SchM before BSW scheduling is needed. The scheduler can therefore serve
basic software before the application RTE is ready. This matters when an OS task hosts both kinds of
work.

```mermaid
sequenceDiagram
  participant E as ECU state manager
  participant S as SchM
  participant R as Application RTE
  E->>S: SchM_Init
  Note over S,R: BSW background activation can begin
  E->>R: Rte_Start
  Note over S,R: Both kinds of work can run
  E->>R: Rte_Stop
  Note over S,R: BSW scheduling can continue
  E->>S: SchM_Deinit
```
*The diagram shows the lifetime boundaries on one core. Other initialization and timing steps are omitted.*

`SchM_Init` starts activation for BSW background events. For timing events, check the timing start step,
`SchM_StartTiming`. A shared task must keep application runnables from starting prematurely. During
shutdown, `Rte_Stop` prevents new runnable activations on that core while BSW scheduling can continue
until `SchM_Deinit`. Stopping new activations and aborting an already executing task are different
actions.

##### Check the module interface

The module interlink header exposes the scheduler API for the module. Its companion types header provides
associated type information. A BSW implementation using the scheduler API or implementing schedulable
entities includes the interlink header. A function declaration establishes how to compile a call. The
event and mapping establish where to look for one.

SchM also supports **exclusive areas** for protecting shared module state. For explicit protection, pair
the area's `SchM_Enter` and `SchM_Exit` operations around the relevant accesses. Check every return path
and the other users of that area. Recursive entry into the same area is prohibited. The mechanism can
depend on integration decisions, such as using an OS resource or blocking interrupts. The API name alone
leaves that choice open.

#### 2. In the Reference Package

For the nonvolatile memory manager in the reference package, `NvM_Cfg_BSWMD.arxml` connects the
background event `EV_MainFunction` to `SE_MainFunction`. Its implemented entry is `NvM_MainFunction`. The
RTE configuration maps the event to an OS task. Compare the declaration in `SchM_NvM.h` with the
call in that task's generated C file. This trace gives the caller without assigning a period to the
background event.

#### 3. Worked Example

Suppose a module advances one pending job by exactly one step per eligible call. A job that needs three
steps arrives just after the call at 0 ms. With eligible calls at 5, 10 and 15 ms, it completes at the
third call, ignoring execution time. Now let a mode disable the 10 ms call. If the remaining calls occur
at 5, 15 and 20 ms, completion shifts to 20 ms. Count actual service opportunities when estimating
latency.

#### 4. Elsewhere

A simple polling loop could call the same worker after each pass through the application. Review its
worst gap between calls just as you would for a scheduled entity. The main difference is where the
evidence lives. In a polling loop, inspect the loop body and its blocking operations. In AUTOSAR, begin
with the event, mapping and generated caller.

**Related**
- [04 · Task mapping of runnables](04_task_mapping_of_runnables.md)
- [06 · Multicore RTE and IOC](06_multicore_rte_and_ioc.md)
- [Reference package · BSW scheduler headers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/12_bsw_scheduler_headers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
