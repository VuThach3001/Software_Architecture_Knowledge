---
id: ar-software-components-and-vfb-n-04-sender-receiver
title: Sender–receiver communication
kind: concept
packages: [NeoESC, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "4.3, 4.3.1, 4.3.2, 4.3.3, 4.3.5" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "4.2.2, 4.5.1, 7.5.1, 7.5.1.3, 7.5.1.4" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
status: draft
---

# Cornell Notes

## Topic: Sender–receiver communication

### Cue Column
- What does a nonqueued read preserve?
- What happens when a full receiver queue gets another event?
- Which model elements control storage and access?
- What ordering can a receiver rely on?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant A as Input component
  participant S as Latest speed
  participant Q as Button event queue
  participant D as Display
  A->>S: Publish 40 km/h
  A->>Q: Enqueue first press
  A->>S: Publish 44 km/h
  A->>Q: Enqueue second press
  Note over S,Q: Both updates finish before the display runs
  D->>S: Sample current speed
  S-->>D: 44 km/h
  D->>Q: Take next event
  Q-->>D: First press
  D->>Q: Take next event
  Q-->>D: Second press
```
*The speed display needs the newest sample. The button handler needs both presses, even when their payloads are identical.*

A sender-receiver interface lets a component make information available to other components. The sender
provides values through a port. A receiver uses its own port to access the information. The sender can
publish a speed without knowing whether a dashboard, a recorder or both will read it. Each receiver
decides how to use the information in its own work.

The key question for a designer is what the receiver should observe when two updates arrive before it
runs. The answer determines whether a data element should retain a current value or preserve a sequence
of occurrences.

##### Choose the semantics per element

A `SenderReceiverInterface` declares one or more data elements. Each is a `VariableDataPrototype` with a
type. Its implementation policy, `swImplPolicy`, tells you whether the element uses queued communication.
Inspect the element itself when several pieces of information share one interface.

With **nonqueued communication**, also called last-is-best, the receiver can sample the latest available
value. Reading the value leaves it available for another read. When the receiver samples 44 km/h twice,
that could reflect one publication or two identical publications. The samples alone cannot tell you how
often the sender ran.

With **queued communication**, the receiver has a logical first-in, first-out queue. It starts empty.
Receiving removes the oldest entry. Two presses can produce two entries with the same payload. Once both
have been taken, a further receive can report that the queue is empty.

| Question | Nonqueued speed | Queued button press |
|---|---|---|
| What survives two updates? | The latest available sample | Both accepted events if there is room |
| What does a successful read do? | Leaves the sample available | Takes one event from the queue |
| What should an integration test exercise? | Startup and missing updates | Bursts and overflow |

##### Read the port settings

For a queued receiver, follow the port's `QueuedReceiverComSpec` to its `queueLength`. Imagine a queue
with room for two presses. A third press arrives before the first two have been taken. The VFB rules
discard the incoming press and preserve the two waiting entries. Overflow notification can be configured.
A notification can help identify the loss, but it cannot reconstruct the discarded event.

For a nonqueued receiver, inspect the `NonqueuedReceiverComSpec`. An initial value can supply a defined
reading at startup. A configured `aliveTimeout` can help detect a gap in updates. A zero timeout disables
that monitoring. Consider a stationary vehicle. A valid sample of zero, an initial value of zero and a
final reading of zero before communication stopped can look identical on the display. The receiver needs
a way to distinguish those cases if its behavior depends on freshness.

##### Follow the runnable's access

A nonqueued sample can be supplied implicitly for the duration of a runnable invocation or requested
explicitly at a point in the calculation. For the former, look for `dataReadAccess`. For the latter,
check for `dataReceivePointByValue` or `dataReceivePointByArgument`. On the producer side the
corresponding choices are `dataWriteAccess` and `dataSendPoint`. The two sides describe their own
accesses.

A queued input requires a way to take the next event. The template rules exclude a queued data element
from `dataReadAccess`. A stable implicit input throughout an invocation could give the same answer on
every access, which would defeat the purpose of consuming consecutive events.

##### Check ordering at the right level

For one sender on one connector, the receiver obtains accepted queued values of the same element in
order. Separate elements can change independently. For example, a speed and an acquisition counter placed
beside each other in one interface still need a separate consistency argument if the display must match
each speed to a specific acquisition. The interface grouping alone supplies no ordering across elements.

#### 2. In the Reference Package

In the reference package, `NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml` contains eleven nonqueued sender
communication specifications and six nonqueued receiver specifications before variant selection. The
runnable descriptions include five explicit receive accesses by value. In the generated
`Rte_neoesc_stack.h`, two `Rte_DRead` macros each match a port and element pair from that set. To check a
particular access, match the port and element together. The number of declarations alone cannot predict
the number of generated macros.

#### 3. Worked Example

A display handles up to two pending button presses each time it runs. Its queue has capacity three and
starts empty. Four presses, A through D, arrive in order before the first display execution. Assume all
reach the receiver and no filtering applies.

A, B and C fill the queue. D arrives while the queue is full and is lost. The first execution handles A
and B, leaving C. If E now arrives, the next execution handles C and E. A capacity of four would preserve
the entire initial burst under these assumptions.

Use the largest observed backlog when reviewing a queue. Average event rate can look harmless even though
a short burst overflows the receiver between two executions.

#### 4. Elsewhere

A current temperature display and a history of alarm occurrences have the same distinction. The display
can replace yesterday's reading with today's. An alarm history needs storage for individual occurrences
and a policy for handling an overload.

**Related**
- [03 · Ports and interfaces](03_ports_and_interfaces.md)
- [07 · Three levels of data types](07_data_types_three_levels.md)
- [RTE · Implicit and explicit communication](../../04_RTE/01_learning/03_implicit_and_explicit_communication.md)
- [Reference package · Native component vs legacy process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
