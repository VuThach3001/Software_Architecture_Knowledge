---
id: atlas-communication-stack-n-02-neocomco
title: "NeoComCo — who needs the bus, and why"
kind: package
packages: [NeoComCo, NeoComServices, NeoCanStack, NeoComVeh, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COMManager, section: "7.1.5, 7.2" }
    - { release: R19-11, document: SWS_NetworkManagementInterface, section: "7.1, 7.7.2" }
  code:
    - { package: NeoComCo, path: "NeoComCo/NeoComCo_Lyr/neocomco_lyr_commusrif.c" }
    - { package: NeoComCo, path: "NeoComCo/NeoNmAppl_Adpr/neonmappl_adpr.c" }
    - { package: NeoComCo, path: "NeoComCo/NeoNmAppl_Std" }
    - { package: NeoComCo, path: "NeoComCo/NeoNmAppl_UsrData/neonmappl_usrdata.c" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: configuration_output, path: "_neoout/neocomco_lyr_commusrif_cfg.c" }
    - { package: configuration_output, path: "_neoout/neonmappl_std_nm_lcfg.c" }
status: draft
---

# Cornell Notes

## Topic: NeoComCo — who needs the bus, and why

### Cue Column
- What does `NeoComCo` decide that ComM cannot decide?
- Which of its modules writes the user data of the network-management message?
- Why does the search for its C code lead to `_neoout`?
- Where are its values configured, although `NeoConf` has no folder for it?

### Notes Section

#### 1. Essence
In AUTOSAR the communication manager (ComM) collects requests from its *users* and asks the state managers to
open or close a network. Network management (Nm) keeps the bus awake as long as one node needs it. Neither of them
knows *why* an application needs the bus. General topics:
[Mode Management](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md) and
[Communication Stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoComCo` is the project layer on top of ComM and Nm. It gathers the reasons for communication, turns them into
requests for ComM users, and tells other control units why this one is awake. It moves no application signals.

> [!NOTE]
> Do not mix up the two "coordinators". `NeoComCo` coordinates the **demand** for communication.
> `NeoComScl_Coor` in `NeoComVeh` coordinates the **timing** of received and sent data.

##### Position
Cluster *Communication Stack*, layer services. It sits between the functions that need a bus and the modules ComM, Nm
and Com in `NeoComServices`.

```mermaid
flowchart TB
  APP["Functions that need a bus"]
  LYR["NeoComCo_Lyr<br/>collects demands"]
  STD["NeoNmAppl_Std<br/>wake-up states, Nm callbacks"]
  ADP["NeoNmAppl_Adpr<br/>older interface"]
  USR["NeoNmAppl_UsrData<br/>NM message content"]
  CM["ComM"]
  NM["Nm"]
  COM["Com"]
  APP --> LYR --> CM
  APP --> ADP --> STD --> LYR
  NM --> STD
  LYR --> USR --> COM
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef srv fill:#e6d9ff,color:#302448
  class APP app
  class LYR,STD,ADP,USR cdd
  class CM,NM,COM srv
```
*All reasons meet in `NeoComCo_Lyr`. It has one way out to ComM and one to the network-management message.*

##### Folder tree
| Module folder | Role |
|---|---|
| `NeoComCo_Lyr` | Stores the demands, applies the rules, calls ComM |
| `NeoNmAppl_Std` | Wake-up state machine and the callbacks that Nm calls |
| `NeoNmAppl_Adpr` | Keeps an older request interface and older state values alive |
| `NeoNmAppl_UsrData` | Fills the free bytes of the network-management message; also receives these messages from `CanIf` for `CanNm` |
| `__NeoComCo` | Package level: description of the process order |

##### Files by role
- **Static C**: one file each in `NeoComCo_Lyr`, `NeoNmAppl_Adpr` and `NeoNmAppl_UsrData`.
- **Templates** (`.xpt`) with helper functions (`.ext`) and a workflow (`.oaw`) in `NeoComCo_Lyr`, `NeoNmAppl_Std` and
  `NeoNmAppl_UsrData`. The code of `NeoNmAppl_Std` comes **only** from templates.
- **Manifests**: three `.neobam` files, one per generating module.
- **Parameter definitions**: own `*_ecucparamdef_confrules.arxml` files, because AUTOSAR defines no such module.

##### Configuration and generated output
`NeoConf` has no folder `NeoComCo`. The values are next to the network data in `NeoComVeh/NeoComScl_NetMtrx`: one file for
the ComM users and the status bits, and one for the wake-up reasons. Calibration then decides which demand needs which
network.

| Generated in `_neoout` | Content |
|---|---|
| `neocomco_lyr_commusrif_cfg.c`, `.h` | Users, demand rules, calls to ComM |
| `neonmappl_std_comm_lcfg.c` | Wake-up state machine |
| `neonmappl_std_nm_lcfg.c` | Callbacks for Nm |
| `neonmappl_usrdata_activebits_cfg.c`, `.h` | Status bits for the network-management message |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Application functions | "I need communication" with a user number |
| In | `Nm` | State change, remote sleep, received message |
| In | `CanIf` | Network-management frames, passed on to `CanNm` |
| Out | `ComM` | Requested mode per ComM user |
| Out | `Com` | Signals of the network-management message |

##### Scheduling
`NeoComCo_Lyr` and `NeoNmAppl_Std` run in the third FlexRay job task on core 2, once per bus cycle of 5 ms.
`NeoNmAppl_Adpr` and `NeoNmAppl_UsrData` run in the 10 ms task on core 2.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| ComM user (SWS_COMManager) | `NeoComCo_Lyr` acts as the caller for most users |
| State change notification of Nm (7.7.2) | callback in `NeoNmAppl_Std` |
| No standard module | the demand rules and the content of the user data |

ComM and Nm themselves are in `NeoComServices`, `CanNm` in `NeoCanStack`, `FrNm` in `NeoFrStack`.

##### Related topics
- [Com Services](../../../11_Basic-Software/04_Com-Services/README.md): network-management interface, communication coordinator
- [Mode Management](../../../11_Basic-Software/01_Mode-Management/README.md): ComM and BswM
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md)

#### 4. Elsewhere
In an ECU without this layer, each software component requests its own ComM user through the RTE. The knowledge why the
bus is awake is then spread over many components.

### Summary Section
<!-- Written by me, from memory, after practising. -->
