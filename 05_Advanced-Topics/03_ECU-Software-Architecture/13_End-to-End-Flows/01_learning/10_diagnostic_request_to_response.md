---
id: ecu-end-to-end-flows-n-10-diagnostic-request-to-response
title: Diagnostic request to response
kind: flow
packages: [NeoCanStack, NeoComPtc, NeoComServices, NeoComDia, NeoDiaApl, NeoDiaBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.2.1, 7.3.4.2.2, 7.3.4.2.3, 7.3.4.6, 7.5.1.8, 7.5.2.6, 10.2.5.7.6" }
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
status: reviewed
---

# Cornell Notes

## Topic: Diagnostic request to response

### Cue Column
- Which part of the work runs in the interrupt, and which part waits for a cyclic task?
- Which module sees frames, and which one sees complete messages?
- How does a two-byte identifier find the right variable?
- Why can one question to a long list cost three searches?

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
*A question goes in, a number comes out.*

A tester asks for a value with a number, the data identifier (DID). The ECU must find the variable behind this number, convert
it and send it back. The way in starts in the interrupt of [note 02](02_can_signal_bus_to_application.md), but it branches early.

CanTp joins frames to a message (SWS CANTransportLayer 7.3.1). Dcm understands the message (SWS DiagnosticCommunicationManager 7.5.2.6). The parts are in
[diagnostic communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md) and
[transport protocols](../../11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant T as Tester
  participant I as CAN interrupt
  participant D as Dcm main function
  participant A as DID application
  participant C as CanTp main function
  T->>I: single frame with the request
  I->>I: CanTp, PduR, bytes into the Dcm buffer
  I->>D: Dcm_TpRxIndication sets a flag
  D->>D: find the service, then the identifier
  D->>A: read function
  A-->>D: raw value
  D->>C: PduR_DcmTransmit
  C->>T: single frame with the response
```
*The request arrives in an interrupt. The work happens in a cyclic task. Another cyclic function sends the answer.*

##### The step table

| # | Module or file | Task or interrupt | The data here | What starts the next step |
|---|---|---|---|---|
| 1 | CAN controller, `Can`, `CanIf` | CAN interrupt | Eight bytes with a length byte in front | Entry in the callback table of CanIf |
| 2 | `CanTp`, receive | Same | Payload without the length byte | Message is complete |
| 3 | PduR | Same | Pointer and length | Row for Dcm |
| 4 | `Dcm_StartOfReception`, `Dcm_CopyRxData`, `Dcm_TpRxIndication` | Same | Request in the Dcm buffer, and a flag | Next run of the main function |
| 5 | Dcm core, table in `Dcm_Lcfg_Dsd.c` | Cyclic task of Dcm | First byte: the service | Function pointer in the table |
| 6 | Service code `DcmDspUds_Rdbi.c` | Same | Next two bytes: the DID | Search in `Dcm_Lcfg_DspUds.c` |
| 7 | Read function in `NeoDiaApl/NeoEcuDiagAppl_DID` | Same | DID, then the name of a signal | Row in a list |
| 8 | `NeoDiaBas/NeoSignals_Std` | Same | Variable, then the scaled number | Return with "finished" |
| 9 | Dcm core | Same | Response in the transmit buffer | `PduR_DcmTransmit` |
| 10 | CanTp, send | Cyclic task of CanTp | Frames | `CanIf_Transmit` |
| 11 | `CanIf`, `Can` | Same | Frame in the controller | The bus is free |

##### Hand-over 1: CanIf chooses the way

The callback table of CanIf names one upper layer for each receive PDU. Normal messages go to PduR. Diagnostic frames go **directly to CanTp**. PduR comes
after CanTp, because it routes complete messages here.

##### Hand-over 2: three calls into Dcm

The interrupt gives the request to Dcm in three calls: "a message with this length begins", "here are bytes", "that was all" (SWS DiagnosticCommunicationManager
7.3.4.2.1 to 7.3.4.2.3). The interrupt only copies the bytes into the buffer of Dcm. The next step waits for the main function of Dcm.

##### Hand-over 3: from a number to a variable

There are three searches, one after the other:

1. **Service**: the first byte selects a row in the service table.
2. **DID**: the service code looks for the identifier in the DID table. An entry stands for one DID or a range.
3. **Signal**: the read function of the range has its own lists. They connect the DID with a signal of `NeoSignals_Std`, which knows the address and the scaling.

The third list can be long. The usual solution is a search in **slices**: a fixed number of entries per call. If the function
is not finished, it returns "pending", and Dcm calls it again in the next round (7.5.1.8).

For a range of DIDs, the standard has three questions: is the DID available, how long is it, and what is the value (10.2.5.7.6)? A design can search
three times, or search once and remember the position. Note 05, "Diagnostic application layer", in
[diagnostic communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md) explains both.

##### Hand-over 4: the answer

Dcm writes the response into its transmit buffer and gives it to PduR. A project can use one buffer for request and response, or two. `CanTp_Transmit` only notes the request.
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
| Long answer stops in the middle | Flow control of CanTp |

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

The first byte of each frame is the length. The answer to service `22` is `22` + `40` = `62`, both in hex. The tester calculates 126 − 40 = 86 °C.

**The time.** In the **invented** training project of the diagnostic notes, the main function of Dcm runs every 10 ms. The first answer must come within P2 = 50 ms, with an
adjustment of 10 ms. After a `78` the limit is P2\* = 5 s. The long list has 100 entries and is searched in slices of 25.

Dcm counts its own calls: (50 − 10) ÷ 10 = **4 counts** (7.3.4.6). We assume that the first call does not count yet. So the time is over in call 5.

`A210` has no function of its own. It stands at position 40 of the list, so in slice 2. One search needs two calls,
and we assume that a new search starts in the next call.

**Design A: each question searches again.** Three questions need 3 × 2 = **6 calls**:

| Call | Time after the request | P2 count | Work |
|---|---|---|---|
| 1 | 0–10 ms | 4 | Service found, first slice, "pending" |
| 2 | 10–20 ms | 3 | Entry found: the DID is available |
| 3, 4 | 20–40 ms | 2, 1 | Second search: the length |
| 5 | 40–50 ms | 0 | Dcm sends `7F 22 78`, then the third search starts |
| 6 | 50–60 ms | P2\* | Entry found, variable read, response handed over |

**Design B: the position is remembered.** The first question needs two calls. The other two are answered in the same call.

CanTp runs every 5 ms (invented), so it adds up to 5 ms. The frame takes 0.2 ms:

| Way | Calls | Answer on the bus | `78` first? |
|---|---|---|---|
| Design A | 6 | 50.2 to 65.2 ms | yes |
| Design B | 2 | 10.2 to 25.2 ms | no |
| DID with its own read function | 1 | 0.2 to 15.2 ms | no |

`7F 22 78` means "request received, response pending". The tester waits for the real answer.

#### 4. Elsewhere

In a pure AUTOSAR design each DID has a data element, and Dcm calls a runnable of a component through the RTE. There is no central signal list. The
price is more configuration for each DID. On Ethernet, DoIP takes the place of CanTp.

**Related**
- [04 · Fault to DTC to tester](04_fault_to_dtc_to_tester.md): the same service way with another data source
- [02 · CAN signal bus to application](02_can_signal_bus_to_application.md)
- [CAN transport layer](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md)
- [Cross-core communication](../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
