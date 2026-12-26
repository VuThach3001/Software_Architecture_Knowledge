---
id: ecu-bsw-can-stack-n-01-can-package-tour
title: CAN package tour
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANInterface, section: "7.1, 7.22" }
    - { release: R19-11, document: SWS_CANDriver, section: "5.4, 7.1" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack" }
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Src_c.xpt" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_RxIndication.c" }
    - { package: configuration_output, path: "_neoout/Can.c" }
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/PduR_dLoIf.c" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: CAN package tour

### Cue Column
- Which five modules share this package, and which one has no C file in it?
- In which context does a received frame enter the software?
- Where does interrupt work end and task work begin?
- Why does CanTrcv run directly after CanSM?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  P["PduR and Com<br/>other package"] --- I["CanIf<br/>ids to PDU handles"]
  S["CanSM<br/>bus on, bus off"] --> I
  N["CanNm<br/>stay awake together"] --> I
  I --> D["neo_Can<br/>controller driver"]
  I --> T["CanTrcv<br/>transceiver mode"]
  D --> B(["CAN bus"])
  T --> B
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class P,S,N srv
  class I,T ecu
  class D mcal
```
*Five of these boxes are in this package. PduR and Com live elsewhere.*

The general notes explain what each layer does:
[PDU and stack overview](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/01_pdu_concept_and_stack_overview.md).
This topic asks a different question: **where in the package do you find each part, and when does it
run?**

#### 2. In the Reference Package

`NeoCanStack` has five folders, one per module.

| Folder | Job | Generator style |
|---|---|---|
| `neo_Can` | Driver for the M_CAN controller | Xpand templates |
| `CanIf` | Ids, buffers, length check | Xpand templates |
| `CanSM` | Network state and bus-off recovery | Xpand templates |
| `CanNm` | Network management | Java and FreeMarker |
| `CanTrcv` | Transceiver modes | Java and FreeMarker |

**The driver has no C file in the package.** Its whole source is one large template. The
generator turns it into `_neoout/Can.c`. So reading only the package folder is not
enough. The code that the compiler sees is in the output folder.

##### The example ECU
The numbers in this topic belong to one small, **invented** ECU with two CAN buses. The topics
[Mode management](../../01_Mode-Management/README.md) and
[Transport and measurement protocols](../../05_Transport-and-Measurement-Protocols/README.md) use the same one.

| | Bus A | Bus B |
|---|---|---|
| Bit rate | 500 kbit/s | 250 kbit/s |
| Transmit PDUs | 8: 5 signals, 1 NM, 2 diagnostics | 4: 3 signals, 1 diagnostics |
| Receive PDUs | 12: 8 signals, 1 NM, 3 diagnostics | 6: 5 signals, 1 diagnostics |
| Network management | CanNm | None |

Tasks: 10 ms for the communication modules, 20 ms for CanNm. In sum, CanIf knows 12 transmit PDUs and
18 receive PDUs. Every one of them gets its own handle.

##### Who runs it, and when?

| Work | Usual context | Timing |
|---|---|---|
| Receive and transmit confirmation | CAN interrupt | On event |
| Controller and bus-off polling, ComM, CanSM, CanTrcv | Communication task | Cyclic |
| Com receive and transmit | Communication task | Cyclic |
| CanNm | Its own cyclic call, often slower | Cyclic |

The order inside the communication task is deliberate. The driver polls first. ComM and CanSM follow,
then CanTrcv. A request from CanSM is therefore carried out by CanTrcv in the same activation. Com receive
comes after that, and Com transmit is near the end, so it can send what the task has just calculated.

Interrupt and task can run on different cores. They share the data of CanIf, so CanIf protects them with
critical sections. Queues between the cores are the other possible solution. Look at the generated
settings to see which one a project uses.

#### 3. Worked Example

Follow one received frame on bus A. The id 0x321 is invented. The payload is 8 bytes.

![A received frame moves from the controller through the interrupt into the Com buffer, and a 10 ms task reads it](assets/01_can_package_tour-received-frame.svg)
*Everything up to the Com buffer happens inside the interrupt. The task only sees the copy.*

| Step | Where | What happens |
|---|---|---|
| 1 | Controller | An acceptance filter matches. The frame goes to a receive FIFO |
| 2 | Interrupt | The handler clears the flag, reads the fill level and copies the frame |
| 3 | Same interrupt | `CanIf_RxIndication` finds the PDU and checks the length |
| 4 | Same interrupt | `PduR_CanIfRxIndication` looks up the target in a table |
| 5 | Same interrupt | `Com_RxIndication` copies 8 bytes and sets a flag |
| 6 | 10 ms task | Com's receive main function unpacks the signals |

Steps 5 and 6 are split when a PDU is configured as **deferred**. For an immediate PDU, Com would unpack
the signals inside the interrupt.

PduR decides in step 4 where the frame goes: to Com, to its gateway, or to another module. In every
case the call starts in interrupt context, so the receiver should do little and return soon.

**How old is the signal?** A frame with an 11-bit id and 8 bytes has 111 bits, counting the gap
after it and no stuff bits. At 500 kbit/s that is 222 µs on the wire. The interrupt follows. The unpacking waits for the
next 10 ms activation. The wait is between almost 0 and 10 ms, so the polling period is far larger than
the frame time.

On bus B the same frame needs 444 µs. The signal is still up to 10 ms old. A faster bus alone does not
make the signals much younger.

#### 4. Elsewhere

A small ECU often polls everything: `Can_MainFunction_Read` in one task, no interrupt at all. That
needs no protection between interrupt and task. The price is delay, and a receive buffer that must
survive a full period. A Linux gateway takes a third path. Its network driver does a little in the
interrupt and moves the rest to a soft interrupt.

**Related**
- [02 · CAN driver](02_can_driver.md)
- [03 · CAN interface](03_can_interface.md)
- [07 · Configuration generators](07_configuration_generators.md)
- [General · PDU concept and stack overview](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/01_pdu_concept_and_stack_overview.md)
- [Rate division inside a task](../../../09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md)
- [Package pages · Communication stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
