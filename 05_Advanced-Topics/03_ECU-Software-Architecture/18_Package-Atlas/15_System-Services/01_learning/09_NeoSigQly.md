---
id: atlas-system-services-n-09-neosigqly
title: "NeoSigQly — one set of words for signal quality"
kind: package
packages: [NeoSigQly, NeoDELib, NeoSysA, NeoDSMBas, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.3.1.8, 5.6.22" }
  code:
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_GlbDefn" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_GlbDefn_Ar" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_Srv", symbols: [NeoSigQly_Set, NeoSigQly_GetPermission, NeoSigQly_Copy] }
    - { package: NeoSigQly, path: "NeoSigQly/__NeoSigQly" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data/neosigqly_srv_dat.h" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSigQly — one set of words for signal quality

### Cue Column
- What does a receiver learn from the quality that it cannot see in the value?
- Why does the package contain no C file?
- Why are the states described twice, once for native code and once for AUTOSAR?
- What is the difference between `NeoSigQly` and `NeoDSQ`?

### Notes Section

#### 1. Essence
A signal value alone does not tell how it was made. It can be measured, calculated from a model, or a substitute after a
defect. So the sender also sends a **quality**, and the receiver decides whether that is good enough. AUTOSAR knows a smaller
form of this: a sender can mark a data element as invalid (SWS RTE 4.3.1.8), and a receiver can ask for its status (5.6.22).
General topic: [RTE](../../../../../02_Software/19_AUTOSAR/04_RTE/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSigQly` defines the list of quality states and three small functions to use them. All packages use the same words, so a
receiver understands the quality of any sender.

##### Position
Cluster *System Services*. It is a library: users include its header, and nothing calls it from below.

```mermaid
flowchart LR
  DEF["NeoSigQly_GlbDefn<br/>texts of the states"] --> SRV["NeoSigQly_Srv<br/>type, constants, functions"]
  SRV --> TX["Sender, for example<br/>NeoDELib"]
  TX -->|"value + quality"| RX["Receiver"]
  SRV --> RX
  RX -->|"good enough"| USE["Use the value"]
  RX -->|"not good enough"| ALT["Use another way"]
  DEFA["NeoSigQly_GlbDefn_Ar<br/>same list for AUTOSAR"] --> SWC["Component<br/>with ports"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class DEF,SRV,DEFA srv
  class TX,RX,USE,ALT,SWC app
```
*The quality travels beside the value. The receiver decides, not the sender.*

##### Folder tree
| Module folder | Role |
|---|---|
| `NeoSigQly_GlbDefn` | Text for each number of a state, for native code and measurement tools |
| `NeoSigQly_GlbDefn_Ar` | The same texts as an AUTOSAR conversion method, for descriptions of components |
| `NeoSigQly_Srv` | Type of the quality, constants of the states, and the functions |
| `__NeoSigQly` | Collector header `neosigqly.h`, the only file that a user includes |

##### Files by role
- **Headers**: public header and a file with inline functions. An **inline** function is copied into the caller by the compiler,
  so the package needs no C file.
- **Descriptions**: `*_neoparvar.xml` for native code, one ARXML file for AUTOSAR.

The states, in the order of their numbers:

| State | Meaning |
|---|---|
| `NOTCALC` | Not calculated yet |
| `INIT` | Initial value |
| `OK` | Measured or calculated as intended |
| `MODEL` | Value from a model |
| `REPLACEMENT` | Substitute value |
| `FROZEN` | Last good value is held |
| `INVALID` | Do not use |

| Function | Use |
|---|---|
| Set | The sender writes a state |
| Get permission | The receiver asks: is this state in the set of states that I accept? |
| Copy | A component passes the quality of its input to its output |

The name of a quality signal ends with `_Sq`. So a reader finds the pair of value and quality at once.

The constant of a state is a **mask with one bit**, but the signal stores the **number** of the state. So a receiver can join several
constants to one mask of accepted states. Do not compare a quality signal directly with a constant; use the functions.

##### Configuration and generated output
There is no configuration: no folder in `NeoConf` and no generator. The build turns the native description into the header
`neosigqly_srv_dat.h` in `_neogen`, as it does for every component.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Device components, for example from `NeoDELib` | Set and copy a state |
| In | Application packages | Ask for permission |
| Out | Service library in `NeoSrvPT` | Small bit functions, included as a header |

##### Scheduling
No own process. The functions run in the task of the caller.

##### AUTOSAR mapping
| AUTOSAR | Relation |
|---|---|
| Invalidation of a data element (RTE 4.3.1.8) | Similar purpose, but only "valid" or "invalid" |
| Conversion method in a component description | `NeoSigQly_GlbDefn_Ar` provides one |
| Standard module | none |

> [!WARNING]
> `NeoDSQ` in `NeoDSMBas` sounds alike. It belongs to the fault manager: a component reports a quality there, and it becomes one
> input for the permission of functions. `NeoSigQly` only defines words and helper functions.

##### Related topics
- [Application Architecture](../../../12_Application-Software/01_Application-Architecture/README.md): device components and the quality of their signals
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): other packages that consist of functions only
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md): `NeoDSQ` and permissions

#### 4. Elsewhere
Other systems solve the same task with a status field beside the value or with reserved values of the signal itself.

### Summary Section
<!-- Written by me, from memory, after practising. -->
