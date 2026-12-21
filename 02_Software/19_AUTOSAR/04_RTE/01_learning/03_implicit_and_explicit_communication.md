---
id: ar-rte-n-03-implicit-and-explicit-communication
title: Implicit and explicit communication
kind: concept
packages: [Rte, NeoESC, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.3, 4.1.7" }
    - { release: R19-11, document: SWS_RTE, section: "4.3.1.5, 4.3.1.6, 5.6.4, 5.6.10, 5.6.11, 5.6.12, 5.6.18, 5.6.19" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "7.5.1.3, 7.5.1.4" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
status: reviewed
---

# Cornell Notes

## Topic: Implicit and explicit communication

### Cue Column
- Which sample belongs to one execution of a runnable?
- What happens when the source changes between two accesses?
- When can another runnable observe an implicit output?
- How would you keep a decision and its log consistent?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant A as Input source
  participant B as Latest value
  participant C as Implicit input
  participant D as Receiver runnable
  A->>B: Publish 40 km/h
  B->>C: Establish the input for this invocation
  Note over C,D: Receiver starts
  C-->>D: First implicit access sees 40
  B-->>D: First explicit access sees 40
  A->>B: Publish 44 km/h
  C-->>D: Second implicit access sees 40
  B-->>D: Second explicit access sees 44
  Note over C,D: Receiver returns
```
*Compare two alternative receiver designs on one timeline. The implicit input stays stable while the latest available value changes.*

A controller reads speed, evaluates a threshold and later records the speed behind its decision. If the
vehicle accelerates between those two reads, should the log contain the newest value or the one the
controller used? This is a question about **when a sample belongs to the calculation**.

Consider one local, nonqueued data element. The receiver only reads the element. Both designs have valid
data and the publisher can update it while the receiver runs. The following comparison assumes no
additional buffering interval or transformation delay.

##### Who chooses the sampling point?

With **implicit reception**, the RTE supplies the runnable with the input it needs by the time execution
starts. The runnable can use `Rte_IRead` repeatedly. Another producer's update cannot replace that input
during this invocation. Even if the first access appears halfway through the function, it still observes
the value supplied for the invocation. A runnable that never returns can keep reading that same old value
indefinitely.

With **explicit reception**, the runnable chooses when to request a value. Each successful `Rte_Read` or
`Rte_DRead` in this example samples the latest value available at its own access point. Two reads can
agree when nothing changes. They can also differ within one invocation. An explicit read requests data
from the communication path. It gives no guarantee that the physical sensor has taken a new measurement
since the previous read.

A simple test can reveal the difference even with only one read in the source. Delay that read until
after a known publication during the invocation. With the assumptions above, the implicit access still
returns the earlier input. The explicit access observes the update. Recording only the time of the read
would leave the reason for this difference unclear.

Check which operations the runnable supports before selecting its access mode. SRS_RTE 4.1.3
distinguishes runnable categories by the operations they can use, including implicit and explicit access.
The choice for one input comes from the modeled variable access. Even implicit communication can have
visible API calls in C. The word implicit describes the RTE's handling of the transfer at the execution
boundary.

| Runnable access in the component model | Example API | When it matters |
|---|---|---|
| `dataReadAccess` | `Rte_IRead` | Stable input for this execution |
| `dataReceivePointByArgument` | `Rte_Read` | Sample through an output argument at the call |
| `dataReceivePointByValue` | `Rte_DRead` | Obtain the sample as a return value at the call |
| `dataWriteAccess` | `Rte_IWrite` | Complete the output before returning |
| `dataSendPoint` | `Rte_Write` | Initiate a write at the call |

##### When can another runnable see the output?

A runnable may revise the same implicit output several times. Imagine it first writes a provisional limit
of 35 and then applies a correction to obtain 32. On return, only the last value matters for this
transmission. Other runnables can see that new output at the earliest when the writer has finished. The
RTE requirements `SWS_Rte_03571` through `SWS_Rte_03573` define these timing and selection rules.

With explicit writes the runnable can initiate two transfers at two different points. A receiver sampling
the latest value between those publications could see 35. A receiver sampling only after both may see
just 32. Counting calls cannot establish how many values a second component observed or how many physical
bus transmissions occurred.

##### Separate consistency from delivery

The implicit input behaves as though a copy was taken. The implementation can share storage when
scheduling prevents interference. Counting copies in generated code is therefore a poor way to identify
the access mode. Start with the variable access in the runnable description and then inspect how the
generated code preserves the promised behavior.

If every occurrence must be processed, revisit the choice of a nonqueued element. A latest-value sample
can skip intermediate updates. The Software Component Template excludes queued elements from
`dataReadAccess`. For queued reception, examine `Rte_Receive`, the queue size and the handling of an
empty queue or lost events.

> [!NOTE]
> Stability applies to the selected input. Two stable inputs can come from different acquisition times. A controller that requires a matched pair needs evidence about how that pair was acquired.

![Two reads of speed around a publication from 40 to 44 km/h](assets/03_implicit_and_explicit_communication-sampling.svg)
*The receiver sees one stable implicit sample. The explicit read can observe the newer value in the same invocation.*

#### 2. In the Reference Package

In the reference package, the component description `NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml`
contains both read accesses and explicit receive points by value. The component C source contains both
`Rte_IRead` and `Rte_DRead` spellings. To check a specific build, compare each source access with the
corresponding generated application header. The inspected `Rte_neoesc_stack.h` exposes two direct
`Rte_DRead` macros. It has no matching `Rte_IRead` macro for the source examples. The source alone cannot
establish that both paths execute in this build.

#### 3. Worked Example

At runnable entry the latest speed is 40 km/h. Both receiver designs read 40. A local publisher makes 44
km/h available before the second read. The implicit receiver records 40, while the explicit receiver
records 44. If the value stays unchanged until the next invocation, both designs then start with 44.

Suppose the threshold is 42 km/h. The first comparison found the speed below the threshold. A log
containing only the later explicit value would suggest the opposite. To make the decision reproducible,
save the first successful explicit sample and use that local value for both the comparison and its log.
Keep any later observation in a separate field.

#### 4. Elsewhere

A polling loop can make the same choice. Read once and pass the sample to every calculation that shares a
decision, or read again when a later decision needs newer information. In either case, define the instant
the input represents before choosing how often to fetch it.

**Related**
- [02 · RTE API](02_rte_api.md)
- [06 · Multicore RTE and IOC](06_multicore_rte_and_ioc.md)
- [Reference package · Native component vs legacy process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
