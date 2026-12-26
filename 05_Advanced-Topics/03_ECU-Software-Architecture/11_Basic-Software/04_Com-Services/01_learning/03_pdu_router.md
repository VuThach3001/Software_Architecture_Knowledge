---
id: ecu-bsw-com-services-n-03-pdu-router
title: PDU router
kind: concept
packages: [NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_PDURouter, section: "7.1.2, 7.1.3, 7.1.3.1, 7.1.3.2.1, 7.1.3.3, 7.1.3.3.3, 7.4, 7.6, 7.7" }
  code:
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_Cfg_Internal.h" }
    - { package: NeoComServices, path: "PduR/PduR_Gateway_IfRxInd.c" }
    - { package: NeoComServices, path: "PduR/PduR_Gateway_TTIfTransmit_Buf.c" }
    - { package: NeoComServices, path: "PduR/PduR_Gateway_TTIfTransmit_FiFo.c" }
status: reviewed
---

# Cornell Notes

## Topic: PDU router

### Cue Column
- How does a table row become a function call?
- Which routes stay inside the ECU, and which go from one bus to another?
- Why does a CAN-to-FlexRay route need a buffer when the way back does not?
- What does a queue change for the age of the data?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  C1["CanIf"]
  F1["FrIf"]
  R["PduR tables"]
  COM["Com"]
  M["IpduM"]
  G["Gateway function"]
  F2["FrIf, send side"]
  C1 -->|"Demo_Level, Demo_Sensor"| R
  F1 -->|"Demo_Speed"| R
  R -->|"Demo_Speed"| COM
  R -->|"Demo_Sensor"| M
  R -->|"Demo_Level"| G
  M -->|"5 parts, through PduR"| COM
  G -->|"copy 1"| COM
  G -->|"copy 2"| F2
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  class R,COM,M,G srv
  class C1,F1,F2 ecu
```
*Three received PDUs of the invented project take three different ways: straight to Com, split by IpduM, or copied by the gateway.*

PduR looks at one thing only: the PDU id. The id selects a row in a table. The row names the next module
and the id that this module expects. PduR does not read the data.

A route can end in one module, in several modules, or on another bus. The last case makes the ECU a
gateway.

#### 2. In the Reference Package

##### A route is a row with a function pointer

`PduR_PBcfg.c` holds one table per neighbour and direction. A receive row has the target id and the
function to call, for example `Com_RxIndication` or the internal gateway function. The standard also has a
fast option, called *zero cost operation* (§7.4). It replaces the lookup by a direct call. The reference
package works with the tables.

These are the receive rows for the invented project of [note 01](01_com_services_package_tour.md):

| Source, receive | Rows | Target |
|---|---|---|
| FrIf | 1 | Com, for `Demo_Speed` |
| CanIf | 2 | Gateway for `Demo_Level`, IpduM for `Demo_Sensor` |
| IpduM | 5 | Com, for the five parts of `Demo_Sensor` |
| FlexRay transport protocol | 1 | LdCom, for `Demo_Text` |

IpduM appears as a target and as a source. It takes a multiplexed PDU from PduR, splits it, and gives the
parts back to PduR (note 05).

The send table of Com has two rows: `Demo_Status` to FrIf and `Demo_Cmd` to CanIf.

##### The neighbours are not only AUTOSAR modules

Com, LdCom and IpduM are the upper modules you expect. **Complex drivers** can be neighbours too. They use
the generic interface for such modules (§7.7).

One of them, the FlexRay coordinator, belongs to the vehicle layer. Another is the **complex router**. A
normal route forwards a PDU as it is. The complex router serves routes that need more: a different cycle
time, or bits taken from several PDUs. It sits above PduR like an application of its own.

##### The gateway: one source, a list of destinations

A gateway row does not name one target. It points to a list, because one PDU may have several
destinations. `Demo_Level` has two: Com and FrIf.

Read such a list with care. Not every entry leaves the ECU. An entry for Com or for a complex driver is a
**copy inside the ECU**. Only an entry for a bus interface puts the PDU on another bus.

##### Why only one direction has a buffer

CAN sends as soon as PduR asks. `CanIf_Transmit` takes the bytes during the call. So a FlexRay-to-CAN
route needs no buffer.

FlexRay sends in fixed time slots. FrIf notes the request and fetches the bytes later. By then the
receive buffer of the CAN driver may hold a different frame. PduR must keep a copy.

| Question | The standard says |
|---|---|
| Who takes the bytes during the call? | A destination with *direct data provision* (§7.1.3.1) |
| Who fetches them later? | A destination with *trigger transmit*. PduR must buffer the PDU (§7.1.3.1) |
| Queue depth 1 | The buffer keeps the newest PDU, "last is best" (§7.1.3.1, §7.1.3.3.3) |
| Queue depth above 1 | First in, first out (§7.1.3.3) |

The project chooses the depth per destination. A state value needs the newest PDU. A counter or a command
that must not be skipped needs a queue. The package has one source file for each form:
`PduR_Gateway_TTIfTransmit_Buf.c` for a single buffer and `PduR_Gateway_TTIfTransmit_FiFo.c` for a queue.

##### Transport-protocol routes and switches

Long messages can be routed too. PduR then connects two transport-protocol modules and keeps the data in
buffers of its own (§7.1.3.2.1). A PDU cannot change from a bus interface to a transport protocol on its
way.

PduR can switch destinations as a group. This is a **routing path group** (§7.6). Typically the mode
manager enables or disables it. So a missing PDU can have two reasons: there is no row, or the row exists
and its group is off.

#### 3. Worked Example

`Demo_Level` arrives from CAN every 10 ms. The ECU uses it and also routes it to FlexRay over a buffered
route. The queue depth is 1. The numbers are invented: the FlexRay slot comes every 20 ms, for the first
time at 15 ms. The table follows the rules of the standard.

| Time | Event | Com | Route buffer |
|---|---|---|---|
| 0 ms | PDU A arrives | gets A | holds A |
| 10 ms | PDU B arrives | gets B | holds B, A is replaced |
| 15 ms | FrIf fetches | – | B leaves |
| 20 ms | PDU C arrives | gets C | holds C |
| 30 ms | PDU D arrives | gets D | holds D, C is replaced |
| 35 ms | FrIf fetches | – | D leaves |

Com sees all four PDUs. The other bus sees B and D. This is normal, because the slot comes half as often as
the PDU.

**How old is the data on FlexRay?** B arrived at 10 ms and left at 15 ms, so it is **5 ms** old. Now assume a
queue of depth 2. At 15 ms the oldest PDU leaves. This is A, and it is **15 ms** old. The queue also fills
faster than it empties: two PDUs come in for one that goes out. When it is full, the standard flushes it and
continues with the newest PDU (§7.1.3.3.3). A queue helps with short bursts. It cannot repair a slot that is
too slow. Keep this in mind when two nodes compare "the same" value.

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
