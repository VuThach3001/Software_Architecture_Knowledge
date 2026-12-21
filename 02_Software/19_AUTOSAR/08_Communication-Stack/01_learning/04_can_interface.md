---
id: ar-communication-stack-n-04-can-interface
title: CAN interface
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANInterface, section: "7.2, 7.3, 7.4, 7.7, 7.9, 7.10, 7.11, 7.12, 7.13, 7.14, 7.18, 7.19, 7.20, 7.21, 7.22, 8.3.6, 8.4.2, 8.4.3, 10.1.5, 10.1.6" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Transmit.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_RxIndication.c" }
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: CAN interface

### Cue Column
- How does a PDU handle lead to a CAN identifier?
- What happens when the driver is busy?
- When can a confirmation occur without a frame?
- Why can a visible frame fail to reach PduR?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant R as PduR
  participant I as CanIf
  participant D as CAN driver
  R->>I: CanIf_Transmit · PDU 17
  Note over I: Resolve CAN ID 0x321 and transmit handle
  I->>D: Can_Write · handle and frame data
  D-->>I: E_OK
  I-->>R: E_OK
  Note over D: Transmission completes
  D->>I: CanIf_TxConfirmation
  I->>R: PduR_CanIfTxConfirmation
```
*An online transmit path with direct data provision. The request returns before the driver reports completion.*

The PDU Router (PduR) asks to send PDU 17. A bus analyzer shows a frame with identifier `0x321`. The
**CAN interface** (CanIf) provides the configuration that lets you connect those two observations. It
also determines which CAN driver resource to use and where to send the result.

CanIf sits between upper modules and the CAN driver. At this boundary you need to distinguish three
identifiers. One selects a software entry, one appears on the bus and one selects a hardware resource.
The same payload passes through all three decisions.

##### Trace a static transmit PDU

Assume a started controller, an online channel and an ordinary Classic CAN frame with a fixed identifier.
Begin with the `TxPduId` argument of `CanIf_Transmit`. Use it to find the configured transmit link layer
PDU (L-PDU).

| Item | Example | Where to follow it |
|---|---|---|
| CanIf transmit PDU ID | 17 | `CanIfTxPduId` in the transmit configuration |
| CAN identifier | `0x321` | `CanIfTxPduCanId` and the configured identifier type |
| Hardware transmit handle (HTH) | A shared transmit object | `CanIfTxPduBufferRef` through the buffer configuration to the HTH |

Even a buffer configured with zero storage can supply the link to the HTH. Follow that reference before
concluding that a PDU has no transmit resource. Also check whether the identifier is static. A dynamic
transmit PDU can use an identifier that changes during operation.

For direct data provision, CanIf calls `Can_Write` with the HTH and a description of the frame to send.
That description includes the CAN identifier, length, payload pointer and a software handle. The driver
uses the software handle to identify the transmission when calling `CanIf_TxConfirmation`. CanIf can then
select the upper module that should receive the confirmation.

##### Interpret a busy driver

A driver can return `CAN_BUSY` when it cannot take the request immediately. Check whether transmit
buffering is enabled and whether this PDU has a usable buffer. If CanIf stores the request successfully,
it can return `E_OK` to the caller even though the hardware has yet to take the data.

Consider two requests for the same directly supplied transmit PDU. The first carries a speed of 71 km/h
and waits in a CanIf buffer. A second request carries 72 km/h while the driver still returns `CAN_BUSY`.
CanIf replaces the already buffered data for that PDU. When the hardware becomes available, the pending
message carries 72 km/h. Counting accepted calls would overestimate the number of distinct samples on the
wire.

##### Check both kinds of mode

The controller mode describes the hardware controller's operating state. The PDU channel mode controls
which communication CanIf allows. A started controller alone gives an incomplete picture.

In `CANIF_TX_OFFLINE`, the receive path can stay active while CanIf refuses transmit requests. In
`CANIF_TX_OFFLINE_ACTIVE`, CanIf can simulate successful transmission by calling the upper confirmation
service immediately without submitting the request to the driver. This makes the mode an important part
of the evidence when a confirmation appears in software and the analyzer records nothing.

##### Follow a received frame

A CAN driver reports a reception with `CanIf_RxIndication`. The mailbox information identifies the
controller, hardware receive handle (HRH) and received CAN identifier. The accompanying PDU information
describes the payload and length.

A FullCAN receive object handles a single identifier. A BasicCAN object can accept a range of
identifiers. That range may be broader than the configured messages the ECU needs. Software filtering in
CanIf can narrow the selection using the HRH and CAN identifier.

Next, check whether data length validation is enabled globally and for this receive PDU. The configured
length acts as a minimum. A shorter payload fails the check. A longer one passes this check and CanIf
reports the received length to the upper layer. Finally, follow the configured receive callback to find
the recipient. A message intended for a transport protocol can take a different path from one delivered
to PduR.

#### 2. In the Reference Package

In the reference package, look for `Can_Write` and the `CAN_BUSY` case in
`NeoCanStack/CanIf/CanIf_Transmit.c`. On the receive side, `CanIf_RxIndication.c` uses `Can_HwType` and
`PduInfoType` to represent the hardware context and payload information. In `_neoout/CanIf_PBcfg.c`,
locate the references to `PduR_CanIfRxIndication` and `PduR_CanIfTxConfirmation`. These give you two
different callbacks to follow when comparing an incoming frame with a completion reported for an outgoing
one.

#### 3. Worked Example

A test receiver expects at least six bytes on `0x321`. Software filtering accepts the identifier and
length checking is enabled. A test sender supplies just `0x20` and `0x1C`. Those bytes are enough to
represent the example speed of 72 km/h, yet the entire two-byte payload fails the six-byte minimum. The
speed never reaches PduR.

Repeat with a valid eight-byte test payload that keeps those first two bytes and supplies the remaining
fields. The length check now passes. Check the receive callback for a reported length of eight bytes. The
exercise isolates the effect of message length while keeping the speed value constant.

#### 4. Elsewhere

A network adapter can pass an incoming packet through a hardware filter before software inspects it. An
external packet capture and a log at the final application observe different stages. A useful test
records the same packet at each stage to locate the first rejection.

**Related**
- [03 · PDU Router](03_pdu_router.md)
- [05 · CAN driver and transceiver](05_can_driver_and_transceiver.md)
- [06 · CAN state manager](06_can_state_manager.md)
- [Reference package · CAN Stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
