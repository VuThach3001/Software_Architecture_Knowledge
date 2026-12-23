---
id: atlas-communication-stack-n-06-neocomservices
title: "NeoComServices — Com, PduR and the bus-independent services"
kind: package
packages: [NeoComServices, NeoComVeh, NeoComCo, NeoComPtc, NeoSecServices, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.2, 7.3" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.1, 7.7" }
    - { release: R19-11, document: SWS_COMManager, section: "7.2" }
    - { release: R19-11, document: SWS_NetworkManagementInterface, section: "7.1" }
  code:
    - { package: NeoComServices, path: "NeoComServices" }
    - { package: NeoComServices, path: "NeoComServices/neo_ComStackCdd" }
    - { package: NeoComServices, path: "NeoComServices/neo_ComDrv" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: NeoConf, path: "NeoConf/NeoComServices" }
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/Com_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: NeoComServices — Com, PduR and the bus-independent services

### Cue Column
- Which six AUTOSAR modules are in this package?
- What do they have in common that `CanNm` or `FrSM` does not have?
- Where are the values of Com, if `NeoConf` shows none?
- What do the two extra modules do for the generators?

### Notes Section

#### 1. Essence
Com packs signals into PDUs and unpacks them. The PDU router (PduR) sends each PDU to the right module. ComM decides whether
a network is needed, and Nm offers one interface for the network management of all buses. None of these modules cares which
bus type is below. General topic:
[Communication Stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoComServices` holds the **bus-independent** AUTOSAR services of communication. When a question is about a signal, a PDU
or a route and the answer is the same for CAN, FlexRay and LIN, this is the package. The code knows no message of the
vehicle. All of that comes from tables.

##### Position
Cluster *Communication Stack*, layer services: above the bus packages, below the RTE and the vehicle layer.

```mermaid
flowchart TB
  VEH["NeoComVeh<br/>vehicle layer"] --- COM["Com"]
  LD["LdCom<br/>data for the RTE"]
  CO["NeoComCo"] --> CM["ComM"]
  COM --- R["PduR"]
  LD --- R
  MUX["IpduM"] --- R
  SEC["SecOC<br/>NeoSecServices"] --- R
  R --- LOW["CanIf, FrIf, LinIf,<br/>transport layers"]
  CM --> SM["CanSM, FrSM, LinSM"]
  CM --> NM["Nm"] --> BNM["CanNm, FrNm"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#3a3000
  class COM,LD,MUX,R,CM,NM,SEC,SM,BNM srv
  class LOW ecu
  class VEH,CO cdd
```
*Left: the data path, with PduR in the middle. Right: the control path from the demand to the bus.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `Com` | Signals, signal groups, send modes, deadline monitoring | When is this PDU sent? Is the value new? |
| `PduR` | Routes, gateway, buffers for transport messages | Which module gets this PDU? |
| `IpduM` | Joins and splits multiplexed PDUs | Which part of the PDU is valid? |
| `LdCom` | Large data without signals, handed to the RTE | How does a large PDU reach a component? |
| `ComM` | Communication mode per network | Who asked for the bus? |
| `Nm` | One interface for `CanNm` and `FrNm` | Which bus module is called? |
| `neo_ComStackCdd` | Generator for complex drivers that use PduR | Which PDU number does my driver use? |
| `neo_ComDrv` | Passes the controller type on to the bus drivers | Which driver variant is generated? |

##### Files by role
- **Static C**: the six AUTOSAR modules, mostly one file per service. The file name is the function name, for example
  `Com_RxIndication.c`.
- **Generators**: Xpand (`.xpt`, `.ext`, `.chk`) for `Com`, `PduR`, `IpduM` and `Nm`. Java with FreeMarker (`.ftl`) for `ComM`,
  `LdCom` and `neo_ComStackCdd`.
- `neo_ComStackCdd` and `neo_ComDrv` contain **no C code**. They only take part in configuration and generation.
- **Samples to complete**: `ComAppl.c_tpl`, `PduRAppl.c_tpl` and headers for exclusive areas.
- **Descriptions**: one `.neobam` manifest and one parameter definition per module.

##### Configuration and generated output
`NeoConf/NeoComServices` has only the folders `LdCom` and `PduR`, and both contain additional routes. Most values come from
`NeoComVeh`:

1. `neo_Nds` reads the network database and derives signals, PDUs and routes.
2. `neo_NeoComScl` adds callouts and time-outs for Com.
3. General values files in `NeoComVeh/NeoComScl_NetMtrx` set the switches of the modules.

Other packages add the rest. The routes for transport messages are in the values files of `NeoComPtc`, and a package that sends
large data brings its own values for `LdCom`.

| Generated in `_neoout` | Content |
|---|---|
| `Com_Cfg.h`, `Com_PBcfg*.c` | Signal and PDU tables |
| `Com_Model_Export.arxml` | The merged input of Com. All its signals in one file |
| `PduR_PBcfg.c` | Routes: one table per neighbour and direction |
| `ComM_Cfg.c`, `Nm_Cfg.c` | Channels, users, function tables per bus |
| `Cdd_<driver>_Up_Cbk.h` | PDU numbers for a complex driver |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Up | `NeoComVeh` | `Com_ReceiveSignal`, `Com_SendSignal` for nearly all signals |
| Up | RTE | Callbacks of `LdCom` |
| Up | `NeoComDia` | Diagnostic messages through PduR |
| Sideways | `NeoSecServices` | PduR leads secured PDUs through SecOC |
| Down | `NeoCanStack`, `NeoFrStack`, `NeoLinStack`, `NeoComPtc` | PDUs and mode requests |

##### Scheduling
| Work | Context |
|---|---|
| Com and `IpduM` for FlexRay | FlexRay job tasks 1 and 3, core 2 |
| Com for CAN | 5 ms task, core 5 |
| Com for LIN | 10 ms task, core 2 |
| `ComM` | one main function per network, in a task of that network; partial networks in FlexRay job task 3 |
| `PduR`, `LdCom`, `Nm` | no periodic function in a task: they run in the context of the caller |

##### AUTOSAR mapping
| AUTOSAR module | In the package |
|---|---|
| Com, PduR, IpduM, LdCom, ComM, Nm | folders with the same names |
| CDD contribution to the communication stack | `neo_ComStackCdd` |
| SecOC, E2E | not here: `NeoSecServices`, `NeoE2EServices` |

##### Related topics
- [Com Services](../../../11_Basic-Software/04_Com-Services/README.md)
- [Mode Management](../../../11_Basic-Software/01_Mode-Management/README.md): ComM
- [Protected Communication](../../../11_Basic-Software/07_Protected-Communication/README.md)
- [End-to-End Flows](../../../13_End-to-End-Flows/README.md)

#### 4. Elsewhere
On a Linux gateway the `can-gw` module of the kernel routes CAN frames and can modify them. That is a part of the role of PduR.
`cantools` generates C code from a DBC file that packs and unpacks messages. That is a part of the work of Com.

### Summary Section
<!-- Written by me, from memory, after practising. -->
