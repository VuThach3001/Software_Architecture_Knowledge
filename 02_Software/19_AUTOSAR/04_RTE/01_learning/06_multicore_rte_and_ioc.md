---
id: ar-rte-n-06-multicore-rte-and-ioc
title: Multicore RTE and IOC
kind: concept
packages: [Rte, generated_intermediates, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.1" }
    - { release: R19-11, document: SWS_RTE, section: "4.3.4, 4.3.4.1" }
    - { release: R19-11, document: SWS_OS, section: "7.10.1, 7.10.2, 7.10.3.1, 7.10.3.2, 7.10.6, 8.5.4.1, 8.5.4.3" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/iocNeeds.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Ioc.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
status: reviewed
---

# Cornell Notes

## Topic: Multicore RTE and IOC

### Cue Column
- Why can two tasks on one ECU need the IOC?
- How can you prove that a communication path crosses cores?
- How do a latest-value transfer and a queue handle a slow reader?
- How can a valid received item come with a loss indication?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant A as Producer
  participant S as RTE on core A
  participant I as OS / IOC
  participant R as RTE on core B
  participant B as Consumer
  A->>S: Write a sample
  S->>I: IocWrite
  I-->>S: Write status
  S-->>A: API result
  Note over I,B: The consumer can run later
  B->>R: Read the sample
  R->>I: IocRead
  I-->>R: Value and status
  R-->>B: Read result
```
*One unqueued transfer across cores. A successful write can finish before the consumer starts its next read.*

A sensor publishes a measurement on one core. A controller needs it on another. Both run on the same ECU,
so why go through the operating system? The answer depends on which memory each side can access, how the
two sides coordinate and what the receiver should observe when the sender is faster.

##### Locate the boundary first

An OS application groups OS objects under a common protection and execution context. A core supplies
processing capacity. Two OS applications can share a core while their access rights differ. Moving one
application to another core introduces another concern. Two pieces of code can now execute at the same
time, and the platform may impose restrictions on shared memory.

For a task-based route, generated RTE access code can run in the calling task. The receiving task cannot
assume that it can dereference a pointer into another partition. `SRS_Rte_00210` addresses communication
between software components in different OS applications. The Inter-OS-Application Communicator (IOC) is
the OS facility that supports such transfers across memory or core boundaries.

The application continues using its RTE interface. The generated RTE requests an IOC operation for a
configured route. The OS implementation deals with the hardware details and data consistency for the
transfer. Depending on the implementation, an access can appear as a function or expand as a macro.
Counting function calls in a trace can therefore miss a real transfer.

##### Choose the delivery rule

Start with the information the consumer needs. Current temperature is often useful as a single sample. A
sequence of button presses can carry information in each occurrence. The two needs lead to different IOC
operations.

| Question | Unqueued data | Queued events |
|---|---|---|
| What survives between reads? | The most recent value | Accepted items in arrival order |
| Which operation publishes? | `IocWrite` | `IocSend` |
| Which operation obtains data? | `IocRead` | `IocReceive` |
| What if the sender gets ahead? | A later write can replace an older value | The queue can fill and refuse a send |

A consistent transfer protects the item being exchanged. It does not ensure that two independently read
signals describe the same instant. Imagine a position and a timestamp updated as separate items. A reader
can see the new position and the previous timestamp if it runs between the writes. When the association
matters, specify how those fields stay together. For a one-to-one route, the IOC also supports
transferring a group of items in one operation.

Notification is another independent choice. A configured callback can indicate that data is available.
The receiving runnable can still be waiting for CPU time after the notification. A timing investigation
should distinguish the publication, the notification where configured, and the actual read. Only the last
observation establishes when the consumer obtained its input.

##### Follow the generation sequence

1. Establish which OS application hosts each endpoint and which core hosts each application. Keep the two endpoint identities with the communication requirement.
2. The RTE generator emits the required IOC service accesses and describes the corresponding communication objects for OS generation.
3. The OS generator uses that description and platform information to supply accessors and the implementation. Check the generated header against the RTE callers.

This order gives a practical diagnostic. If a port is connected but no transfer appears in the trace,
inspect the placement and expected communication route first. If the generated RTE refers to an accessor
missing from the OS header, check whether both outputs came from the same configuration.

#### 2. In the Reference Package

In the reference package, `iocNeeds.arxml` lists the communication objects. Join the sending and
receiving OS applications to their `OsApplicationCoreRef` values in `Os_EcucValues.arxml`. The result shows which
routes cross cores and which have both endpoints on one core. The same file tells for each object whether it uses
last-is-best semantics or a queue.

Take an invented object `Rte_Rx_000999` with the sender on core A and the receiver on core B. Find `IocWrite_Rte_Rx_000999`
and `IocRead_Rte_Rx_000999_0` in `Rte.c`. Then inspect the macros in `Ioc.h`. The last digit of the
reader name is not a core number.

#### 3. Worked Example

Consider three publications of 10, 20 and 30 before the first read. Assume a single sender and receiver,
initially empty queue, and no competing operations. On an unqueued route, three successful writes leave
30 available. The first read cannot recover the earlier values.

Now choose a FIFO with capacity two. The first two sends succeed. The third encounters a full buffer and
returns `IOC_E_LIMIT`. The next receive reports lost data through `IOC_E_LOST_DATA` while still
delivering the valid first item, 10. The next item is 20. The refused 30 never entered the queue. These
are IOC-level results. Inspect the RTE mapping before assuming a component sees the same status names.

A receiver that ignores the loss indication could process two perfectly valid values and still miss an
occurrence. Count attempted and accepted sends separately when testing overflow.

#### 4. Elsewhere

A bare-metal design might use a shared buffer with explicit synchronization. The design still has to
specify who may access it, whether overwriting is allowed and how readers learn that data is ready. Those
are useful questions even when a platform hides the transport behind generated interfaces.

**Related**
- [03 · Implicit and explicit communication](03_implicit_and_explicit_communication.md)
- [04 · Task mapping of runnables](04_task_mapping_of_runnables.md)
- [Reference package · Cross-core communication](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)
- [OS applications and partitions](../../18_Timing-and-Multicore/01_learning/02_os_applications_and_partitions.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
