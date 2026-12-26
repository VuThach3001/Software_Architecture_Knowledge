---
id: ar-communication-stack-n-01-pdu-concept-and-stack-overview
title: PDU concept and stack overview
kind: concept
packages: [configuration_output, NeoComServices, NeoCanStack]
sources:
  spec:
    - { release: R19-11, document: TPS_SystemTemplate, section: "6.2, 6.3, 6.6" }
    - { release: R19-11, document: SWS_CommunicationStackTypes, section: "8.1.1, 8.1.2, 8.1.3" }
    - { release: R19-11, document: SWS_COM, section: "7.3.3, 7.8" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.1, 7.1.2" }
    - { release: R19-11, document: SWS_CANInterface, section: "7.9, 7.10, 7.12" }
    - { release: R19-11, document: SWS_CANDriver, section: "7.5" }
    - { release: R19-11, document: SWS_CANTransportLayer, section: "2, 7.3" }
    - { release: R19-11, document: SWS_FlexRayInterface, section: "7.6.1" }
  code:
    - { package: configuration_output, path: "_neoout/EcuC_Model_Export.arxml" }
    - { package: configuration_output, path: "_neoout/Com_Model_Export.arxml" }
    - { package: NeoComServices, path: "NeoComServices/Com/Com_SendIpdu.c" }
    - { package: configuration_output, path: "_neoout/Com_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_Cfg_SymbolicNames.h" }
    - { package: configuration_output, path: "_neoout/PduR_Com_Up.h" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.h" }
    - { package: configuration_output, path: "_neoout/PduR_CanIf.h" }
    - { package: configuration_output, path: "_neoout/CanIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Transmit.c" }
status: reviewed
---

# Cornell Notes

## Topic: PDU concept and stack overview

### Cue Column
- What changes as a signal becomes a frame?
- Why can one payload have several PDU identifiers?
- What does a length of eight count?
- How far can a successful transmit request be traced without a bus capture?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant C as Com
  participant R as PduR
  participant I as CanIf
  participant D as CAN driver
  Note over C: A packed I-PDU is due
  C->>R: PduR_ComTransmit with source handle
  R->>I: CanIf_Transmit with destination handle
  I->>D: Can_Write with hardware object and CAN data
  D-->>I: Write accepted
  I-->>R: Request accepted
  R-->>C: Request accepted
  Note over I,D: Later, after successful transmission
  D->>I: CanIf_TxConfirmation
```
*On this direct path the request goes down the stack. The driver reports completion separately, after returning from the write.*

A display shows the wrong wheel speed. The sender reports 72 km/h, the bus monitor shows an identifier of
`0x321`, and the debugger stops in a routing function with an argument of 5. All three numbers can
describe the same exchange. The first is a measurement, the second identifies a frame on a CAN channel,
and the third could be a local software handle. To connect them, start with what each layer owns.

##### From a quantity to a layout

A **signal** carries one item of information. To send a wheel speed, the designer chooses an encoding, a
field width and a location. The application might work in physical units while the network represents
speed as an unsigned count. The system model describes that network representation and the mapping of an
interaction layer signal into a payload.

A **protocol data unit** (PDU) is a unit of communication at a particular layer. In AUTOSAR Classic, Com
can pack several signals into an **interaction layer PDU** (I-PDU). If a speed and a validity flag share
that payload, the two fields need distinct bit positions. Check that they fit within the configured
length and leave room for any update bits.

A **frame** describes the layout sent on a communication medium. A frame triggering associates the layout
with a channel and the means of identifying it there. For the simple Classic CAN route here, one PDU maps
to one frame carrying up to eight data bytes. FlexRay can pack several PDUs into one frame.

| Question about the example | Where to look |
|---|---|
| Which bits encode speed? | Signal mapping into the I-PDU |
| When is the payload due? | Com transmission mode and timing |
| Which module receives the request? | PDU Router source and destinations |
| Which CAN identifier and controller apply? | CanIf transmit configuration and hardware mapping |

##### Read the request at a module boundary

A layer calls the data it receives for transport a **service data unit** (SDU). What the upper layer
treats as its completed PDU can be the payload of the lower layer. This change of viewpoint matters when
reading `PduInfoType`. Its `SduDataPtr` points to the payload, `SduLength` counts payload bytes and
`MetaDataPtr` can point to associated information such as addressing data. A length of eight says how
many payload bytes the request describes. It says nothing about the time needed to send the complete
frame.

The caller supplies a PDU identifier separately. Read it in the context of the called module and the
operation. For example, Com passes a source handle to the PDU Router (PduR). PduR uses that handle to
find a destination and passes the configured destination handle to the CAN interface (CanIf). The two
integers can differ even when the eight payload bytes pass through unchanged.

CanIf selects the hardware transmit object and calls the CAN driver. In the successful path above, the
driver accepts the request and later reports completion. A breakpoint at the successful return from the
original call still leaves two questions open. Did the frame reach the bus? Did the intended consumer use
the new speed?

##### Keep the route and the data separate

A routing error can deliver correctly encoded bytes to the wrong destination. A packing error can put
incorrect bytes on the intended route. Diagnose those failures independently. First check the channel and
frame identifier. Then compare the raw data bytes at successive boundaries. Finally apply the agreed
scaling and check the receiver's interpretation of the validity flag.

> [!TIP]
> Record the module, API, direction and local handle together. A search for the number alone can lead to an unrelated entry in a different table.

#### 2. In the Reference Package

In the reference package, every `ComPduIdRef` target in `_neoout/Com_Model_Export.arxml` is a PDU path in
`EcuC_Model_Export.arxml`. The same export states the direction of each Com I-PDU.

Real numbers of a network belong to its owner. So follow one PDU of a small **invented** project with two
send I-PDUs: `Demo_Cmd` goes to CAN and `Demo_Status` goes to FlexRay. Find the PduR source handle of
`Demo_Cmd` in `Com_PBcfg.c` and resolve it through `PduR_Cfg_SymbolicNames.h`. In `PduR_PBcfg.c`, the Com
transmit map selects one routing row for each of the two handles. One row selects CanIf directly. Use
the function index from `PduR_PBcfg.h` to look up the transmit function in `PduR_PBcfg.c`, then resolve
the alias in `PduR_CanIf.h`. The destination handle must resolve in `CanIf_Cfg.h` and appear in the
transmit configuration in `CanIf_PBcfg.c`.

For the code path, follow `PduR_ComTransmit` in `Com_SendIpdu.c` and the dispatch lookup in
`PduR_Com_Up.h`. The CanIf function mapping leads to `CanIf_Transmit`, where the driver call is
`Can_Write`. This establishes a configured route. A count of frames actually sent would require runtime
observations.

#### 3. Worked Example

Use an illustrative eight-byte Classic CAN payload with identifier `0x321`. Put speed in bytes 0 and 1,
least significant byte first, at 0.01 km/h per count with zero offset. Put a validity flag in bit 0 of
byte 2. Assume the other bits are zero.

![Wheel speed becomes a packed I-PDU, follows a local route and reaches the CAN controller](assets/01_pdu_concept_and_stack_overview-transmit.svg)
*The bytes stay together as the software handles change. Find the frame by CAN identifier, then compare its data with the original payload.*

At 72 km/h the raw value is 7200, or `0x1C20`. With validity set, the payload begins `20 1C 01`. Suppose
the router receives handle 5 and forwards the request under CanIf handle 17. Search the bus trace for
`0x321` on the selected channel. Check the first three bytes, then compare the speed with the receiver's
decoded value. Neither 5 nor 17 needs to appear in the payload.

#### 4. Elsewhere

A long diagnostic message can reach the CAN transport layer through PduR. The transport layer divides it
across several frames and manages their sequence. In that case, seeing the first frame establishes only
the start of the exchange. The same method still works if you record which layer's length and identifier
you are looking at.

**Related**
- [02 · Com](02_com.md)
- [03 · PDU Router](03_pdu_router.md)
- [08 · CAN transport layer](08_can_transport_layer.md)
- [RTE API](../../04_RTE/01_learning/02_rte_api.md)
- [Software components and the VFB](../../03_Software-Components-and-VFB/README.md)
- [Reference package · Com Services](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/04_Com-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
