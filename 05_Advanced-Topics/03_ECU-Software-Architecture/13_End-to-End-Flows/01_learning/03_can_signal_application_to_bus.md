---
id: ecu-end-to-end-flows-n-03-can-signal-application-to-bus
title: CAN signal application to bus
kind: flow
packages: [NeoComVeh, NeoComServices, NeoCanStack, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.3.3.1, 7.3.5.5" }
    - { release: R19-11, document: SWS_CANInterface, section: "7.11.2" }
    - { release: R19-11, document: SWS_CANDriver, section: "7.5" }
  code:
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_Scl_Tx.c" }
    - { package: configuration_output, path: "_neoout/NeoComScl_Appl_SubSystemProc.c" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_MainFunctionTx.c" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_SendIpdu.c" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Transmit.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_TxConfirmation.c" }
    - { package: configuration_output, path: "_neoout/Can.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data/neomsgcp/neomsgcp_adaptrefs.txt" }
status: reviewed
---

# Cornell Notes

## Topic: CAN signal application to bus

### Cue Column
- Which module decides when the frame leaves: the application, Com or the driver?
- Why does the Com buffer stay old although the application value has changed?
- At which step are the bytes of the frame fixed?
- Which signal tells the stack that the frame has really left?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Application<br/>writes a value"] --> G["Global message"]
  G --> C["Conversion<br/>value to raw number"]
  C --> P["Com PDU buffer<br/>packed bytes"]
  P --> D["Transmit buffer<br/>of the controller"]
  D --> B["Bus"]
  T["Period of the PDU"] -.-> C
  T -.-> P
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  classDef mcal fill:#ffd6d6,color:#512321
  classDef oth fill:#e0e0e0,color:#222222
  class A,G,C app
  class P svc
  class D,B mcal
  class T oth
```
*The application only leaves a value. The period of the PDU decides when it travels on.*

Sending is not the mirror of receiving. On reception the bus sets the rhythm: a frame arrives, and something happens. When
sending, a **period in the configuration** sets the rhythm. The application changes its value when it likes. Com sends
what it finds at the right moment.

COM knows three transmission modes: periodic, direct and mixed (SWS COM 7.3.3.1). The general note on
[COM](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/02_com.md) explains them.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant W as Writer task
  participant M as Global message
  participant F as 5 ms task, core B
  participant K as CanIf and Can
  participant I as CAN interrupt, core A
  W->>M: send step at the task end
  F->>M: receive step at the task start
  F->>F: is this PDU due now?
  F->>F: convert, Com_SendSignal packs
  F->>F: Com main function
  F->>K: PduR, CanIf_Transmit, Can_Write
  K->>I: frame sent, event stored
  I->>I: CanIf_TxConfirmation, then the upper layers
```
*From the receive step to the controller, everything happens in one task. The confirmation comes later, on another core.*

##### The step table

The periods and the cores A and B are **invented**. Look up those of your project in the schedule report.

| # | Where | Task or interrupt, core | The value here | What starts the next step |
|---|---|---|---|---|
| 1 | Application function | Its own task, any core | Physical value, private | Task end |
| 2 | Message send step | End of the same task | Global message | Start of the 5 ms task |
| 3 | Message receive step | Communication task, 5 ms, core B | Copy of this task | Order in the task |
| 4 | Shell in `NeoComScl_Appl_SubSystemProc.c` | Same, near the end | Same copy | Call of each conversion function |
| 5 | Conversion function of the PDU | Same | It asks Com "due?", then makes the raw number | Call of `Com_SendSignal` |
| 6 | `Com_SendSignal` | Same | Bits in the PDU buffer | Next call in the task |
| 7 | `Com_MainFunctionTx.c`, `Com_SendIpdu.c` | Same | Complete PDU | Period, event or minimum delay |
| 8 | PduR, table in `PduR_PBcfg.c` | Same | Same bytes | Call of `CanIf_Transmit` |
| 9 | `CanIf_Transmit.c` | Same | Id, length and bytes | Call of `Can_Write` |
| 10 | `Can_Write` in `Can.c` | Same | Transmit buffer in the message RAM | The bus is free |
| 11 | CAN controller | Hardware | Frame on the bus | Transmit event |
| 12 | `CanIf_TxConfirmation.c` | CAN interrupt, core A | No data, only "sent" | Callbacks upwards |

##### Hand-over 1: the message arrives in another task

The send conversions for CAN run on one core, core B in our example, but the writers run on several cores. So the
5 ms task has its own copy of the message. The suffix of a copy names the priority and the core of its task. The copy is made at the **start** of the 5 ms task, and the
conversion runs near its **end**. A value that is published in between must wait for the next round.

##### Hand-over 2: Com is asked first

At its start, each conversion function asks Com whether this PDU goes out before the next call. The helper for this,
`Com_IsTxScheduled`, is an addition of the package. AUTOSAR does not define it. For a periodic PDU that is not due, the rest
of the function is skipped. For a PDU without a period, the answer is always yes.

This saves run time, and it explains a common surprise in the debugger: the Com buffer stays old for many
rounds. It becomes new just before the send.

##### Hand-over 3: one call from Com to the controller

`Com_SendSignal` only writes into the PDU buffer. Here the send starts in the main function of Com, a few lines
later in the same task. From there it is one chain of calls:
`PduR_ComTransmit`, `CanIf_Transmit`, `Can_Write`. The bytes are taken **during this call**. A later change of the
Com buffer belongs to the next frame.

##### Hand-over 4: when the buffer is still full

| Transmit object | The buffer still holds the last frame |
|---|---|
| Used by one PDU only | `CanIf_Transmit` returns `E_NOT_OK`. This request is not stored |
| Shared by several PDUs | CanIf keeps the PDU in its software buffer. A newer request for the same PDU replaces the data (SWS CANInterface 7.11.2) |

The next transmit confirmation sends the waiting PDU with the lowest id. `E_OK` from Com therefore never means "it is on the bus".

##### Where would I look?

Read the places from the application to the bus. The first one with the old value marks the step.

| First wrong place | Look at |
|---|---|
| Global message | Does the writer run? Is there a second writer? |
| Copy of the 5 ms task | Time of the send step against the start of the 5 ms task |
| Com PDU buffer | Is the PDU due? Then factor and offset |
| Buffer right, nothing on the bus | PDU group in Com, PDU mode in CanIf, state of the controller |
| Bus trace right, receiver wrong | Scaling on the other side |

A protected PDU gets additional bytes before step 8. This note leaves out how.

#### 3. Worked Example

We send the coolant temperature of [note 01](01_sensor_to_actuator.md). The numbers and the message are
**invented**: factor 0.5, offset −40, period 100 ms.

**The value.** The application holds 80 °C.

$$\text{raw} = \frac{80 + 40}{0.5} = 240 = \text{0xF0}$$

The byte `F0` goes into the PDU buffer. The receiver calculates 240 × 0.5 − 40 = 80 °C.

**The period.** The main function of Com comes every 5 ms, so the period has 100 ÷ 5 = 20 rounds. The conversion
runs in one of them and is skipped in 19.

**The longest wait.** The writer is a 10 ms task. The value changes just after the 5 ms task has made its copy for the
round that sends.

| Moment | What happens |
|---|---|
| 0 ms | The 5 ms task starts and copies the old value, 79.5 °C |
| 0.1 ms | The writer publishes 80 °C |
| 1 ms | The 5 ms task converts 79.5 °C and sends `EF` |
| 5 to 95 ms | 19 rounds: the copy holds 80 °C, the conversion is skipped |
| 100 ms | The round is due. The copy still holds 80 °C |
| 101 ms | Conversion, `F0`, frame |

The new value needs about 101 ms from the global message to the bus. The frame itself needs only 0.222 ms.
Check of the old byte: (79.5 + 40) ÷ 0.5 = 239 = `EF`.

**A wrong conclusion.** At 50 ms you stop the ECU. The global message shows 80 °C, the Com buffer shows `EF`. Nothing is broken.
The next frame will be right. To see the conversion work, set the breakpoint in the conversion function, not on the buffer.

#### 4. Elsewhere

With the RTE, a component calls `Rte_Write`. The RTE converts the value at once and calls `Com_SendSignal` at every
write. The Com buffer is then always up to date, and the price is a conversion for each write. An event-driven design uses the direct
mode: the frame leaves when the value changes. This is faster, but a value that changes often fills the bus. For this reason COM has
a minimum delay between two frames (SWS COM 7.3.5.5).

**Related**
- [02 · CAN signal bus to application](02_can_signal_bus_to_application.md)
- [Com services](../../11_Basic-Software/04_Com-Services/README.md) and [CAN stack](../../11_Basic-Software/03_CAN-Stack/README.md)
- [CAN driver and transceiver](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md)
- [Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
