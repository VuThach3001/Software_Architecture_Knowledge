---
id: ecu-bsw-com-services-n-03-pdu-router
title: PDU router
kind: concept
packages: [NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_PDURouter, section: "7.1.2, 7.1.2.1, 7.1.3, 7.1.3.1, 7.1.3.3, 7.4, 7.6, 7.7" }
  code:
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_Cfg_Internal.h" }
    - { package: NeoComServices, path: "PduR/PduR_Gateway_IfRxInd.c" }
    - { package: NeoComServices, path: "PduR/PduR_Gateway_TTIfTransmit_Buf.c" }
    - { package: NeoComServices, path: "PduR/PduR_Gateway_TTIfTrigTx_Buf.c" }
status: draft
---

# Cornell Notes

## Topic: PDU router

### Cue Column
- How does a table row become a function call?
- Which routes stay inside the ECU, and which go from one bus to another?
- Why does a CAN-to-FlexRay route need a buffer when the way back does not?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  C1["CanIf: 107 rows"]
  F1["FrIf: 87 rows"]
  R["PduR tables"]
  COM["Com"]
  M["IpduM"]
  G["Gateway: 24 sources"]
  O["Other modules"]
  C1 --> R
  F1 --> R
  R -->|"93 and 66"| COM
  R -->|"3 and 0"| M
  R -->|"6 and 16"| G
  R -->|"5 and 5"| O
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  class R,COM,M,G,O srv
  class C1,F1 ecu
