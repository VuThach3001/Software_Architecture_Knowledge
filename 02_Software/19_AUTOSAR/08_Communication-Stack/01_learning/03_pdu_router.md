---
id: ar-communication-stack-n-03-pdu-router
title: PDU Router
kind: concept
packages: [configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_PDURouter, section: "7.1, 7.1.1, 7.1.2, 7.1.3, 7.4, 7.5, 7.6, 10.2.5, 10.2.6, 10.2.7, 10.2.8" }
  code:
    - { package: configuration_output, path: "_neoout/PduR_Com.h" }
    - { package: configuration_output, path: "_neoout/PduR_CanIf.h" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: PDU Router

### Cue Column
- What identifies a routing path?
- Why can one payload have several handles?
- Which result comes back immediately?
- What can stop just one destination?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant C as Com
  participant R as PduR
  participant I as CanIf
  C->>R: PduR_ComTransmit · handle 5
  R->>I: CanIf_Transmit · handle 17
  I-->>R: E_OK
  R-->>C: E_OK
  Note over R,I: Later, transmission completes
  I->>R: PduR_CanIfTxConfirmation · handle 9
  R->>C: Com_TxConfirmation · handle 3
```
*One illustrative transmit route with confirmation enabled. Each call shows only the handle that the receiving module uses to look up its entry.*

A debugger shows Com sending payload bytes `0x20` and `0x1C` with handle 5. The same bytes reach the CAN
interface with handle 17. Was there a mix-up? Both calls can be correct. The **PDU Router** (PduR)
connects modules that each have their own way to identify a protocol data unit (PDU).

A source can feed several destinations. Each configured `PduRRoutingPath` entry pairs one source
reference with one destination reference. For an ordinary interaction layer PDU (I-PDU), PduR forwards
the payload intact and translates the identifier for each destination. It can do this without knowing
whether those two bytes carry a wheel speed or a temperature. The signal layout matters to Com. The route
matters to PduR.

##### Read a handle from the callee's perspective

A handle is a local lookup key. Write down the API that receives it before trying to resolve the number.
For the direct, single-destination example in the diagram, follow the request down through the stack,
then trace the confirmation back up.

| Call | Who interprets the handle? | What does it select here? |
|---|---|---|
| `PduR_ComTransmit` | PduR | Source entry 5 for a request from Com |
| `CanIf_Transmit` | CanIf | Transmit PDU 17 |
| `PduR_CanIfTxConfirmation` | PduR | Entry 9 for a confirmation from CanIf |
| `Com_TxConfirmation` | Com | Transmitted I-PDU 3 |

The four values can differ. They could also happen to coincide. To demonstrate the connection, find the
`PduRRoutingPath` in the configuration. Follow its references to `PduRSrcPdu` and `PduRDestPdu`, then
resolve their PDU references. Look up the selected destination in the receiving module's configuration. A
search for the number 5 in every table could easily land on an unrelated row.

##### Distinguish the return from the callback

In this example, Com provides the data with its request. PduR forwards the call to CanIf and passes the
return value back to Com. The router keeps no transmit queue for this local upper-layer request. An
`E_OK` return means the lower module accepted the request. To find out what happened later, trace the
confirmation path separately.

Check how the lower layer obtains the bytes before placing a breakpoint. With trigger transmit, the lower
layer can request the data when it needs them. PduR then forwards that request up to the provider.
Looking only at the original downward call could miss the moment when the actual data are supplied.

For a **multicast** transmit request, a single success among several destinations is enough for PduR to
return `E_OK`. If the requirement concerns one particular network, inspect the return value for that
destination. A successful result at Com alone cannot tell you which branch accepted the request.

##### Follow reception in its own direction

Suppose a different ECU receives the speed message through CanIf. The interface calls
`PduR_CanIfRxIndication` with a configured receive handle and the received data. PduR looks up its
receive route and can call `Com_RxIndication` with the handle Com expects. This is a new arrival at the
receiving ECU. The earlier transmit confirmation belongs to the sending ECU.

A **gateway** can also route received data to an outgoing interface. Here the router may need storage.
For example, an outgoing interface could request the bytes later, after the incoming call has returned.
Check the buffering policy for that destination before assuming that every arrival will still be
available.

##### Check whether the destination is enabled

PduR must be online to route requests. Once initialized, it can also control individual destinations
through routing path groups. Grouping destinations lets one network stop receiving a multicast message
while another continues. If all destinations for a transmit request are disabled, the call returns
`E_NOT_OK`.

> [!TIP]
> A missing function breakpoint can have a simpler explanation. With zero-cost operation, generated macros can connect modules directly. Inspect the generated header to see how the call is implemented in that build.

#### 2. In the Reference Package

In the reference package, start in `_neoout/PduR_Com.h` and locate `PduR_ComTransmit`. Then check
`_neoout/PduR_CanIf.h` for `PduR_CanIfRxIndication` and `PduR_CanIfTxConfirmation`. These names
distinguish a local transmit request, a received payload and a transmission result.

Follow the generated aliases `PduR_RF_CanIf_Transmit_Func` and `PduR_RF_Com_RxIndication_Func` from
`_neoout/PduR_PBcfg.c` to the CanIf and Com headers respectively. They resolve to `CanIf_Transmit` and
`Com_RxIndication`. The two functions serve different directions. To establish a particular connection,
follow the selected table entries for that direction.

#### 3. Worked Example

A test ECU sends one speed I-PDU to two enabled interface destinations. The first accepts the request and
the second rejects it. Com records `E_OK`, yet the test equipment on the second network sees no update.

Record each lower-layer return alongside the destination handle. The successful first call explains the
combined result. Now investigate why the second destination rejected its request. Changing the encoding
of 72 km/h would leave that rejection unexplained.

Repeat with the first destination disabled through its routing path group. If the second still rejects
the request, no destination accepts it and the combined result becomes `E_NOT_OK`.

#### 4. Elsewhere

A print service can assign one job number while each printer assigns its own queue number. When a printer
reports completion, the service uses its mapping to identify the original job. Checking the queue number
without the printer's identity would make a poor way to trace a missing copy.

**Related**
- [02 · Com](02_com.md)
- [04 · CAN interface](04_can_interface.md)
- [08 · CAN transport layer](08_can_transport_layer.md)
- [Reference package · Com Services](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/04_Com-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
