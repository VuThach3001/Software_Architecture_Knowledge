---
id: ecu-bsw-com-services-n-02-com
title: Com
kind: concept
packages: [NeoComServices, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.3.3, 7.3.3.1, 7.3.5, 7.3.5.4, 7.3.5.5, 7.4" }
  code:
    - { package: configuration_output, path: "_neoout/Com_Model_Export.arxml" }
    - { package: configuration_output, path: "_neoout/Com_Cfg_Internal.h" }
    - { package: NeoComServices, path: "Com/Com_RxIndication.c" }
    - { package: NeoComServices, path: "Com/Com_MainFunctionRx.c" }
    - { package: NeoComServices, path: "Com/Com_ReceiveSignal.c" }
    - { package: NeoComServices, path: "Com/Com_SendIpdu.c" }
    - { package: NeoComServices, path: "Com/Com_MainFunctionTx.c" }
    - { package: NeoComServices, path: "Com/Com_TriggerTransmit.c" }
    - { package: configuration_output, path: "_neoout/FrIf_PBcfg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob3.c" }
status: draft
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

##### The size of the configuration

| Item | Receive | Send | Total |
|---|---|---|---|
| I-PDUs | 267 | 70 | 337 |
| Single signals | 1,311 | 478 | 1,789 |
| Signal groups | 9 | 8 | 17 |
| Signals inside groups | 76 | 101 | 177 |

*Counted as configuration containers in `Com_Model_Export.arxml`. The direction comes from the PDU that
holds the signal.*

There are three receive and three send main functions, one pair per bus: FlexRay every 5 ms, CAN every
5 ms and LIN every 10 ms. Each one walks only through its own range of PDUs.

Of the 267 receive PDUs, **266 are deferred** and one is immediate. So nearly every signal waits for a
main function.

##### What is switched off

`Com_Cfg_Internal.h` shows which features were compiled in.

| Compiled in | Not compiled in |
|---|---|
| Deferred receive and send processing | Signal filters |
| Timeout monitoring with notification | Update bits |
| PDU callouts | Signal invalidation |
| Minimum delay for cyclic PDUs | Signal gateway |
| Receiving a PDU through a transport protocol | Multicore distribution |

*A feature in the right column has code in the package folder but none in this program.*

This matters when you read the source. `Com` ships 57 C files, and a good part of them is empty here.

##### Receive: small steps, in this order

1. `Com_RxIndication` checks that the PDU's group is started. If not, it drops the data.
2. It copies the bytes into the PDU buffer and sets a flag.
3. The main function takes the PDU, clears the flag and calls the PDU **callout** if one is configured.
   If a callout answers FALSE, Com does not unpack the PDU. 265 of the 267 receive PDUs have a callout,
   and all of them always answer TRUE here.
4. It unpacks all signals into the signal buffers.
5. It handles the deadline timer of the PDU.

`Com_ReceiveSignal` comes later and from another module. It only reads the signal buffer.

##### Send: the call only leaves a note

In the send direction, 50 PDUs are periodic, 13 are direct and 7 are mixed. The periods run from 5 ms to
1 s.

`Com_SendSignal` writes the value into the PDU buffer. If the signal is a trigger, Com also sets an
event flag. It does **not** call PduR. Only the send main function does that, even for a direct PDU.

| Question | The standard says | This package does |
|---|---|---|
| When does a triggered PDU go out? | At the latest in the next main function (§7.3.3.1), or after the minimum delay (§7.3.5.5) | In the next main function, or after the minimum delay |
| Who may start a send? | The caller or the main function | Only the main function |

So a "direct" signal on FlexRay or CAN can wait up to 5 ms before Com asks PduR to send. You only see
this in the build switch for deferred send processing, not in the PDU's mode. Five of the 70 send PDUs also
have a **minimum delay** between two transmissions, from 10 to 100 ms. If it still runs, Com waits longer.

##### One extra function

The package adds a helper that AUTOSAR does not have: `Com_IsTxScheduled`. A caller asks, "will this PDU
go out before I run again?" For a periodic PDU, Com looks at its period counter. For any other PDU it
always answers yes.

The vehicle layer calls it before each of its 33 send conversions. If the answer is no, it skips the
whole conversion for this cycle.

#### 3. Worked Example

Follow one unnamed value in the other direction: from a 100 ms function on core 0 to the FlexRay bus.
This is the usual case. The send conversions use 279 application values, and 191 of them are written by
the 100 ms task of core 0.

| # | Task and core | What happens | Copy left behind |
|---|---|---|---|
| 1 | `NeoTask_C0_Q1_100ms`, core 0 | The function writes its result | Task-local value |
| 2 | Same task, last call | The message send step publishes it | Global message |
| 3 | `NeoTask_FrSyncnJob3`, core 2, first call | The message receive step fetches it | Copy `__C9_2` |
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

Of the 29 PDUs that Com sends on FlexRay, **28 are immediate** and one is normal. So "immediate" describes when
the bytes are copied. It does not mean that the frame leaves at once: the job list still does that later.
It is also not Com's *immediate* on the receive side, which means "unpack in the indication".

**How often does the conversion run?** Take a PDU with a period of 100 ms. The main function runs every
5 ms, so the period is 100 / 5 = 20 ticks. The vehicle layer calls every 5 ms and passes 5 as its own
cycle. Com answers yes only when `(ticks left − 1) × 5 < 5`. That is true for one tick left and false for
two. So the conversion runs **once in 20 calls**. The other 19 calls return early.

**A test trap follows.** You change the application value and look at the Com PDU buffer in the debugger.
Nothing moves for up to 100 ms. The buffer is not stuck. The value is converted just before the send, so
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
