---
id: ecu-bsw-com-services-n-05-ipdu-multiplexer-and-large-data-com
title: IPDU multiplexer and large data com
kind: concept
packages: [NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IPDUMultiplexer, section: "7.2.1, 7.2.5, 7.3" }
    - { release: R19-11, document: SWS_LargeDataCOM, section: "7.3, 7.4, 7.5" }
  code:
    - { package: configuration_output, path: "_neoout/IpduM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/IpduM_PBcfg.c" }
    - { package: NeoComServices, path: "IpduM/IpduM_RxIndication.c" }
    - { package: NeoComServices, path: "IpduM/IpduM_MainFunctionRx.c" }
    - { package: configuration_output, path: "_neoout/LdCom_PBcfg.c" }
    - { package: NeoComServices, path: "LdCom/LdCom_Receive.c" }
status: draft
---

# Cornell Notes

## Topic: IPDU multiplexer and large data com

### Cue Column
- How can four CAN PDUs become 74 PDUs inside the ECU?
- What does IpduM pass on when a selector value is not configured?
- Which data goes to the RTE without ever being a Com signal?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["One CAN PDU, 8 bytes"]
  S{"Selector value"}
  D1["Dynamic part, layout 0"]
  D2["Dynamic part, layout 1"]
  ST["Static part"]
  C["Com: separate PDUs"]
  P --> S
  S -->|"0"| D1
  S -->|"1"| D2
  P --> ST
  D1 --> C
  D2 --> C
  ST --> C
  classDef srv fill:#e6d9ff,color:#302448
  class P,S,D1,D2,ST,C srv
```
*The selector says which layout the changing part has. The static part is always the same.*

IpduM and LdCom solve two size problems.

**IpduM** helps when a PDU is too small. One PDU id carries different contents, one after the other. A
few bits, the *selector*, tell which content it is. Each content becomes a PDU of its own in the
receiver.

**LdCom** helps when the data is one large block. Such a block has no signals to unpack. LdCom passes it
between the RTE and PduR and leaves the content alone.

#### 2. In the Reference Package

##### IpduM only receives

`IpduM_Cfg.h` shows a very small use of the module. The receive path is on. The send path is off. All
container functions are off, in both directions.

The tables in `IpduM_PBcfg.c` describe four multiplexed PDUs. All four come from the CAN sub-bus, have
8 bytes and use little-endian order.

| Multiplexed PDU | Dynamic layouts | Static part | PDUs given to Com |
|---|---|---|---|
| A | 5 | no | 5 |
| B | 32 | yes | 33 |
| C | 32 | yes | 33 |
| D | 2 | yes | 3 |
| **Sum** | **71** | **3** | **74** |

*The letters are mine. Counted from the table rows.*

So 74 of the 267 receive PDUs of Com are pieces of only four PDUs on the wire. That is more than one in
four. Keep it in mind when you compare the number of Com PDUs with the number of CAN frames.

##### What the code does with one reception

`IpduM_RxIndication.c` works through these steps:

1. Read the selector bits.
2. Search the list of upper PDUs from the start until the selector matches. A static part is the first
   entry of its list, so the search always passes it.
3. Copy the dynamic part into the buffer of that upper PDU.
4. Call PduR with the id of the upper PDU. PduR calls Com.
5. If there is a static part, copy it and report it in the same way.

All of this runs in the context of the caller. For CAN that is the receive interrupt on core 2. The
search is linear, so a match at the end of a list with 33 entries costs more steps than a match near the
start. Each upper PDU has its own buffer. Two layouts never overwrite each other here.

**A selector without a table entry** ends the search without a match. The dynamic part is not passed on. The
static part is still delivered. The standard asks for the same behaviour (§7.2.5).

##### Main functions without work

IpduM has a receive and a send main function, and the FlexRay job tasks call both. Their job is the
handling of containers. Containers are off, so after the preprocessor only an initialisation check is
left. The calls are in the task list and do no work.

| Question | The standard says | This package does |
|---|---|---|
| Multiplexed PDUs | Send and receive | Receive only |
| Container PDUs (§7.3) | Several PDUs in one, each with a header | Not used |
| Main functions | For work outside the direct calls | Called by tasks, nothing to work on |

##### LdCom: two PDUs, straight to the RTE

LdCom has exactly two PDUs, one sent and one received. Both use the FlexRay transport protocol. The
receive length is configured as 512 bytes.

`LdCom_PBcfg.c` is short. For each PDU it stores function pointers, and these pointers are **RTE
callbacks**. For the received PDU there are three: start of reception, copy data, and reception finished.
The sent PDU has two: copy data and transmit confirmation. The table names no data buffer, because LdCom
has none. The bytes go directly between the transport protocol and the RTE side.

This is worth a second look. Note 01 showed that the vehicle layer carries almost all Com signals. The
LdCom data goes the other way: PduR, LdCom, RTE, software component. No signal layer is involved.

| Property | Com signal | LdCom PDU |
|---|---|---|
| Unit | Bits inside a PDU | The whole PDU |
| Stored in the module | Yes, PDU and signal buffers | No |
| Leaves through | Vehicle layer, with one exception | RTE callbacks |
| PduR route | Mostly bus interface | Transport protocol |

Transport protocol does not always mean LdCom. One receive PDU of Com also comes in over the FlexRay
transport protocol. It carries a single 32-bit signal, the one that the RTE reads.

#### 3. Worked Example

A sensor sends PDU C from the table every 10 ms. It has 32 layouts and a static part. Assume it sends the
layouts in a fixed round: 0, 1, 2, up to 31, then 0 again. The round is my assumption.

**How often is one layout refreshed?** 32 layouts × 10 ms = **320 ms**. The static part is refreshed with
every frame, so every 10 ms.

**What does that mean for the reader?** The function that uses a signal of layout 7 may run every 10 ms.
It still sees the same number in 32 runs. The value is not stuck, its layout has not come round yet.

**Trace layout 7 through the code:**

| Step | Module | Result |
|---|---|---|
| 1 | CanIf, PduR | The CAN PDU goes to IpduM |
| 2 | IpduM | Selector is 7. The search stops at entry 9: the static entry first, then layouts 0 to 7 |
| 3 | IpduM | Dynamic part copied, PduR called |
| 4 | PduR, Com | Bytes in the Com PDU buffer of layout 7, flag set |
| 5 | IpduM | Static part copied, PduR called again |
| 6 | PduR, Com | Bytes in the Com PDU buffer of the static PDU, flag set |

One frame has caused **two** receive indications in Com. If you count indications to measure the bus
load, you count this frame twice.

**A search order for a value that does not change:** first look at the frame on the bus and read the
selector. Then check that this selector is in the IpduM table. Only then look at Com.

#### 4. Elsewhere

Newer networks with CAN FD or Ethernet use containers a lot. There the main functions have real work:
they unpack a container later in a task, or send it when a time or size limit is reached. Multiplexed
PDUs remain common on classic CAN, mostly for diagnostic and identification data that may be slow.
LdCom grows with service-oriented communication, where whole serialised blocks move through the stack.

**Related**
- [IPDU multiplexer and large data com, general note](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/09_ipdu_multiplexer_and_large_data_com.md)
- [CAN Stack](../../03_CAN-Stack/README.md)
- [Transport and Measurement Protocols](../../05_Transport-and-Measurement-Protocols/README.md)
- [02 · Com](02_com.md)
- [03 · PDU router](03_pdu_router.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
