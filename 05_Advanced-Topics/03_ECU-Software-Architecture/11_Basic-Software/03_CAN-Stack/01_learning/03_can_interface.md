---
id: ecu-bsw-can-stack-n-03-can-interface
title: CAN interface
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANInterface, section: "7.7, 7.11.2, 7.19.2, 7.20.1, 7.20.2, 7.21" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_RxIndication.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Transmit.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_TxConfirmation.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Prv_Buffer.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Controller.c", symbols: [CanIf_SetControllerMode, CanIf_ControllerModeIndication] }
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/CanIf_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: CAN interface

### Cue Column
- How does CanIf turn an id into a PDU, and when does it have to search?
- Which PDUs can wait in software, and which cannot?
- What happens to an old value when a new one arrives in the buffer?
- Which two switches must be on before a frame can leave?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["CanIf_RxIndication<br/>hardware object, id, length"] --> M{"Controller started<br/>and PDU mode allows Rx?"}
  M -->|"no"| Z["Ignore"]
  M -->|"yes"| K{"Kind of object"}
  K -->|"full"| G["Compare one id"]
  K -->|"range"| R["Compare limits"]
  K -->|"list"| S["Search the list"]
  G --> L{"Long enough?"}
  R --> L
  S --> L
  L -->|"no"| E["Drop, runtime error"]
  L -->|"yes"| U["Call the upper layer"]
  classDef ecu fill:#d9f2d9,color:#193c2c
  class A,M,K,G,R,S,L,U,Z,E ecu
```
*A full object needs one compare. An object with a list needs a search.*

CanIf translates between hardware objects and PDUs. A **full** object carries one id. A **basic**
object carries many. The general rules are in
[CAN interface](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/04_can_interface.md).

#### 2. In the Reference Package

The tables of CanIf are generated into `_neoout/CanIf_PBcfg.c`. Each PDU has one entry with its id, its
length, its upper layer and its hardware object. The numbers below belong to the **invented** example
ECU of [note 01](01_can_package_tour.md).

##### Receive
A receive object can carry one PDU, a range of ids or a list of PDUs (SWS_CANInterface 7.20.1).

| Kind of object | Bus A | Bus B |
|---|---|---|
| Full, one id | 11 | 0 |
| Basic with a range | 1, for the block of NM ids | 0 |
| Basic with a list | 0 | 1, with 6 ids |
| **Receive PDUs** | **12** | **6** |

Bus A needs no search. The object already tells which PDU has arrived, so one compare is enough. Bus B
saves hardware objects, but CanIf must find the id in a list. How it searches is up to the
implementation (7.20.2). Two common ways:

- **Linear:** compare one entry after the other. A list of 6 needs up to 6 compares.
- **Binary:** the list is sorted, and each compare halves the rest. A list of 6 needs up to 3.

For short lists the difference is small. For a list of 100 ids it is 100 to 7. A hardware filter that
fits the needed ids well is better than any search, because an unwanted frame then never reaches CanIf.

**Where receive PDUs go.** Signals go to PduR and from there to Com. Diagnostic frames go to CanTp. The NM
range goes to the network management.

**Length check.** A frame shorter than the configured length is dropped, with a runtime error (7.21). For
a signal PDU the configured length is the number of bytes that are really used. A transport frame may be
short, so the PDUs of CanTp need a small configured length.

##### Transmit
Each transmit PDU belongs to a transmit object. The object is also full or basic.

| Transmit objects of bus A (invented) | PDUs | Software buffer |
|---|---|---|
| 4 full | 1 each: NM, 2 diagnostics, 1 urgent signal PDU | None |
| 1 basic | 4 signal PDUs | 4 places |

4 + 4 = 8 PDUs on 5 objects. A buffer exists only for basic objects; the standard does not allow one for a
full object (7.11.2.1). When `Can_Write` returns `CAN_BUSY`, the PDU goes into the buffer. The next
transmit confirmation on this object sends the entry with the **lowest id** first.

> [!NOTE]
> A PDU can be in the buffer only once. A second request overwrites the data. The receiver gets the
> latest value and never sees the older one. For cyclic signals that is right. An event needs another
> solution, for example a counter inside the PDU.

##### Two switches must both be on
The controller must be started and the PDU mode must be online (7.19.2).

| PDU mode | Receive | Transmit |
|---|---|---|
| Offline | Blocked | `E_NOT_OK` |
| Tx offline | Works | `E_NOT_OK` |
| Online | Works | Works |

Starting the controller does not switch the PDU mode. CanSM must do both steps. This split has a purpose:
an ECU can listen first and send later. Note 04 uses exactly this after a bus-off.

| Topic | The standard | This package |
|---|---|---|
| Buffer order | Priority order per object (7.11.2.2) | Same, sorted at every insert |
| Same PDU twice | Overwrite (7.11.2.1) | Same |
| Search in a list | Up to the implementation (7.20.2) | Part of CanIf, hidden from the upper layers |

An upper layer should watch its own transmissions. A sender that needs a guarantee uses the transmit
confirmation together with a timeout.

#### 3. Worked Example

The four signal PDUs of the basic object share one hardware buffer. All ids are invented. The hardware buffer is busy with 0x1A5.

| Time | Request | Buffer afterwards |
|---|---|---|
| 0 ms | 0x300, value 5 | 0x300 = 5 |
| 1 ms | 0x200, value 7 | 0x300 = 5, 0x200 = 7 |
| 2 ms | 0x300, value 6 | 0x300 = **6**, 0x200 = 7 |
| 3 ms | Confirmation of 0x1A5 | 0x200 is sent first, 0x300 = 6 stays |
| 4 ms | Confirmation of 0x200 | 0x300 = 6 is sent, buffer empty |

Three requests came in and all returned `E_OK`. Only **two** frames left the buffer. The value 5 never
reached the bus. If you compare a request counter with a bus trace, this gap is normal.

The code keeps the entries sorted with the largest id first and takes the last one. So it sends the
smallest id without moving the others.

#### 4. Elsewhere

A driver without an interface layer often uses one software queue in arrival order. It keeps every
event, but an urgent frame waits behind slow ones. Hardware can also do the sorting: a controller with
a transmit queue always picks the lowest id itself. The software buffer is then needed only when that
queue is full.

**Related**
- [02 · CAN driver](02_can_driver.md)
- [04 · CAN state manager and bus off](04_can_state_manager_and_bus_off.md)
- [General · CAN interface](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/04_can_interface.md)
- [Com services](../../04_Com-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
