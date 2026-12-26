---
id: atlas-communication-stack-n-01-neocanstack
title: "NeoCanStack — the CAN bus modules, from the controller to network management"
kind: package
packages: [NeoCanStack, NeoComServices, NeoComPtc, NeoComVeh, NeoComCo, NeoIoExtDev, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANInterface, section: "7.1" }
    - { release: R19-11, document: SWS_CANDriver, section: "7.1" }
    - { release: R19-11, document: SWS_CANStateManager, section: "7.2" }
    - { release: R19-11, document: SWS_CANNetworkManagement, section: "7.1" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack" }
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Src_c.xpt" }
    - { package: NeoConf, path: "NeoConf/NeoCanStack" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: configuration_output, path: "_neoout/Can.c" }
    - { package: configuration_output, path: "_neoout/CanIf_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCanStack — the CAN bus modules, from the controller to network management

### Cue Column
- Which five CAN modules are in this package, and which CAN module is not?
- Where is the source code of the CAN driver?
- In which package do you find the CAN configuration values?
- Which package sits between CanIf and CanNm on reception?

### Notes Section

#### 1. Essence
A CAN stack brings frames from the controller to the PDU router and back. It also starts and stops the bus
and handles bus-off. AUTOSAR splits this work into a driver, an interface, a state manager, network management
and a transceiver driver. General topic:
[Communication Stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCanStack` holds everything that is specific to the bus type CAN and works on single frames. It ends where a
PDU is handed to the PDU router. Signals, routing and long diagnostic messages belong to other packages.

##### Position
Cluster *Communication Stack*. The driver is part of the microcontroller layer, `CanIf` and `CanTrcv` belong to the ECU
abstraction, `CanSM` and `CanNm` to the services.

```mermaid
flowchart TB
  UP["NeoComServices<br/>PduR, ComM, Nm"]
  TP["NeoComPtc<br/>CanTp, Xcp"]
  CO["NeoComCo<br/>NM receive function"]
  SM["CanSM"]
  NM["CanNm"]
  IF["CanIf"]
  DR["neo_Can"]
  TR["CanTrcv"]
  EXT["NeoIoExtDev<br/>device driver"]
  UP --- IF
  TP --- IF
  UP --> SM
  UP --> NM
  SM --> IF
  IF --> CO --> NM
  IF --- DR
  IF --> TR --> EXT
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#3a3000
  class UP,TP,SM,NM srv
  class IF,TR ecu
  class DR mcal
  class CO,EXT cdd
```
*`CanIf` is the hub of the data path. The control path from `NeoComServices` goes to `CanSM` and `CanNm` instead.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `neo_Can` | Driver for the M_CAN controller | How is a frame sent, received, or a bus-off detected? |
| `CanIf` | Maps CAN ids to PDU handles, checks lengths, calls the upper layer | Who gets this frame? |
| `CanSM` | Starts and stops a network, recovers from bus-off | Why is the bus not online? |
| `CanNm` | Network management messages and states | Why does the bus stay awake? |
| `CanTrcv` | Operating mode of the transceiver | Which mode does the transceiver have? |

##### Files by role
- **Static C**: `CanIf`, `CanSM`, `CanNm` and `CanTrcv` have normal C files, mostly one per service.
- **Driver source as a template**: `neo_Can` has **no C file**. Its code is the template `neo_CanMcan_Src_c.xpt`.
  You read the real source in `_neoout/Can.c`.
- **Generators**: `neo_Can`, `CanIf` and `CanSM` use Xpand templates (`.xpt`) with rules (`.chk`). `CanNm` and
  `CanTrcv` use Java with FreeMarker templates (`.ftl`).
- **Descriptions**: a build action manifest (`.neobam`) and a parameter definition (`*_EcucParamDef_confrules.arxml`)
  per module.
- **Samples to complete**: `*.h_tpl` and `*.c_tpl`, for example for the exclusive areas and for the device access of
  the transceiver.

##### Configuration and generated output
| Values | Where |
|---|---|
| Project values for the driver, `CanIf`, `CanTrcv` | `NeoConf/NeoCanStack/Can`, `CanIf`, `CanTrcv` |
| General switches of all five modules, values per bus | `NeoComVeh/NeoComScl_NetMtrx` |
| Frames and PDUs from the network database | derived by the generator `neo_Nds` in `NeoComVeh` |
| Transport and measurement PDUs | `NeoComPtc` and `NeoConf/NeoComPtc` |

So `NeoConf/NeoCanStack` shows only a part. For `CanSM` and `CanNm` it has no folder at all.

Output in `_neoout`: `Can.c`, `Can_Cfg.*`, `Can_PBcfg.c`, `CanIf_Cfg.h`, `CanIf_PBcfg.c`, `CanSM_PBcfg.c`,
`CanNm_Cfg.*`, `CanTrcv_Cfg.*` and one description (`*_Cfg_BSWMD.arxml`) per module.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Up, data | `PduR`, `CanTp`, `Xcp` | Receive indication, transmit request, confirmation |
| Up, control | `ComM`, `Nm`, `BswM` | Requested mode in, current state out |
| Sideways | `NeoComCo` | `CanIf` gives network-management frames to a function there, which passes them to `CanNm` |
| Down | `NeoIoExtDev` | `CanTrcv` reaches the transceiver through the driver of the device that contains it |

##### Scheduling
| Work | Context |
|---|---|
| Reception and transmit confirmation | CAN interrupt |
| Bus-off polling, controller mode, `CanSM`, `CanTrcv` | Fast communication task |
| `CanNm` | Slower cyclic task |

##### AUTOSAR mapping
| AUTOSAR module | In the package |
|---|---|
| Can (SWS_CANDriver) | `neo_Can` |
| CanIf, CanSM, CanNm, CanTrcv | folders with the same names |
| CanTp | not here: `NeoComPtc/CanTp` |

##### Related topics
- [CAN Stack](../../../11_Basic-Software/03_CAN-Stack/README.md): driver, interface, bus-off, network management, transceiver
- [Transport and Measurement Protocols](../../../11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md)
- [End-to-End Flows](../../../13_End-to-End-Flows/README.md): one signal from the bus to the application and back
- [CAN, the bus itself](../../../../../03_Interfaces-and-Protocols/05_Automotive/01_CAN/README.md)

#### 4. Elsewhere
In Linux, SocketCAN offers each CAN controller as a network interface, and applications use normal sockets. For bus-off there
is one setting instead of a state manager: `restart-ms` restarts the controller after a fixed time. Without it, somebody must
restart the interface by hand.

### Summary Section
<!-- Written by me, from memory, after practising. -->
