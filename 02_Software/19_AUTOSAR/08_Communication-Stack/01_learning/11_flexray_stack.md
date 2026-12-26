---
id: ar-communication-stack-n-11-flexray-stack
title: FlexRay stack
kind: concept
packages: [configuration_output, NeoFrStack]
sources:
  spec:
    - { release: R19-11, document: SWS_FlexRayInterface, section: "7.2, 7.6.1, 7.6.4, 7.6.5, 7.6.6, 8.3.18" }
    - { release: R19-11, document: SWS_FlexRayDriver, section: "8.4.11, 8.4.14" }
    - { release: R19-11, document: SWS_FlexRayStateManager, section: "7.2, 7.3" }
    - { release: R19-11, document: SWS_FlexRayNetworkManagement, section: "7.1" }
  code:
    - { package: configuration_output, path: "_neoout/FrIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/FrIf_PBcfg.c" }
    - { package: NeoFrStack, path: "NeoFrStack/FrIf/FrIf_Transmit.c" }
    - { package: NeoFrStack, path: "NeoFrStack/Fr/Fr.c" }
    - { package: NeoFrStack, path: "NeoFrStack/FrSM/FrSM.c" }
    - { package: NeoFrStack, path: "NeoFrStack/FrNm/FrNm.c" }
status: reviewed
---

# Cornell Notes

## Topic: FlexRay stack

### Cue Column
- When does FrIf obtain the payload bytes?
- How does a job relate to a frame slot?
- What does an update bit tell the receiver?
- Which observation distinguishes an accepted request from a transmitted frame?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant U as Upper layer
  participant I as FlexRay Interface
  participant D as FlexRay Driver
  U->>I: FrIf_Transmit
  I-->>U: E_OK
  Note over I: Decoupled transmission job
  I->>U: TriggerTransmit
  U-->>I: Supply current payload
  I->>D: Fr_TransmitTxLPdu
  D-->>I: E_OK
  Note over D: Controller transmits in assigned slot
  Note over I: Confirmation job
  I->>D: Fr_CheckTxLPduStatus
  D-->>I: Status is FR_TRANSMITTED
  I->>U: Successful transmit confirmation
```
*One successful decoupled transmission with confirmation enabled. The request, payload collection, bus slot and status check can occur at four different times.*

A controller requests transmission of a position reading at 1 ms. The value changes at 2 ms and the
assigned frame appears on the bus at 4 ms. Which reading should the receiver expect? The answer depends
on when the FlexRay Interface (FrIf) obtains the bytes and how the upper layer stores them.

##### Place software work on the cluster clock

A FlexRay cluster shares a global time reference. A communication cycle gives the repeating time
structure, and a macrotick is a unit of time within that structure. A frame's slot tells the
communication controller when it may use the bus. Software also needs time to prepare a transmit buffer
or read a receive buffer without conflicting with the controller.

FrIf defines a job list for each cluster. A job identifies a communication cycle, a macrotick offset
within that cycle and an ordered set of communication operations. One operation might prepare a frame for
transmission. Another might fetch a received frame or check the outcome of an earlier transmission. **The
job time tells you when software accesses the controller.** Look up the frame's slot separately to
establish the corresponding bus time.

The job list execution function checks global time against the scheduled job start. If it cannot read the
time or the delay exceeds `FrIfMaxIsrDelay`, FrIf treats the list as out of synchronization. On the
normal path it advances the job pointer, sets the absolute timer for the next job and executes the
current operations. An interrupt arriving late can therefore matter even when the application produced
the data on time.

##### Follow a transmit request

The upper layer identifies a protocol data unit (PDU) by its transmit handle. FrIf uses configuration to
find the corresponding controller and link-layer PDU (L-PDU). Several upper-layer PDUs can occupy
different regions of one frame. Their mapping determines where the interface places their bytes.

| Buffer access | When FrIf obtains the payload | Frame layout |
|---|---|---|
| Decoupled | During a scheduled operation via a trigger-transmit callback | Can pack several PDUs |
| Immediate | During the call to `FrIf_Transmit` | One PDU at the start of the payload, with no update bit |

On the decoupled path a pending request counter records how many requests await service. It holds no
historical copies of the payload. At the job, FrIf can ask the upper layer for data for each pending PDU.
A producer that supplies its latest value can therefore deliver a newer sample than the one available at
request time. A producer that keeps a queue of samples could supply an older sample instead.

Immediate access lets FrIf call the driver in the request's own context. The controller still has to
transmit in accordance with its configured bus schedule. For either access method, `E_OK` from
`FrIf_Transmit` establishes acceptance. A confirmation operation can later call `Fr_CheckTxLPduStatus` to
determine whether the controller transmitted the frame. The receiving application may have further work
to do before it consumes a value.

##### Check freshness and communication state

Imagine a frame containing a fast position reading and a slow limit setting. With an update bit
configured for each PDU, the receiver can distinguish a new position from an unchanged limit setting in
the same frame. The bit indicates an update to that PDU. An update can carry the same numeric value as
before. FrIf can store received data for a later indication or receive and indicate in one operation.

If requests fail across many frames, check cluster state first. FrIf rejects transmission while offline.
The FlexRay State Manager (FrSM) manages startup and shutdown for each cluster through FrIf. FlexRay
Network Management (FrNm) coordinates the need to keep the network awake among nodes. A local application
finishing its work leaves other nodes free to continue voting to stay awake.

#### 2. In the Reference Package

In the reference package, `_neoout/FrIf_Cfg.h` sets the number of transmit and receive I-PDUs and the
maximum number of PDUs per frame. Use `_neoout/FrIf_PBcfg.c` to inspect the configured callbacks. With an
**invented** maximum of four, a particular frame may still carry a single PDU. The maximum alone tells
you little about how full a frame is.

Start at `NeoFrStack/FrIf/FrIf_Transmit.c` for the request interface. In `NeoFrStack/Fr/Fr.c`, locate
both `Fr_TransmitTxLPdu` and `Fr_CheckTxLPduStatus`. For a startup investigation, follow
`FrIf_StartCommunication` and `FrIf_GetPOCStatus` in `NeoFrStack/FrSM/FrSM.c`. Compare those calls with
the separate network management processing in `NeoFrStack/FrNm/FrNm.c`.

#### 3. Worked Example

Return to the position reading. Assume a decoupled job runs at 3 ms, the upper layer always supplies the
latest sample and the slot starts at 4 ms. At 1 ms the producer requests transmission with a reading of
12 degrees available. At 2 ms the stored value changes to 14 degrees.

The callback at 3 ms supplies 14 degrees. With successful preparation and transmission, the reading is
two milliseconds old at slot start. A further change to 16 degrees at 3.5 ms misses the collection point.
Even though that update precedes the bus slot, the prepared frame still carries 14 degrees. To reproduce
the result, record the callback data as well as the request and slot timestamps.

#### 4. Elsewhere

A periodic logging service can queue complete records or count requests to read a shared value later.
Give it two different samples before its next activation. Inspecting the recorded values along with their
capture times reveals whether both samples survived. A count of two requests alone leaves that question
open.

**Related**
- [03 · PDU Router](03_pdu_router.md)
- [07 · Network management](07_network_management.md)
- [10 · LIN stack](10_lin_stack.md)
- [Communication manager](../../07_Mode-Management/01_learning/03_communication_manager.md)
- [Reference package · Other Buses](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
