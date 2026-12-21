---
id: ar-software-components-and-vfb-n-09-runnables-and-events
title: Runnables and events
kind: concept
packages: [NeoESC, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "3.8.2" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "7.2, 7.2.1, 7.2.2, 7.2.3, 7.2.4.4, 7.2.5, 7.3, 7.3.2" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.8, 8.5.1" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Component_SWCD.arxml" }
status: draft
---

# Cornell Notes

## Topic: Runnables and events

### Cue Column
- What starts a runnable?
- How does a runnable name lead to a C function?
- What can an event do for a waiting runnable?
- Why might a 10 ms event lead to an entry at 12 ms?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph SW["TemperatureMonitor · internal behavior"]
    E["TimingEvent · every 10 ms"] -->|startOnEvent| R["RunnableEntity · CheckLimit"]
    R -->|symbol| C["C function · CheckTemperature"]
  end
  subgraph ECU["ECU integration"]
    M["Mapping for this instance"] -->|selects| T["MonitorTask"]
  end
  M -->|references| E
  T -.->|generated call| C
  classDef app fill:#cfe8ff,color:#142d46
  classDef rte fill:#ffe4b3,color:#442b00
  classDef os fill:#e0e0e0,color:#222
  class R,C app
  class E,M rte
  class T os
```
*The event tells the RTE which runnable to start. Follow the symbol to find the function and the mapping to find the task that calls it.*

A temperature monitor requests a limit check every 10 ms. Its C function reads a sensor value, compares
it with a threshold and returns. There is no timer in the function and no loop around the comparison.
Where does the repetition come from?

The component describes the calculation and its reason for running in its **internal behavior**. A
`RunnableEntity` represents work that the runtime environment (RTE) can invoke. An `RTEEvent` describes
an occurrence the RTE can respond to. For this monitor, a `TimingEvent` specifies a period of 0.010
seconds and names the runnable that should respond. The integrator can decide which task will execute the
calculation when the component is deployed.

##### Read the model in both directions

Start at the event and follow `startOnEvent` to a runnable. In ARXML the corresponding reference is
`START-ON-EVENT-REF`. Its target ends in the runnable's short name, here `CheckLimit`. Open the target
and inspect `SYMBOL`. In this example the implementation uses `CheckTemperature`. A breakpoint set by
copying the runnable's short name would look for the wrong function.

Now start at the function. Look up its symbol in the component description, locate the runnable and find
**all** events whose start references target it. A periodic monitor could also respond when new data
arrives. In that design, a second call before the next timer tick might be intentional. The event
references tell you which explanations to test against the trace.

| Event | Occurrence to investigate |
|---|---|
| `TimingEvent` | A configured interval elapses |
| `DataReceivedEvent` | The designated data element arrives |
| `OperationInvokedEvent` | A client requests the provided operation |
| `ExternalTriggerOccurredEvent` | A trigger arrives through the specified interface |
| `InitEvent` | The component requires initialization work |

A single component can have several runnables with different jobs. Giving initialization and periodic
evaluation separate entry points makes their activation conditions visible. Alternatively, when several
events activate one runnable, the model can describe activation reasons for code that needs to
distinguish them. Counting calls alone loses that distinction.

##### Starting work and resuming work

Suppose a component has already sent a request and its current invocation needs to wait for a response. A
`WaitPoint` inside the runnable can reference an event as its trigger. The event can let the current
invocation continue. A configured timeout can also end the wait. In a trace, a return from a blocking
operation can therefore occur without a second entry into the runnable.

| Category | Behavior relevant to integration |
|---|---|
| 1A | Finishes in finite time, uses only implicit APIs and has no wait point |
| 1B | Also finishes in finite time without a wait point, and can use explicit APIs or call a server |
| 2 | Has at least one wait point and can suspend work there |

Look at the direction of the reference. For a new start, the event points to the runnable. For a wait,
the wait point identifies the event that can release it. This small difference changes what to measure.
Count function entries to investigate starts. Trace the blocking operation and its return to investigate
whether a wait was resolved.

##### Distinguish recurrence from overlap

The timing event sets the requested recurrence. An instance can override the period, so check the
effective value for the instance under test. The runnable's `minimumStartInterval` sets a lower bound on
spacing between successive starts. It cannot generate a periodic activation by itself.

A separate attribute, `canBeInvokedConcurrently`, controls whether calls of the same runnable for one
instance may overlap. Permission to overlap leaves the implementation responsible for handling concurrent
use of its state. Before allowing it, check what happens if a second invocation touches a partial result
left by the first.

#### 2. In the Reference Package

In the reference package, the `NeoESC_Stack` component description contains 19 runnable declarations. Its
initialization event targets `RE_neoesc_stack_Proc_Ini`, whose symbol has the same spelling.

In the generated wrapper description, focus on the single type `NeoEGRClgLP_Mon`. It contains three
runnables. Its 100 ms timing event selects `RE_NeoEGRClgLP_Mon_Proc`, whose symbol is
`NeoEGRClgLP_Mon_Proc`. The other two events use external triggers, including the one for the
initialization process. The suffix of a function name alone cannot identify its event class.

#### 3. Worked Example

![Event due at 10 ms, MonitorTask starts at 11 ms and CheckTemperature begins at 12 ms](assets/09_runnables_and_events-entry.svg)
*The first millisecond passes before task entry. The second passes inside MonitorTask before the call to CheckTemperature.*

In the opening example, the first observed timing event is due at 10 ms. `MonitorTask` starts at 11 ms
and spends one millisecond on earlier work. `CheckLimit` enters its C function at 12 ms. All timestamps
use the same clock. Assume the runnable's minimum start interval permits starts 9 ms apart.

The delay from the event to entry is 2 ms. One millisecond passed before task entry and one inside the
task. The next nominal event is due at 20 ms. If its function entry occurs at 21 ms, the two observed
entries are only 9 ms apart. The configured period stayed at 10 ms. The two invocations experienced
different delays.

To investigate this on a target, record the event time, task entry and function entry for each
observation. Those three timestamps show where the delay changed.

#### 4. Elsewhere

In a handwritten cyclic loop, a tick counter might decide when to call the monitor. The same timing
analysis works there. Identify the condition that makes the work due, then measure how long the loop
takes to reach the function.

**Related**
- [05 · Client–server communication](05_client_server.md)
- [10 · Inter-runnable variables and exclusive areas](10_inter_runnable_variables_and_exclusive_areas.md)
- [RTE · Task mapping of runnables](../../04_RTE/01_learning/04_task_mapping_of_runnables.md)
- [Reference package · Processes wrapped as runnables](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
