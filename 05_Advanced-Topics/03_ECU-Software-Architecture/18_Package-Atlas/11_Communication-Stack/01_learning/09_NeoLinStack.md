---
id: atlas-communication-stack-n-09-neolinstack
title: "NeoLinStack — the LIN bus modules with their transport layer"
kind: package
packages: [NeoLinStack, NeoComServices, NeoComVeh, NeoComDia, NeoComPtc, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_LINInterface, section: "7.2, 7.6.3" }
    - { release: R19-11, document: SWS_LINDriver, section: "7.4" }
    - { release: R19-11, document: SWS_LINStateManager, section: "7.1" }
  code:
    - { package: NeoLinStack, path: "NeoLinStack" }
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinIf_ScheduleTableProc.c" }
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinIf_Tp_MainFunction.c" }
    - { package: NeoLinStack, path: "NeoLinStack/neo_Lin" }
    - { package: NeoConf, path: "NeoConf/NeoLinStack" }
    - { package: configuration_output, path: "_neoout/LinIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/LinIf_Tp_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoLinStack — the LIN bus modules with their transport layer

### Cue Column
- Which file prefix marks the LIN transport layer, and in which folder is it?
- Which AUTOSAR role of the CAN stack does not exist here?
- Why are there two driver folders, `Lin` and `neo_Lin`?
- Which module decides which frame comes next on the bus?

### Notes Section

#### 1. Essence
LIN is a cheap, slow bus with one master and several slaves. A slave only answers when the master sends a header. The master
follows a *schedule table*, a list of frames with a delay for each. General topics:
[LIN](../../../../../03_Interfaces-and-Protocols/05_Automotive/02_LIN/README.md) and
[Communication Stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoLinStack` holds the modules for the bus type LIN. It differs from the CAN and FlexRay packages in two points:

- It **includes its transport layer**. For CAN and FlexRay this layer is in `NeoComPtc`.
- It has **no network management module**. The master puts the bus to sleep with a command.

##### Position
Cluster *Communication Stack*. The driver belongs to the microcontroller layer, `LinIf` and `LinTrcv` to the ECU abstraction, and
`LinSM` to the services.

```mermaid
flowchart TB
  PR["PduR"]
  CM["ComM"]
  BM["BswM"]
  DG["NeoComDia<br/>diagnostic client"]
  SM["LinSM"]
  subgraph L["Folder LinIf"]
    TP["LinTp part"]
    IF["LinIf part<br/>schedule tables"]
  end
  DR["Lin, neo_Lin"]
  TR["LinTrcv"]
  PR --- IF
  PR --- TP
  TP --- IF
  CM --> SM
  BM -->|"schedule request"| SM
  DG -->|"schedule request"| SM
  SM --> IF
  IF --- DR
  IF --> TR
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class PR,CM,BM,DG,SM,TP srv
  class IF,TR ecu
  class DR mcal
```
*Two modules share one folder. Requests for another schedule table always go through `LinSM`.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `Lin` | Driver, standard part: API and generation | How is a header sent? |
| `neo_Lin` | Driver, controller-specific part | Which registers are used? |
| `LinIf` | Schedule tables and frames; files `LinIf_Tp_*` and `LinTp.h` are the transport layer | Is the frame in the running table? |
| `LinSM` | State of the network, requests for schedule tables | Which table was requested? |
| `LinTrcv` | Mode of the transceiver, switched by pins | Is the transceiver awake? |

##### Files by role
- **Static C**: `LinIf` and `LinSM` have one file per service. The drivers and `LinTrcv` have one or two files.
- **Generators**: Xpand (`.xpt`, `.ext`, `.chk`) in most modules, Java with FreeMarker (`.ftl`) in `LinSM`.
- **One manifest for two folders**: `Lin.neobam` also expands the templates of `neo_Lin`, so the driver is generated in one step.
- **Hooks**: `LinIf_MonitoringHook.c_tpl` is a sample. The vehicle layer supplies the filled version in
  `NeoComVeh/NeoComScl_NetMtrx`.

##### Configuration and generated output
| Values | Where |
|---|---|
| Driver, interface, transceiver pins | `NeoConf/NeoLinStack/Lin`, `LinIf`, `LinTrcv` |
| Switches of all modules, values per bus | `NeoComVeh/NeoComScl_NetMtrx` |
| Frames and schedule tables | derived from the network database by `neo_Nds` |
| Transport connections to sub-nodes | a values file in `NeoComPtc/__NeoComPtc` |

| Generated in `_neoout` | Content |
|---|---|
| `Lin_Cfg.*`, `Lin_PBcfg.c` | Channels and timing of the driver |
| `LinIf_Cfg.*`, `LinIf_PBcfg.c` | Frames and schedule tables |
| `LinIf_Tp_Cfg.h`, `LinIf_Tp_PBcfg.c` | Transport connections |
| `LinSM_Cfg.*`, `LinSM_PBcfg.c`, `LinTrcv_Cfg.*` | State manager and transceiver |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Up, data | `PduR` | Frames of `LinIf`, messages of the LinTp part |
| Up, control | `ComM`, `BswM` | Requested mode in; current state and current schedule out |
| In | `BswM`, `NeoComDia` | Requests for a schedule table, through `LinSM` |
| Down | `Dio` | Pins of the transceiver |

##### Scheduling
`LinSM` and `LinIf` run one after the other in the same cyclic task. The schedule therefore moves in steps of this
period. `LinIf` asks the driver for the state of the last frame, so the stack needs no LIN interrupt in the list of the
operating system.

##### AUTOSAR mapping
| AUTOSAR module | In the package |
|---|---|
| Lin | `Lin` with `neo_Lin` |
| LinIf | `LinIf` |
| LinTp (SWS_LINInterface 7.6.3) | `LinIf`, files `LinIf_Tp_*` |
| LinSM, LinTrcv | folders with the same names |
| Nm for LIN | no module |

##### Related topics
- [Other Buses](../../../11_Basic-Software/06_Other-Buses/README.md): LIN stack
- [Mode Management](../../../11_Basic-Software/01_Mode-Management/README.md): BswM and ComM
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md)

#### 4. Elsewhere
A small LIN master without AUTOSAR needs only a UART with a break function, a timer and one table in a `for` loop. The state
manager and the router become useful when LIN shares its services with other buses.

### Summary Section
<!-- Written by me, from memory, after practising. -->
