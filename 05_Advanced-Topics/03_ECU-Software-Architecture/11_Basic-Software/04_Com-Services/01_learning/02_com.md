---
id: ecu-bsw-com-services-n-02-com
title: Com
kind: concept
packages: [NeoComServices, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.2.4, 7.2.5, 7.3.3, 7.3.3.1, 7.3.4, 7.3.5, 7.3.5.4, 7.3.5.5, 7.3.6, 7.4, 7.9, 7.12, 7.17" }
  code:
    - { package: configuration_output, path: "_neoout/Com_Cfg_Internal.h" }
    - { package: NeoComServices, path: "Com/Com_RxIndication.c" }
    - { package: NeoComServices, path: "Com/Com_MainFunctionRx.c" }
    - { package: NeoComServices, path: "Com/Com_ReceiveSignal.c" }
    - { package: NeoComServices, path: "Com/Com_SendIpdu.c" }
    - { package: NeoComServices, path: "Com/Com_MainFunctionTx.c" }
    - { package: NeoComServices, path: "Com/Com_TriggerTransmit.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Com

### Cue Column
- When does a received PDU become a readable signal?
- What does `Com_SendSignal` really do at the moment you call it?
- How does the sender avoid converting values that will not go out yet?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant R as PduR
  participant B as Com PDU buffer
  participant M as Com main function
  participant S as Com signal buffer
  participant V as Vehicle layer
  R->>B: Com_RxIndication copies the bytes
  Note over B: flag set, no unpacking yet
  M->>B: take the PDU, clear the flag
  M->>S: unpack every signal
  V->>S: Com_ReceiveSignal
```
*Reception is split in two. The indication only copies bytes. The main function does the unpacking later.*

Com keeps two pictures of the same data: whole PDUs for the bus side and single signals for the
application side. A signal has a position, a length, a byte order and a start value. Several signals can
form a **signal group**, which is read or written as one unit.

The standard lets each PDU choose when its signals are processed: right in the indication, or later in a
main function. The second choice is called *deferred*.

#### 2. In the Reference Package

##### PDUs, signals and main functions

Take the invented project of [note 01](01_com_services_package_tour.md). Com sees more PDUs than the bus,
because the multiplexed `Demo_Sensor` arrives in pieces (note 05).

| Item (invented) | Receive | Send | Total |
|---|---|---|---|
| PDUs on the bus that carry signals | 3 | 2 | 5 |
| I-PDUs in Com | 1 + 1 + 5 = 7 | 2 | 9 |
| Signals | 4 + 6 + 14 = 24 | 5 + 3 = 8 | 32 |

`Demo_Text` is missing here. It belongs to LdCom and has no signals.

Com has one receive and one send main function **per bus**, each with its own period. A main function walks
only through the PDUs of its bus. The package works with deferred processing in both directions, so the
period of the main function is part of the age of a signal.

##### Features are build switches

Com is written for many projects. `Com_Cfg_Internal.h` holds a switch for each optional feature, and the
compiler leaves out what a project does not select. These are typical examples from the standard:

| Feature | What it adds | Section in SWS COM |
|---|---|---|
| Filter | Decides per signal if a new value counts | 7.2.4 |
| Signal gateway | Copies a received signal into a PDU to send | 7.2.5, 7.12 |
| Signal invalidation | A reserved value says "not available" | 7.3.4 |
| Minimum delay | A pause between two transmissions of a PDU | 7.3.5.5 |
| Deadline monitoring | Notices that a PDU is late | 7.3.6 |
| Update bit | Shows if the sender has written the signal since the last frame | 7.9 |
| Multicore distribution | Main functions can run in several partitions | 7.17 |

This matters when you read the source. `Com` ships 57 C files, and much of the code sits between
`#if` lines. Read the switches first. Then you know which lines belong to your program.

##### Receive: small steps, in this order

1. `Com_RxIndication` checks that the PDU's group is started. If not, it drops the data.
2. It copies the bytes into the PDU buffer and sets a flag.
3. The main function takes the PDU, clears the flag and calls the PDU **callout** if one is configured.
   If a callout answers FALSE, Com does not unpack the PDU.
4. It unpacks all signals into the signal buffers.
5. It handles the deadline timer of the PDU.

`Com_ReceiveSignal` comes later and from another module. It only reads the signal buffer.

##### Send: the call only leaves a note

A send PDU is *periodic*, *direct* (sent on an event) or *mixed*. In the invented project, `Demo_Status` is
periodic and `Demo_Cmd` is direct.

`Com_SendSignal` writes the value into the PDU buffer. If the signal is a trigger, Com also sets an
event flag. It does **not** call PduR. Only the send main function does that, even for a direct PDU.

| Question | The standard says | This package does |
|---|---|---|
| When does a triggered PDU go out? | At the latest in the next main function (§7.3.3.1), or after the minimum delay (§7.3.5.5) | In the next main function, or after the minimum delay |
| Who may start a send? | The caller or the main function | Only the main function |

So a "direct" signal can wait up to one main-function period before Com asks PduR to send. You only see
this in the build switch for deferred send processing, not in the PDU's mode. A PDU can also have a
**minimum delay** between two transmissions. `Demo_Cmd` has 20 ms. If a second trigger comes 8 ms after the
last transmission, Com waits for the other 12 ms and then for its next main function.

##### One extra function

The package adds a helper that AUTOSAR does not have: `Com_IsTxScheduled`. A caller asks, "will this PDU
go out before I run again?" For a periodic PDU, Com looks at its period counter. For any other PDU it
always answers yes.

The vehicle layer calls it before a send conversion. If the answer is no, it skips the
whole conversion for this cycle.

#### 3. Worked Example

Follow one value in the other direction: from a slow function on core B to the invented PDU `Demo_Status`
on FlexRay. The steps are those of the reference package. The cores and periods are invented.

| # | Task and core | What happens | Copy left behind |
|---|---|---|---|
| 1 | Slow application task, core B | The function writes its result | Task-local value |
| 2 | Same task, last call | The message send step publishes it | Global message |
| 3 | FlexRay task for transmission, core A, first call | The message receive step fetches it | Own copy of this task |
| 4 | Same task | The vehicle layer asks `Com_IsTxScheduled`, then converts | Local variable |
| 5 | Same task | `Com_SendSignal` packs the bits | Com PDU buffer |
| 6 | Same task | The Com send main function calls `PduR_ComTransmit` | FrIf buffer |
| 7 | Same task, or a later job | The FlexRay job list fills the frame | Controller buffer |

**Which bytes does step 7 use?** That depends on the bus and on the PDU:

| Bus | At the request, step 6 | At the transmission, step 7 |
|---|---|---|
| FlexRay, *immediate* PDU | FrIf copies the bytes into its own buffer | The job list takes that buffer |
| FlexRay, normal PDU | FrIf only counts the request | The job list asks back, `Com_TriggerTransmit` copies the PDU buffer |
| CAN | The bytes are taken during the call | Nothing more is read from Com |
| LIN | Only a request | The schedule slot asks back, as for a normal FlexRay PDU |

So "immediate" describes when the bytes are copied. It does not mean that the frame leaves at once: the job
list still does that later. It is also not Com's *immediate* on the receive side, which means "unpack in the
indication".

**How often does the conversion run?** `Demo_Status` has a period of 50 ms. The main function runs every
10 ms, so the period is 50 / 10 = 5 ticks. The vehicle layer calls every 10 ms and passes 10 as its own
cycle. Com answers yes only when `(ticks left − 1) × 10 < 10`. That is true for one tick left and false for
two. So the conversion runs **once in 5 calls**. The other 4 calls return early.

**A test trap follows.** You change the application value and look at the Com PDU buffer in the debugger.
Nothing moves for up to 50 ms. The buffer is not stuck. The value is converted just before the send, so
the frame carries the newest published value.

#### 4. Elsewhere

A small ECU can process receive PDUs in the indication and skip the main function. The signal is ready
sooner, and the interrupt gets longer. Other Com products let a direct PDU leave from the caller's
context. If you port code that counts on this, measure the time from `Com_SendSignal` to the frame first.

**Related**
- [Com, general note](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/02_com.md)
- [FlexRay stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/11_flexray_stack.md)
- [01 · Com services package tour](01_com_services_package_tour.md)
- [03 · PDU router](03_pdu_router.md)
- [07 · Vehicle communication layers](07_vehicle_communication_layers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
