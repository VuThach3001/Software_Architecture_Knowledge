---
id: ecu-bsw-can-stack-n-03-can-interface
title: CAN interface
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANInterface, section: "7.7, 7.11.2, 7.18.2, 7.19.2, 7.20.2, 7.21" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_RxIndication.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Transmit.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_TxConfirmation.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Prv_Buffer.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Controller.c", symbols: [CanIf_SetControllerMode, CanIf_ControllerModeIndication] }
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/CanIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: CAN interface

### Cue Column
- How does CanIf turn an id into a PDU, and when does it have to search?
- Which PDUs can wait in software, and which cannot?
- What happens to an old value when a new one arrives in the buffer?
- Which requests fail silently?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["CanIf_RxIndication<br/>hardware object, id, length"] --> M{"Controller started<br/>and PDU mode allows Rx?"}
  M -->|"no"| Z["Ignore"]
  M -->|"yes"| K{"Kind of object"}
  K -->|"33 full"| G["Compare one id"]
  K -->|"1 range"| R["Compare limits"]
  K -->|"1 list"| S["Search up to 86 entries"]
  G --> L{"Long enough?"}
  R --> L
  S --> L
  L -->|"no"| E["Drop, runtime error"]
  L -->|"yes"| U["Call the upper layer"]
  classDef ecu fill:#d9f2d9,color:#193c2c
  class A,M,K,G,R,S,L,U,Z,E ecu
```
*Most hardware objects need one compare. One object carries a list and needs a search.*

CanIf translates between hardware objects and PDUs. A **full** object carries one id. A **basic**
object carries many. The general rules are in
[CAN interface](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/04_can_interface.md).

#### 2. In the Reference Package

**Receive.** 120 receive PDUs share 35 receive objects.

| Kind of object | Objects | Ids |
|---|---|---|
| Full | 33 | 1 each |
| Basic with a range | 1 | One block of ids, used by network management |
| Basic with a list | 1 | 86 list entries, one of them a dummy |

The list is sorted, yet the code walks through it **from the start**. A binary search would need at
most 7 compares for 86 entries. The linear search needs up to 86. An unknown extended id is the worst
case, and the driver lets all extended ids through (note 02).

**Where receive PDUs go:** 107 to PduR, 11 to CanTp and 1 to the network management callback. The
remaining one is the dummy.

**Length check.** A frame shorter than the configured length is dropped, with a runtime error and a
callback. 109 PDUs demand 8 bytes. The 11 CanTp PDUs demand 0, because a transport frame may be short.

**Transmit.** 59 PDUs share 25 transmit objects: 21 full and 4 basic.

| Object kind | Software buffer |
|---|---|
| 21 full | None |
| 4 basic | 21, 7, 8 and 2 places, 38 together |

21 + 38 = 59, so every PDU on a basic object has its own place. When `Can_Write` returns `CAN_BUSY`, the
PDU goes into the buffer. The next transmit confirmation on this object sends the entry with the
**lowest id** first.

> [!NOTE]
> A PDU can be in the buffer only once. A second request overwrites the data. The receiver gets the
> latest value and never sees the older one. For cyclic signals that is right. For events it can
> hide one.

A busy **full** object has no buffer. `CanIf_Transmit` returns `E_NOT_OK` and the data is not sent.

**Two switches must both be on.** The controller must be started and the PDU mode must be online.

| PDU mode | Receive | Transmit |
|---|---|---|
| Offline | Blocked | `E_NOT_OK`, and a runtime error is reported |
| Tx offline | Works | `E_NOT_OK`, **nothing is reported** |
| Online | Works | Works |

Starting the controller does not switch the PDU mode. CanSM must do both steps.

| Topic | The standard | This package |
|---|---|---|
| Buffer order | Priority order per object (7.11.2.2) | Same, sorted at every insert |
| Same PDU twice | Overwrite (7.11.2.1) | Same |
| Controller stopped with frames outstanding | Negative confirmation, `E_NOT_OK`, to the upper layer (7.18.2) | Not found: buffers are cleared without a call |

The last row means that an upper layer cannot count on a callback after a bus-off. It needs its own
timeout.

#### 3. Worked Example

Four PDUs share one basic object. All ids are invented. The hardware buffer is busy with 0x1A5.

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