```
*Receive rows for CAN and FlexRay. The first number on each arrow is for CAN, the second for FlexRay. Two gateway sources come from another module.*

PduR looks at one thing only: the PDU id. The id selects a row in a table. The row names the next module
and the id that this module expects. PduR does not read the data.

A route can end in one module, in several modules, or on another bus. The last case makes the ECU a
gateway.

#### 2. In the Reference Package

##### A route is a row with a function pointer

`PduR_PBcfg.c` holds one table per neighbour and direction. A receive row has the target id and the
function to call, for example `Com_RxIndication` or the internal gateway function. The fast option of the
standard, called *zero cost operation* (§7.4), would replace the lookup by a direct call. It is switched
off here. Every PDU goes through a table.

The rows, counted in the generated file:

| Source, receive | Rows | Com | Gateway | IpduM | Other |
|---|---|---|---|---|---|
| CanIf | 107 | 93 | 6 | 3 | 5 |
| FrIf | 87 | 66 | 16 | 0 | 5 |
| LinIf | 3 | 3 | 0 | 0 | 0 |
| IpduM | 74 | 74 | 0 | 0 | 0 |

*Rows from two more sources are left out.*

| Source, send | Rows | CanIf | FrIf | LinIf | Nm modules | Other |
|---|---|---|---|---|---|---|
| Com | 70 | 30 | 29 | 2 | 2 | 7 |

IpduM appears as a target and as a source. It takes a multiplexed PDU from PduR, splits it, and gives the
parts back to PduR (note 05).

##### The neighbours are not only AUTOSAR modules

Com, LdCom and IpduM are the upper modules you expect. The configuration also lists **ten complex
drivers**. They use the generic interface for such modules (§7.7).

One of them, the FlexRay coordinator, belongs to the vehicle layer. Another is the **complex router**. A
normal route forwards a PDU as it is. The complex router serves routes that need more: a different cycle
time, or bits taken from several PDUs. It sits above PduR like an application of its own, and a 1 ms
process on core 1 drives it.

##### The gateway: 24 sources, 52 destinations

A gateway row does not name one target. It points to a list, because one PDU may have several
destinations.

| Destination of a gateway PDU | Count |
|---|---|
| Com | 23 |
| CanIf | 10 |
| Complex drivers that watch frames | 10 |
| FrIf | 5 |
| Complex router | 2 |
| FlexRay coordinator | 1 |
| IpduM | 1 |

*The generated list has 53 rows. The last row is an empty end marker.*

Most of these lists are **copies inside the ECU**: Com gets the PDU and a second module gets it too. Only
15 destinations put a PDU on another bus: ten from FlexRay to CAN and five from CAN to FlexRay.

##### Why only one direction has a buffer

CAN sends as soon as PduR asks. `CanIf_Transmit` takes the bytes during the call. So the FlexRay-to-CAN
routes need no buffer.

FlexRay sends in fixed time slots. FrIf notes the request and fetches the bytes later. By then the
receive buffer of the CAN driver may hold a different frame. PduR must keep a copy. So each of the five
CAN-to-FlexRay routes has a buffer for one PDU.

| Question | The standard says | This package does |
|---|---|---|
| Last-is-best or queue? | Both are possible (§7.1.3.3) | No queue is configured, every depth is 1 |
| A second PDU arrives while the first one waits | With depth 1 the buffer keeps the newest PDU (§7.1.3.1, §7.1.3.3) | The waiting PDU goes out, the second one is not taken into the buffer |

The second row is worth knowing. In `PduR_Gateway_TTIfTransmit_Buf.c` the buffer has a state, *idle* or
*in progress*. A new PDU is stored only in the idle state. The state returns to idle when FrIf has fetched
the bytes. If the source is not faster than the FlexRay slot, the two behave the same.

##### Transport-protocol routes and switches

There are 12 routed connections with transport protocol, six in each direction between FlexRay and CAN.
They carry diagnostic traffic to nodes on the sub-bus. Each has a buffer of its own.

PduR can switch routes as a group. There are seven such **routing path groups**. The mode manager has an
action type for this, but no action list uses it here. The linker's cross-reference shows one caller of the
enable and disable functions: diagnostic code. All rows of the gateway list have the empty group, so they
are never switched off. For other rows a missing PDU can have such a reason: the row exists, and its group
is off.

#### 3. Worked Example

A CAN sensor sends a PDU every 10 ms. The ECU uses it and also routes it to FlexRay over a buffered
route. The numbers are invented: the FlexRay slot comes every 20 ms, for the first time at 15 ms.

| Time | Event | Com | Route buffer |
|---|---|---|---|
| 0 ms | PDU A arrives | gets A | idle, stores A, in progress |
| 10 ms | PDU B arrives | gets B | in progress, B not stored |
| 15 ms | FrIf fetches | – | A leaves, idle |
| 20 ms | PDU C arrives | gets C | stores C, in progress |
| 30 ms | PDU D arrives | gets D | in progress, D not stored |
| 35 ms | FrIf fetches | – | C leaves, idle |

Com sees all four PDUs. The other bus sees A and C.

**How old is the data on FlexRay?** A arrived at 0 ms and left at 15 ms, so it is 15 ms old. With a
buffer that keeps the newest PDU, B would leave at 15 ms with an age of 5 ms. Same row, same rate, a
different age. Keep this in mind when two nodes compare "the same" value.

**How to check a route in the file**

1. Find the source row by its comment in the receive table of the source module.
2. If the function is the gateway function, take the list index and go to the destination list.
3. Read the target function and the gateway type: *non-buffered* or *buffered*.
4. Look at the group id. If it is not the empty group, find who switches it.

#### 4. Elsewhere

Many ECUs have no gateway at all. Then zero cost operation is attractive, because the whole router
shrinks to macros. A central gateway ECU is the other extreme: thousands of routes, often with queues,
and tables that can be loaded after the build. Ask three things about any gateway: copy or queue, what
happens when it is full, and who may switch the route off.

**Related**
- [PDU router, general note](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/03_pdu_router.md)
- [Mode Management](../../01_Mode-Management/README.md)
- [CAN Stack](../../03_CAN-Stack/README.md)
- [05 · IPDU multiplexer and large data com](05_ipdu_multiplexer_and_large_data_com.md)
- [06 · Network matrix to configuration](06_network_matrix_to_configuration.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
