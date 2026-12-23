---
id: atlas-communication-stack-n-05-neocomptc
title: "NeoComPtc — transport layers, XCP and the diagnostic adapter"
kind: package
packages: [NeoComPtc, NeoComServices, NeoComDia, NeoDiaBas, NeoLinStack, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANTransportLayer, section: "7.1, 7.3" }
    - { release: R19-11, document: SWS_FlexRayARTransportLayer, section: "7.1" }
    - { release: R19-11, document: SWS_XCP, section: "7.1, 7.2" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp" }
    - { package: NeoComPtc, path: "NeoComPtc/__NeoComPtc" }
    - { package: NeoConf, path: "NeoConf/NeoComPtc" }
    - { package: configuration_output, path: "_neoout/CanTp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_DiagAdapt_Auto_NeoConf.c" }
status: draft
---

# Cornell Notes

## Topic: NeoComPtc — transport layers, XCP and the diagnostic adapter

### Cue Column
- Which transport layers are here, and where is the one for LIN?
- What is the difference between `neo_DiagAdapt` and Dcm?
- Which folder holds the values for the transport connections?
- Which two gateways carry diagnostic data to other nodes?

### Notes Section

#### 1. Essence
A bus frame is short. A *transport protocol* cuts a long message into frames and joins them again. *XCP* is a protocol for
measurement and calibration: a tool reads and changes values while the ECU runs. Both sit beside each other, directly on the
bus interfaces. General topics: [Communication Stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md)
and [XCP](../../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md).

#### 2. In the Reference Package

##### Purpose
`Ptc` stands for protocol. The package holds the protocols that mainly carry **messages of a tool**: diagnosis and measurement.
It also holds the adapter that connects Dcm with OBD services written for an older interface. Normal cyclic signals do not pass
through it. They go from the bus interface through PduR to Com.

##### Position
Cluster *Communication Stack*, layer services, between the bus interfaces and the users of long messages.

```mermaid
flowchart TB
  DCM["NeoComDia<br/>Dcm"] --> AD["neo_DiagAdapt"]
  AD --> OBD["NeoDiaBas<br/>OBD services"]
  DCM --- R["PduR"]
  R --- CT["CanTp"]
  R --- FT["FrArTp"]
  X["Xcp, NeoXcpAppl"]
  CI["CanIf"]
  FI["FrIf"]
  CT --- CI
  FT --- FI
  X --- CI
  X --- FI
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#3a3000
  class DCM,R,CT,FT,X srv
  class CI,FI ecu
  class AD,OBD cdd
```
*The adapter is behind Dcm's service table, the transport layers are below PduR. They only share the package. XCP does not use PduR at all.*

##### Folder tree
| Module folder | Role |
|---|---|
| `CanTp` | Transport layer for CAN |
| `FrArTp` | Transport layer for FlexRay, AUTOSAR variant |
| `Xcp` | XCP: one file per command, measurement lists, one part per bus type |
| `NeoXcpAppl` | Project functions for XCP, such as the identification of the ECU |
| `neo_DiagAdapt` | Adapter between Dcm and the older service interface |
| `neo_DiagLib` | Small helpers for bits, byte order and memory, and helper functions for generators |
| `Diag` | Generator for a table of data identifiers of sub-nodes |
| `__NeoComPtc` | Ready-made values per use case, and package headers |

> [!NOTE]
> The transport layer for **LIN is not here**. AUTOSAR describes LinTp as a part of the LIN interface, and its code is in
> `NeoLinStack/LinIf`. Only a values file for it is stored in `__NeoComPtc`.

##### Files by role
- **Static C**: few files in `CanTp` and `FrArTp`, many in `Xcp`.
- **Generators**: Xpand templates for `CanTp`, `FrArTp` and `Xcp`. `neo_DiagAdapt` and `Diag` use Perl modules (`.pm`) with
  their own templates.
- **Callouts**: `*.c_tpl` in `CanTp` and `Xcp`.
- **Descriptions**: one `.neobam` manifest for each generating module, with a parameter definition or a file of configuration rules.

##### Configuration and generated output
| Values | Where |
|---|---|
| Connections per use case: this ECU, sub-buses, FlexRay | `NeoComPtc/__NeoComPtc` |
| Additions of the project, exclusive areas | `NeoConf/NeoComPtc/CanTp`, `FrArTp`, `Xcp` |
| OBD services behind the adapter | configuration data in `__NeoComPtc` |

One values file usually serves several modules. A CAN connection, for example, needs entries in `CanTp`, `PduR`, `CanIf` and
the driver. All of them are in the same file, so a connection can be added or removed as a whole.

| Generated in `_neoout` | Content |
|---|---|
| `CanTp_Cfg.*`, `CanTp_Report.html` | Connections and a readable overview |
| `FrArTp_Cfg.*` | Channels, connections, N-PDU pools |
| `Xcp_Cfg.*`, `XcpOnCan_Cfg.h`, `XcpOnFr_Cfg.*` | Protocol part and one part per bus |
| `Xcp_A2L.a2l` | Interface description for the measurement tool |
| `neo_DiagAdapt_Auto_NeoConf.*` | One handler per OBD service |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Up | `PduR` | Transport messages for Dcm, for the gateway and for other users |
| Down | `CanIf`, `FrIf` | Frames of transport layers and XCP |
| In | Dcm service table | Calls to the handlers of `neo_DiagAdapt` |
| Out | `NeoDiaBas` | OBD services |

Two mechanisms bring diagnosis to nodes behind this ECU. The **transport gateway** in PduR forwards complete messages. The
folder `Diag` describes a gateway on the level of **single data identifiers**.

##### Scheduling
| Work | Context |
|---|---|
| `CanTp_MainFunction` | 2 ms task, core 1 |
| `FrArTp` main function | all three FlexRay job tasks, core 2 |
| `Xcp_MainFunction` | 10 ms task, core 2 |
| Sending of XCP data on FlexRay | callback in the job list of `FrIf` |
| `neo_DiagAdapt` | inside `Dcm_MainFunction` |

##### AUTOSAR mapping
| AUTOSAR module | In the package |
|---|---|
| CanTp, FrArTp, Xcp | folders with the same names |
| LinTp | not here: `NeoLinStack/LinIf` |
| No standard module | `neo_DiagAdapt`, `neo_DiagLib`, `Diag` |

##### Related topics
- [Transport and Measurement Protocols](../../../11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md)
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md)
- [Calibration and Measurement](../../../11_Basic-Software/15_Calibration-and-Measurement/README.md)

#### 4. Elsewhere
The Linux kernel has an ISO-TP socket type (`CAN_ISOTP`) that does the job of CanTp: it cuts long messages into frames, joins them
and handles flow control. For XCP, open implementations in C exist, for example XCPlite for Ethernet.

### Summary Section
<!-- Written by me, from memory, after practising. -->
