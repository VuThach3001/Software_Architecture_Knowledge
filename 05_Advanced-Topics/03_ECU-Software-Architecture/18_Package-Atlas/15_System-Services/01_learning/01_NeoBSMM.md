---
id: atlas-system-services-n-01-neobsmm
title: "NeoBSMM — the mode manager with its rules"
kind: package
packages: [NeoBSMM, NeoESM, NeoComVeh, NeoComDia, NeoComServices, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWModeManager, section: "7.1, 7.1.4, 7.2, 7.2.3" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM_Init, BswM_MainFunction] }
    - { package: NeoBSMM, path: "NeoBSMM/neo_BswM_ConfigTools" }
    - { package: NeoConf, path: "NeoConf/NeoBSMM/BswM/BswM_Common_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoBSMM/BswM/BswM_Appl.c" }
    - { package: configuration_output, path: "_neoout/BswM_Cfg_RL.c" }
    - { package: configuration_output, path: "_neoout/BswM_Report.html" }
status: reviewed
---

# Cornell Notes

## Topic: NeoBSMM — the mode manager with its rules

### Cue Column
- Which part of the mode manager is static code, and which part is generated?
- In which packages do you change a rule?
- Where do you see all rules as pictures?
- Which mode questions belong to `NeoESM` or `NeoSysB` and not here?

### Notes Section

#### 1. Essence
The Basic Software Mode Manager (BswM) receives mode requests and mode changes from other modules. **Mode arbitration**
evaluates rules on them (SWS BswM 7.1). **Mode control** then runs a list of actions, for example "start this group of PDUs"
(7.2). BswM has no built-in policy: the rules are configuration. General topic:
[Mode Management](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoBSMM` holds BswM: the engine that evaluates rules, the generator that builds the rule tables, and a tool that draws
the rules. The rules of this project deal with communication: which PDU groups run in which state of a network.

##### Position
Cluster *System Services*, layer services. State managers and Dcm report to BswM; BswM acts on Com, Nm and the LIN
schedule.

```mermaid
flowchart LR
  SM["CanSM, FrSM, LinSM<br/>state of a bus"] -->|"current state"| B["BswM<br/>in NeoBSMM"]
  DCM["Dcm in NeoComDia"] -->|"communication control"| B
  B -->|"PDU groups"| COM["Com"]
  B -->|"enable, disable"| NM["Nm"]
  B -->|"schedule"| LSM["LinSM"]
  E["EcuM in NeoESM"] -->|"init"| B
  V["NeoComVeh, NeoComDia<br/>rules"] -.->|"generation"| B
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#3a3000
  class SM,DCM,B,COM,NM,LSM,E srv
  class V cdd
```
*Solid arrows are calls at run time. The dashed arrow shows that the rules come from other packages, before the build.*

##### Folder tree
| Module folder | Role |
|---|---|
| `BswM` | The engine, its generator, the parameter definition and samples for the project files |
| `neo_BswM_ConfigTools` | Writes a report in HTML with one graph per rule |
| `__NeoBSMM` | Package level: metadata |

##### Files by role
- **Static C, requests**: one file per requesting module, for example `BswM_CanSM.c`, `BswM_Dcm.c`, `BswM_EcuM.c`. Each file holds
  the function that this module calls.
- **Static C, engine**: private files for mode ports, rules, action lists and deferred requests.
- **Generator**: templates (`.xpt`), helper functions (`.ext`), checks (`.chk`) and workflows (`.mwe`).
- **Samples**: `BswM_Appl.c_tpl` and `BswM_Cfg_SchM.h_tpl`. The project copies and adapts them.

##### Configuration and generated output
| Values | Where |
|---|---|
| General settings | `NeoConf/NeoBSMM/BswM/BswM_Common_EcucValues.arxml` |
| Lock of the module; hook for generated code of a wrong version | `BswM_Cfg_SchM.h` and `BswM_Appl.c` in the same folder |
| Rules for CAN, FlexRay and LIN | `NeoComVeh` |
| Rules for diagnosis | `NeoComDia` |

| Generated in `_neoout` | Content |
|---|---|
| `BswM_Cfg_MRP.c` | Mode request ports |
| `BswM_Cfg_LE.c` | Logical expressions, the conditions |
| `BswM_Cfg_RL.c` | Rules |
| `BswM_Cfg_AC.c` | Action lists |
| `BswM_PBcfg.c` | The configuration set that `BswM_Init` receives |
| `BswM_Report.html` | All ports and rules as text and graphs |

> [!TIP]
> Read the report before the generated C code. The graph of a port answers the question "this state changed, what can
> happen now?".

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `CanSM`, `FrSM`, `LinSM` | Current state of a network |
| In | `Dcm` | Request to switch reception or transmission |
| In | Other modules | A general request with a user number |
| Out | `Com` | Start and stop of PDU groups |
| Out | `Nm` | Network management on or off |
| Out | `LinSM` | Choice of a schedule table |
| Out | Communication layer | Callouts: functions that the configuration names |

##### Scheduling
EcuM calls `BswM_Init` in its second start phase, after the OS has started. A request is stored and, if it is not
deferred, evaluated at once in the context of the caller. `BswM_MainFunction` is a cyclic function that handles deferred work.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Mode arbitration (7.1) | Engine plus generated ports, expressions and rules |
| Mode control (7.2) | Generated action lists |
| Triggered and conditional lists (7.2.3) | A property of each list in the configuration |
| ECU life cycle | not here: EcuM in `NeoESM` and system control in `NeoSysB` |

##### Related topics
- [Mode Management](../../../11_Basic-Software/01_Mode-Management/README.md): the rules, their order and the behaviour after a start
- [Com Services](../../../11_Basic-Software/04_Com-Services/README.md): PDU groups and network management
- [NeoESM](08_NeoESM.md) and [NeoSysB](11_NeoSysB.md): start, run and shutdown of the ECU

#### 4. Elsewhere
Outside AUTOSAR, the same decisions are often written as `if` statements in several modules, so no single place shows
all of them.

### Summary Section
<!-- Written by me, from memory, after practising. -->
