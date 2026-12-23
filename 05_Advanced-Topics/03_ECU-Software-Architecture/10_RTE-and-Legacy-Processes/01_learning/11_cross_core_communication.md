---
id: ecu-rte-and-legacy-processes-n-11-cross-core-communication
title: Cross-core communication
kind: flow
packages: [generated_intermediates, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.4.2, 4.3.4.1" }
    - { release: R19-11, document: SWS_OS, section: "7.10.1, 7.10.3.1, 7.10.6, 8.5.4.3" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/iocNeeds.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Ioc.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
status: reviewed
---

# Cornell Notes

## Topic: Cross-core communication

### Cue Column
- What establishes that an IOC route crosses cores?
- What does a last-is-best channel preserve between reads?
- How would you investigate an old sample on a route from one core to another?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant A as RTE on core X
  participant C as Com
  participant I as OS / IOC
  participant B as RTE on core Y
  A->>C: Com_ReceiveSignal
  C-->>A: Status and data
  opt Successful receive
    A->>I: IocWrite_Rte_Rx_000000
  end
  Note over I,B: The pull callback can request activation
  Note over B: The runnable reads later in its own context
  B->>I: IocRead_Rte_Rx_000000_0
  I-->>B: Status and data
```
*The two access paths meet at one IOC object. Their order here illustrates a successful transfer, with no promise about the delay before a read.*

Which evidence would convince you that a value actually crosses a core boundary? A sender and a receiver
might belong to different OS applications on one core. Even finding an Inter-OS-Application Communicator
(IOC) object leaves the placement question open.

The IOC belongs to the OS. It gives the RTE a way to move data between partitions, including partitions
on separate cores. The RTE generator describes the required communication to the OS generator. To
reconstruct a route, join that description to the OS configuration, then check what the generated code
does at each endpoint.

Keep placement and delivery separate. An unqueued channel holds the latest value. A FIFO preserves a
sequence up to its capacity. Moving the endpoints farther apart does not turn a sample into an event
history.

#### 2. In the Reference Package

```mermaid
flowchart LR
  A["9 IOC objects"] --> B["Resolve both OS applications"]
  B --> C["Compare core references"]
  C -->|different| X["4 cross-core routes"]
  C -->|equal| L["5 local to core Z"]
  classDef os fill:#e0e0e0
  class A,B,C,X,L os
```
*Invented example. Count each communication object once. The endpoint assignments determine which group it belongs to.*

##### Count routes from the two ends

In `_neogen/neobuild/module/rtegen/iocNeeds.arxml`, select containers whose definition reference ends in
`OsIocCommunication`. Count each container once. Its sender, receiver and
semantics are child containers that describe the same communication.

For each object, take the targets of `OsIocSendingOsApplicationRef` and `OsIocReceivingOsApplicationRef`.
Find both applications in `NeoConf/NeoOs/Os/Os_EcucValues.arxml` and follow each `OsApplicationCoreRef`.
Grouping by that ordered pair gives an inventory. This one is **invented**,
with the cores X, Y and Z:

| Sender core | Receiver core | Objects | How to locate them |
|---|---|---|---|
| X | Y | 1 | `Rte_Rx_000000` |
| Y | Z | 3 | `Rte_Rx_000001` through `Rte_Rx_000003` |
| Z | Z | 5 | Both endpoints refer to `NeoApp_Z_Q_1` |

That leaves four objects with distinct source and destination cores. The largest group in the input has
both ends in a single OS application. Its presence in a generator input cannot establish any inter-core
traffic. The table counts configured routes, so it also tells us nothing about how many bytes move per
second.

The semantics container of an object tells whether the channel is queued. With `OsIocLastIsBestCommunication`, a receiver can
miss an intermediate value if two writes finish before it reads. This matters when comparing a log of
write attempts with a log of values seen by a runnable.

##### Read both generated sides

Under `_neogen/neobuild/filegroup`, compare `includes/corepost/Ioc.h` with `src_files/rtegen/Rte.c`. The
header exposes OS accessors. The C file tells us which accesses the RTE actually requests and under which
conditions.

R19-11 SWS_OS §8.5.4.3 specifies a separate `IocRead` function for each receiver. For
`Rte_Rx_000000`, `iocNeeds.arxml` sets `OsIocReceiverId` to 0. In the example that receiver ID
appears as the final `_0` in `IocRead_Rte_Rx_000000_0`.

To find the core, read the comments beside the declarations in `Ioc.h`. They identify
`NeoApp_X_Q_1` as the writer and `NeoApp_Y_Q_1` as the reader. Follow the reader's
`OsApplicationCoreRef` in `Os_EcucValues.arxml` to confirm that receiver 0 runs on core Y.

Compare `Rte_Rx_000001` of the example. Its write macro assigns a small value to an IOC variable and its read macro
obtains the value from that variable. A search for a distinct function body or a breakpoint on a function
name can therefore miss this route entirely. Start at the macro expansion and its caller.

> [!TIP]
> Check the OS application references even when an access expands to a simple assignment. This second route goes from core Y to core Z.

##### Check whether a callback exists

Look for `OsIocReceiverPullCB` under each cross-core object in `iocNeeds.arxml`.
In the example, `Rte_Rx_000000` selects one. Its target is `Rte_ReceiverPullCB_Rte_Rx_000000_0` in
`Rte.c`. `Rte_Rx_000001` selects none. There, a breakpoint on a receiver pull callback would miss a working
transfer. Trace the macro at the receiving call site instead.

R19-11 SWS_RTE §4.3.4.1 (`SWS_Rte_02736`) keeps runnable execution outside an IOC callback.
Here the callback requests activation. To measure how long the consumer waits, record the request
time and the actual start of the receiving runnable separately.

#### 3. Worked Example

Suppose a receiving runnable keeps seeing the previous sample on the route from core X to core Y.

1. Find `IocWrite_Rte_Rx_000000` in `Rte.c`. The enclosing Com callback first requests the signal with `Com_ReceiveSignal`. A failed receive clears the condition guarding the IOC write. Check that result before investigating the receiving core. A breakpoint at the write establishes an attempt. Check the stored value or trace the accessor to confirm delivery.
2. Find `Rte_ReceiverPullCB_Rte_Rx_000000_0`. Its body requests runnable activation through `Rte_ActivateRE`. Observing that request alone gives no sample value or completion time.
3. Follow the generated `Rte_Read` operation to `IocRead_Rte_Rx_000000_0`. Compare the read status and value with the most recent successful write. Record the times on a common clock if the symptom is stale data.

Two successful writes of 17 and then 23 before a single successful read illustrate the limit. With no
intervening write, the expected sample is 23. Missing 17 in that read is consistent with the configured
semantics.

| Observation on `Rte_Rx_000000` | Next check |
|---|---|
| Com callback runs, IOC write is skipped | Inspect the receive status and the guard |
| Write succeeds, no read follows | Check the activation request and whether the task reaches the consumer |
| Two writes succeed before one read | Compare the sample with the second write |
| Read succeeds, value still looks old | Compare the write and read timestamps for the same object |

#### 4. Elsewhere

For another ECU, repeat the endpoint lookup before assuming that two protected partitions require
separate processors. If the requirement is to retain every occurrence, examine queue capacity, overflow
handling and the maximum gap between reads. For a legacy process using generated message copies, follow
the transfer points described in note 07. The IOC inventory covers only one mechanism.

**Related**
- [Multicore RTE and IOC](../../../../02_Software/19_AUTOSAR/04_RTE/01_learning/06_multicore_rte_and_ioc.md)
- [AUTOSAR Timing and Multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)
- [04 · Generated RTE files](04_generated_rte_files.md)
- [07 · Message-based data exchange](07_message_based_data_exchange.md)
- [09 · Processes wrapped as runnables](09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
