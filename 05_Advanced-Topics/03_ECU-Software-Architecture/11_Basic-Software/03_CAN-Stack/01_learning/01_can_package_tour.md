---
id: ecu-bsw-can-stack-n-01-can-package-tour
title: CAN package tour
kind: package
packages: [NeoCanStack, configuration_output, generated_intermediates, NeoConf]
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
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C5_Q1_5ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
status: draft
---

# Cornell Notes

## Topic: CAN package tour

### Cue Column
- Which five modules share this package, and which one has no C file in it?
- On which core does a received frame enter the software?
- Where does interrupt work end and task work begin?
- Which part of the stack runs every 5 ms, and which every 10 ms?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  P["PduR and Com<br/>other package"] --- I["CanIf<br/>ids to PDU handles"]
  S["CanSM<br/>bus on, bus off"] --> I
  N["CanNm<br/>stay awake together"] --> I
  I --> D["neo_Can<br/>controller driver"]
  I --> T["CanTrcv<br/>transceiver mode"]
  D --> B(["bus A"])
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
This topic asks a different question: **what did this project really build?** The answer is one CAN
bus, called bus A here, with one controller and one transceiver.

#### 2. In the Reference Package

`NeoCanStack` holds 266 files in five folders. Only 71 of them are C files.

| Folder | Job | Generator style |
|---|---|---|
| `neo_Can` | Driver for the M_CAN controller | Xpand templates |
| `CanIf` | Ids, buffers, length check | Xpand templates |
| `CanSM` | Network state and bus-off recovery | Xpand templates |
| `CanNm` | Network management | Java and FreeMarker |
| `CanTrcv` | Transceiver modes | Java and FreeMarker |

**The driver has no C file in the package.** Its whole source is a template of about 415 KB. The
generator turns it into `_neoout/Can.c`, 6,522 lines. So reading only the package folder is not
enough. The code that the compiler sees is in the output folder.

The configured size is easy to remember:

| Item | Count |
|---|---|
| Controllers, transceivers, networks | 1 each |
| Hardware objects | 60 (25 transmit, 35 receive) |
| Transmit PDUs in CanIf | 59 |
| Receive PDUs in CanIf | 120 |

**Who runs it, and where?** The stack is spread over two cores.

| Work | Runs in | Core | Timing |
|---|---|---|---|
| Receive and transmit confirmation | CAN interrupt, priority 18 | 2 | On event |
| Bus-off polling, controller mode, ComM, CanSM, CanTrcv | `NeoTask_C5_Q1_5ms`, priority 9 | 5 | 5 ms |
| Com receive and transmit for bus A | `NeoTask_C5_Q1_5ms` | 5 | 5 ms |
| CanNm, then BswM | `NeoTask_C2_Q1_10ms`, priority 8 | 2 | 10 ms |

The order inside the 5 ms task is deliberate. The driver polls for bus-off first. ComM and CanSM follow,
then CanTrcv. A request from CanSM is therefore carried out by CanTrcv in the same activation. Com receive
comes after that, and Com transmit is near the end.

CanIf could pass requests between cores through its own queues. That option is **switched off** here.
Interrupt and task share the CanIf data and protect it with critical sections.

#### 3. Worked Example

Follow one received frame. The id 0x321 is invented. The payload is 8 bytes.

![A received frame moves from the controller through the interrupt on core 2 into the Com buffer, and a 5 ms task on core 5 reads it](assets/01_can_package_tour-received-frame.svg)
*Everything up to the Com buffer happens inside the interrupt. The task only sees the copy.*

| Step | Where | What happens |
|---|---|---|
| 1 | Controller | An acceptance filter matches. The frame goes to receive FIFO 0 |
| 2 | Interrupt, core 2 | The handler clears the flag, reads the fill level and copies the frame |
| 3 | Same interrupt | `CanIf_RxIndication` finds the PDU and checks the length |
| 4 | Same interrupt | `PduR_CanIfRxIndication` looks up the target in a table |
| 5 | Same interrupt | `Com_RxIndication` copies 8 bytes and sets a flag |
| 6 | 5 ms task, core 5 | Com's receive main function unpacks the signals |

Steps 5 and 6 are split because all PDUs that Com receives from bus A are configured as **deferred**. For
an immediate PDU, Com would unpack the signals inside the interrupt.

PduR has 107 rows for frames from CAN: 93 go to Com, 6 to its gateway, 4 to SecOC, 3 to IpduM and 1 to
a measurement module. Every one of these calls starts in interrupt context.

**How old is the signal?** A frame with an 11-bit id and 8 bytes has 111 bits, counting the gap
after it and no stuff bits. At 500 kbit/s that is 222 µs on the wire. The interrupt follows. The unpacking waits for the
next 5 ms activation. The wait is between almost 0 and 5 ms, so the polling period is far larger than
the frame time.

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
