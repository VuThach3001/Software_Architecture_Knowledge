---
id: ecu-end-to-end-flows-n-10-diagnostic-request-to-response
title: Diagnostic request to response
kind: flow
packages: [NeoCanStack, NeoComPtc, NeoComServices, NeoComDia, NeoDiaApl, NeoDiaBas, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.2.1, 7.3.4.2.2, 7.3.4.2.3, 7.5.2.6" }
    - { release: R19-11, document: SWS_CANTransportLayer, section: "7.3.1" }
  code:
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp_Prv.c" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsd.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDBI/DcmDspUds_Rdbi.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoSignals_Std" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C5_Q1_5ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_2ms.c" }
status: draft
---

# Cornell Notes

## Topic: Diagnostic request to response

### Cue Column
- Three cores work on one request. Which part runs on which core?
- Which module sees frames, and which one sees complete messages?
- How does a two-byte identifier find the right variable?
- What does the tester see when the answer needs more than one round?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Tester"] --> F["CAN frame"]
  F --> M["Request<br/>complete bytes"]
  M --> S["Service and<br/>identifier"]
  S --> V["Variable<br/>in the ECU"]
  V --> R["Response<br/>bytes"]
  R --> G["CAN frame"]
  G --> T
  classDef mcal fill:#ffd6d6,color:#512321
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class T oth
  class F,G mcal
  class M,S,R svc
  class V app
```
*A question goes in, a number comes out. The variable sits at the turning point.*

A tester asks for a value with a number, the data identifier (DID). The ECU must find the variable behind this number, convert
it and send it back. The way in starts in the interrupt of [note 02](02_can_signal_bus_to_application.md), but it branches early.

CanTp joins frames to a message (SWS CANTransportLayer 7.3.1). Dcm understands the message (SWS DiagnosticCommunicationManager 7.5.2.6). The parts are in
[diagnostic communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md) and
[transport protocols](../../11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant T as Tester
  participant I as CAN interrupt, core 2
  participant D as Dcm, 5 ms, core 5
  participant A as DID application
  participant C as CanTp, 2 ms, core 1
  T->>I: single frame with the request
  I->>I: CanTp, PduR, bytes into the Dcm buffer
  I->>D: Dcm_TpRxIndication sets a flag
  D->>D: find the service, then the identifier
  D->>A: read function
  A-->>D: raw value
  D->>C: PduR_DcmTransmit
  C->>T: single frame with the response
```
*The request arrives in an interrupt. The work happens in a task. A third core sends the answer.*

##### The step table

| # | Module or file | Task or interrupt, core | The data here | What starts the next step |
|---|---|---|---|---|
| 1 | CAN controller, `Can`, `CanIf` | CAN interrupt, core 2 | Eight bytes with a length byte in front | Entry in the callback table of CanIf |
| 2 | `CanTp`, receive | Same | Payload without the length byte | Message is complete |
| 3 | PduR | Same | Pointer and length | Row for Dcm |
| 4 | `Dcm_StartOfReception`, `Dcm_CopyRxData`, `Dcm_TpRxIndication` | Same | Request in the Dcm buffer, and a flag | Next run of the main function |
| 5 | Dcm core, table in `Dcm_Lcfg_Dsd.c` | `NeoTask_C5_Q1_5ms`, core 5 | First byte: the service | Function pointer in the table |
| 6 | Service code `DcmDspUds_Rdbi.c` | Same | Next two bytes: the DID | Search in `Dcm_Lcfg_DspUds.c` |
| 7 | Read function in `NeoDiaApl/NeoEcuDiagAppl_DID` | Same | DID, then the name of a signal | Row in a list |
| 8 | `NeoDiaBas/NeoSignals_Std` | Same | Variable, then the scaled number | Return with "finished" |
| 9 | Dcm core | Same | Response in the same buffer | `PduR_DcmTransmit` |
| 10 | CanTp, send | `NeoTask_C1_Q1_2ms`, core 1 | Frames | `CanIf_Transmit` |
| 11 | `CanIf`, `Can` | Same | Frame in the controller | The bus is free |

##### Hand-over 1: CanIf chooses the way

The callback table of CanIf names one upper layer for each receive PDU. Normal messages go to PduR. Diagnostic frames go **directly to CanTp**. PduR comes
after CanTp, because it routes complete messages here.

##### Hand-over 2: three calls into Dcm

The interrupt gives the request to Dcm in three calls: "a message with this length begins", "here are bytes", "that was all" (SWS DiagnosticCommunicationManager
7.3.4.2.1 to 7.3.4.2.3). The bytes are copied into the buffer of Dcm. The interrupt does not look at them. From here on, the next step waits for the 5 ms task.

##### Hand-over 3: from a number to a variable

There are three searches, one after the other:

1. **Service**: the first byte selects a row in the service table.
2. **DID**: the service code looks for the identifier in the DID table. An entry may stand for one DID or for a range.
3. **Signal**: the read function of the range has its own lists. They connect the DID with a signal of `NeoSignals_Std`. This module knows the address and the scaling of the
   variable.

The third list can be long. So the function searches only a limited number of entries in each call. If it is not finished, it returns "pending", and Dcm calls it again in the next
round.

##### Hand-over 4: the answer

Dcm puts the response into the same buffer that held the request and gives it to PduR. `CanTp_Transmit` only notes the request.
The main function of CanTp sends the frame. A short answer fits into one frame. For a
long one, CanTp waits for a flow control frame of the tester.

##### Where would I look?

| Symptom | First place |
|---|---|
| No answer at all | Is the frame accepted? Then the buffer of Dcm |
| Negative response at once | Service table and DID table, and the generated checks in them |
| First "please wait", then the answer | Normal for a long search or a slow data source |
| Answer with a wrong number | Signal list: is it the right signal? Then the scaling |
| Right number, but old | The application variable itself: [note 01](01_sensor_to_actuator.md) |
| Long answer stops in the middle | Flow control and the timing of CanTp |

Which tester may ask for what is part of the access concept of a product. It is left out here.

#### 3. Worked Example

The DID `A210` is **invented**. It gives the coolant temperature in one byte: 1 °C per bit, offset −40. Inside the ECU the variable has 0.1 °C per bit.

**The value.** The coolant has 86 °C now. The variable holds 860.

$$860 \times 0.1 + 40 = 126 = \text{0x7E}$$

**The bytes**

| Place | Bytes |
|---|---|
| Request frame | `03 22 A2 10 00 00 00 00` |
| Request in the Dcm buffer | `22 A2 10` |
| Response in the Dcm buffer | `62 A2 10 7E` |
| Response frame | `04 62 A2 10 7E 00 00 00` |

The first byte of each frame is the length. The answer to service `22` is `22` + `40` = `62`, both in hex. The tester calculates 126 − 40 = 86 °C. The fill bytes at the end are invented too.

**The time.** We assume that `A210` has no function of its own. It stands at position 40 of the long list. The search takes 100 entries per call (invented),
so one search needs one call. We also assume that the first time limit ends soon after call 4. The generic code searches four times: once to see if the DID is supported, twice for the length, once for the value.

| Call of the main function | Time after the request | Work |
|---|---|---|
| 1 | 0–5 ms | Service found, short list searched, "pending" |
| 2, 3 | 5–15 ms | Two searches |
| 4 | 15–20 ms | Dcm sends `7F 22 78` first, then the third search |
| 5 | 20–25 ms | Fourth search |
| 6 | 25–30 ms | Read the variable, hand over the response |

CanTp needs up to 2 ms more, and the frame 0.222 ms. The answer is on the bus after 25.2 to 32.2 ms.

`7F 22 78` means "request received, response pending". The ECU sends it because its first time limit is nearly over. The tester
waits for the real answer. So a trace with two answers to one question is correct.

A DID with its own read function needs no list. One call can be enough, and the answer comes after 0.2 to 7.2 ms, without the `78`.

#### 4. Elsewhere

In a pure AUTOSAR design each DID has a data element, and Dcm calls a runnable of a component through the RTE, for example `ReadData`. There is no central signal list. The
price is more configuration for each DID. On Ethernet, DoIP takes the place of CanTp. Steps 5 to 9 stay the same.

**Related**
- [04 · Fault to DTC to tester](04_fault_to_dtc_to_tester.md): the same service way with another data source
- [02 · CAN signal bus to application](02_can_signal_bus_to_application.md)
- [CAN transport layer](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md)
- [Cross-core communication](../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
