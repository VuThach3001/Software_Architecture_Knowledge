---
id: ecu-bsw-com-services-n-05-ipdu-multiplexer-and-large-data-com
title: IPDU multiplexer and large data com
kind: concept
packages: [NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IPDUMultiplexer, section: "7.2.1, 7.2.4, 7.2.5, 7.3, 8.5" }
    - { release: R19-11, document: SWS_LargeDataCOM, section: "7.3, 7.4, 7.5" }
  code:
    - { package: configuration_output, path: "_neoout/IpduM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/IpduM_PBcfg.c" }
    - { package: NeoComServices, path: "IpduM/IpduM_RxIndication.c" }
    - { package: NeoComServices, path: "IpduM/IpduM_MainFunctionRx.c" }
    - { package: configuration_output, path: "_neoout/LdCom_PBcfg.c" }
    - { package: NeoComServices, path: "LdCom/LdCom_Receive.c" }
status: reviewed
---

# Cornell Notes

## Topic: IPDU multiplexer and large data com

### Cue Column
- How can one CAN PDU become five PDUs inside the ECU?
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

##### Two jobs, two directions

IpduM has two jobs: multiplexing (§7.2) and containers (§7.3). A container carries several PDUs in one,
often each with a small header. Both jobs exist for sending and for receiving. `IpduM_Cfg.h` holds the
switches for them, and a project compiles only the parts that it needs.

The tables in `IpduM_PBcfg.c` describe the multiplexed PDUs. For each one they hold the position of the
selector, the byte order, the list of layouts and the static part, if there is one.

The invented project of [note 01](01_com_services_package_tour.md) has one such PDU, `Demo_Sensor` with
8 bytes:

| Part of `Demo_Sensor` | Number | Signals in each | PDUs given to Com |
|---|---|---|---|
| Dynamic layouts, selector 0 to 3 | 4 | 3 | 4 |
| Static part | 1 | 2 | 1 |
| **Sum** | | **14** | **5** |

So one PDU on the wire is five PDUs in Com. Keep it in mind when you compare the number of Com PDUs with
the number of CAN frames. A selector of 3 bits could give up to 8 layouts.

##### What the code does with one reception

`IpduM_RxIndication.c` works through these steps:

1. Read the selector bits.
2. Search the list of upper PDUs from the start until the selector matches. A static part is the first
   entry of its list, so the search always passes it.
3. Copy the dynamic part into the buffer of that upper PDU.
4. Call PduR with the id of the upper PDU. PduR calls Com.
5. If there is a static part, copy it and report it in the same way.

All of this runs in the context of the caller. For CAN this is often the receive interrupt. The
search is linear, so a match at the end of a long list costs more steps than a match near the start. Put
frequent layouts first. Each upper PDU has its own buffer, so two layouts never overwrite each other.

**A selector without a table entry** ends the search without a match. The dynamic part is not passed on. The
static part is still delivered. The standard asks for the same behaviour (§7.2.5).

##### When the main functions have work

IpduM has a receive and a send main function (§8.5), and tasks call both. The multiplexing of a received PDU
does not need them, because it happens inside the call.

| Job | Where it runs |
|---|---|
| Split a received multiplexed PDU (§7.2.5) | In the receive indication |
| Build a multiplexed PDU to send (§7.2.4) | In the transmit request, or when the bus module asks for the bytes |
| Unpack or send a container later (§7.3) | In the main functions |

So a main function in the task list does not prove that a feature is used. Look at the switches in
`IpduM_Cfg.h` before you count its run time.

##### LdCom: one block, straight to the RTE

`LdCom_PBcfg.c` is short. For each PDU it stores function pointers, and these pointers are **RTE
callbacks**. A PDU that is received over a transport protocol has three: start of reception, copy data, and
reception finished. A sent one has two: copy data and transmit confirmation. The table names no data
buffer, because LdCom has none. The bytes go directly between the transport protocol and the RTE side.

This is worth a second look. Note 01 showed that the vehicle layer carries almost all Com signals. The
LdCom data goes the other way: PduR, LdCom, RTE, software component. No signal layer is involved. In the
invented project, `Demo_Text` with its 100 bytes takes this way.

| Property | Com signal | LdCom PDU |
|---|---|---|
| Unit | Bits inside a PDU | The whole PDU |
| Stored in the module | Yes, PDU and signal buffers | No |
| Leaves through | Mostly the vehicle layer | RTE callbacks |
| PduR route | Mostly bus interface | Often transport protocol |

Transport protocol does not always mean LdCom. Com can receive a large PDU over a transport protocol too.

#### 3. Worked Example

`Demo_Sensor` arrives every 10 ms. It has 4 layouts and a static part. Assume that the sender uses the
layouts in a fixed round: 0, 1, 2, 3, then 0 again.

**How often is one layout refreshed?** 4 layouts × 10 ms = **40 ms**. The static part is refreshed with
every frame, so every 10 ms.

**What does that mean for the reader?** The function that uses a signal of layout 2 may run every 10 ms.
It still sees the same number in 4 runs. The value is not stuck, its layout has not come round yet.

**Trace layout 2 through the code:**

| Step | Module | Result |
|---|---|---|
| 1 | CanIf, PduR | The CAN PDU goes to IpduM |
| 2 | IpduM | Selector is 2. The search stops at entry 4: the static entry first, then layouts 0 to 2 |
| 3 | IpduM | Dynamic part copied, PduR called |
| 4 | PduR, Com | Bytes in the Com PDU buffer of layout 2, flag set |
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
