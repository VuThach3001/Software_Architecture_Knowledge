---
id: ar-communication-stack-n-08-can-transport-layer
title: CAN transport layer
kind: concept
packages: [NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANTransportLayer, section: "2, 7.1.2, 7.2, 7.3.1, 7.3.2, 7.3.3, 7.3.6, 7.3.8, 9.4, 9.5, 10.2.5, 10.2.8" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.1.1, 7.1.2" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp.c" }
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp_Prv.c" }
    - { package: NeoComPtc, path: "NeoComPtc/CanTp/CanTp_Prv.h" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.h" }
    - { package: configuration_output, path: "_neoout/PduR_CanTp.h" }
status: reviewed
---

# Cornell Notes

## Topic: CAN transport layer

### Cue Column
- How can one request occupy several CAN frames?
- Who decides when another block can be sent?
- Which callback supplies the next segment?
- What is each peer waiting for when a transfer stalls?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant A as Sender
  participant B as Receiver
  A->>B: First frame · 6 data bytes of 24
  B-->>A: Continue to send · block size 2
  A->>B: Consecutive frame · 7 bytes
  A->>B: Consecutive frame · 7 bytes
  Note over A,B: 20 bytes delivered, block exhausted
  B-->>A: Continue to send · block size 2
  A->>B: Last consecutive frame · 4 bytes
  Note over B: Reassembled length reaches 24
```
*Count payload bytes only on the forward arrows. The two reverse frames let the receiver control the rate at which it accepts data.*

A diagnostic service has 24 bytes to return. Its caller made one request, yet a trace of a successful
response can show six CAN frames moving in two directions. The CAN transport layer (CanTp) lets the upper
layer work with one message while the two endpoints manage smaller transfers.

The message that CanTp accepts for transport is a network layer service data unit (N-SDU). A network
layer protocol data unit (N-PDU) carries protocol information and, for a data frame, some or all of that
message. Keep the two lengths separate. A 24-byte N-SDU is quite possible on a link where each N-PDU is
limited to eight bytes.

##### Decide whether segmentation is necessary

Assume Classic CAN with eight data bytes available per frame, normal addressing and a point-to-point
transfer. The addressing format matters because some alternatives use a byte in the data field for
addressing. For the short messages considered here, normal addressing leaves the following space.

| Frame | Role in this example | Message bytes |
|---|---|---|
| Single frame (SF) | Carries the message in one frame | Up to 7 |
| First frame (FF) | Starts a segmented transfer and announces total length | 6 |
| Consecutive frame (CF) | Continues the message with a sequence number | Up to 7 |
| Flow control (FC) | Tells the sender whether and how to continue | 0 |

An eight-byte application message already needs segmentation under these assumptions. The single frame
spends one byte on protocol control information. With a first frame, two bytes go to the short length
format used in the example. Each consecutive frame then needs one control byte. Even if padding fills the
final frame, CanTp forwards only useful message bytes to the upper layer.

##### Follow the buffer requests

On transmission, the PDU Router (PduR) asks `CanTp_Transmit` to send an N-SDU. For a connection without
metadata, CanTp takes the total length from this request and calls `PduR_CanTpCopyTxData` for the bytes
of each segment. The upper layer must keep the requested data available throughout the transfer. Reusing
the buffer as soon as the initial request returns could mix two responses.

CanTp submits each data frame to the CAN interface. A lower-layer confirmation concerns one frame. The
transport result reaches PduR through `PduR_CanTpTxConfirmation` when the whole transfer succeeds or
fails. A log that stops after the first successful frame confirmation therefore leaves the status of the
response unresolved.

On reception, the first or single frame leads to `PduR_CanTpStartOfReception`. CanTp checks the buffer
response and available capacity. It uses `PduR_CanTpCopyRxData` to deliver received data and
`PduR_CanTpRxIndication` to report the outcome. A receiver also checks the sequence number of each
consecutive frame. A wrong sequence number ends the reception with an error, even if the buffer still has
room.

##### Read the pause in a trace

A **nonzero block size** from the receiver limits how many consecutive frames the sender may transmit
before needing further permission. With a block size of two, two consecutive frames use the entire grant.
The first frame sits outside this count. The receiver's **minimum separation time** sets a lower bound on
spacing between consecutive frame transmissions. A sender can obey the block size and still send the
frames too close together.

| If the trace stops here | What the local endpoint is waiting for |
|---|---|
| Sender has confirmation of the first frame | Flow control from the peer, monitored by `N_Bs` |
| Receiver has confirmation of its continue-to-send frame | A consecutive frame, monitored by `N_Cr` |
| Sender requested data and the upper layer is busy | Availability of the segment within `N_Cs` |

A receiver with temporary buffer pressure can ask the sender to wait. After a wait frame the sender again
monitors the time until the next flow control frame. An overflow response ends the transmission.
Distinguishing those outcomes helps explain why one trace contains a pause and another ends with a
failure.

#### 2. In the Reference Package

In the reference package, `_neoout/CanTp_Cfg.h` sets the maximum N-PDU length and holds the switch for CAN
FD support. Inspect `CanTp_Cfg.c` for the configured connections. In `NeoComPtc/CanTp`, start at
`CanTp_Transmit` and `CanTp_RxIndication` in `CanTp.c`. Follow the copy requests in `CanTp_Prv.c` to the
interfaces declared in `_neoout/PduR_CanTp.h`. The eight-byte limit used here comes from Classic CAN.
The message length and block size in the exercise are illustrative.

#### 3. Worked Example

Return to the 24-byte response. Assume every frame arrives in order, all buffers are available and the
receiver grants two consecutive frames at a time.

1. The first frame carries six bytes. Eighteen remain.
2. The receiver grants a block. Two consecutive frames carry fourteen bytes. Four remain.
3. The sender needs another grant because the first block is exhausted. It sends the four remaining bytes in one consecutive frame.

That gives four data frames and two flow control frames. Now shorten the message to 20 bytes. Six plus
fourteen completes it at the end of the first block. The second grant and the last data frame both
disappear. A reduction of four message bytes saved two frames on this particular route.

If the 24-byte transfer stalls after byte 20, first look for the second grant on the reverse path. Check
whether the receiver could accept the remaining bytes and whether the sender saw the grant before its
timeout.

#### 4. Elsewhere

A CAN FD configuration can offer more data bytes per frame and uses additional length rules. Recalculate
the capacity from the configured link length, addressing and protocol fields before carrying these
numbers across. The distinction between a frame confirmation and the complete transport result still
applies.

**Related**
- [03 · PDU Router](03_pdu_router.md)
- [04 · CAN interface](04_can_interface.md)
- [09 · I-PDU multiplexer and Large Data COM](09_ipdu_multiplexer_and_large_data_com.md)
- [Reference package · Transport and Measurement Protocols](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
