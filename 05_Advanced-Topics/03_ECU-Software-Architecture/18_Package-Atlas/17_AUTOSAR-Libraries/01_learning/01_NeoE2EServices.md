---
id: atlas-autosar-libraries-n-01-neoe2eservices
title: "NeoE2EServices — CRC and end-to-end protection as generated libraries"
kind: package
packages: [NeoE2EServices, NeoConf, NeoComVeh, Rte, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CRCLibrary, section: "1, 8.3" }
    - { release: R19-11, document: SWS_E2ELibrary, section: "8.3, 12.1" }
    - { release: R19-11, document: SWS_E2ETransformer, section: "5" }
  code:
    - { package: NeoE2EServices, path: "NeoE2EServices/Crc" }
    - { package: NeoE2EServices, path: "NeoE2EServices/E2E" }
    - { package: NeoE2EServices, path: "NeoE2EServices/E2EXf" }
    - { package: NeoE2EServices, path: "NeoE2EServices/neo_E2EProtnWrpr" }
    - { package: NeoConf, path: "NeoConf/NeoE2EServices" }
status: reviewed
---

# Cornell Notes

## Topic: NeoE2EServices — CRC and end-to-end protection as generated libraries

### Cue Column
- Which module calculates a check number, and which one protects a message?
- Where is the C code of these libraries, if the package has no C file?
- What is the difference between the transformer and the wrapper?
- In which two places do I look for a configuration value?

### Notes Section

#### 1. Essence
A **CRC** is a check number over a block of data. **End-to-end protection** (E2E) adds more information, for example a
counter, so that a receiver also notices lost, repeated or misrouted data. The E2E library uses the CRC library.
General topic: [End-to-End Protection](../../../../../02_Software/19_AUTOSAR/15_End-to-End-Protection/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoE2EServices` holds the CRC library, the E2E library and two ways to reach the E2E library: a transformer for the
RTE and a wrapper for glue code. It is the only package with the `Crc` library. The math libraries in `NeoSrvLibs` do not
contain it.

##### Position
Cluster *AUTOSAR Libraries*, layer library. Code of any layer may call a library directly.

```mermaid
flowchart TB
  R["RTE"] --> X["E2EXf<br/>transformer"]
  G["Glue code of<br/>a message"] --> W["neo_E2EProtnWrpr<br/>wrapper"]
  X --> L["E2E<br/>protect, check"]
  W --> L
  L --> C["Crc<br/>check numbers"]
  O["Other modules,<br/>e.g. memory stack"] --> C
  classDef rte fill:#ffe4b3,color:#4a3208
  classDef srv fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class R rte
  class X,W,L,C srv
  class G,O oth
```
*Two entrances lead to one E2E library. The CRC library at the bottom also serves modules that have nothing to do with E2E.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `Crc` | CRC library | How is a check number calculated? |
| `E2E` | Protect and check functions, state machine | What happens to counter and check number? |
| `E2EXf` | E2E transformer | How does the RTE reach the E2E library? |
| `neo_E2EProtnWrpr` | Wrapper with one set of functions per configured message | How does glue code reach the E2E library? |
| `__NeoE2EServices` | Description of the package itself: name and version | Which delivery is this? |

##### Files by role
All four modules are built in the same way. Learn one, and you can read the others:

- **Manifest** (`*_NEOBAM.arxml`): announces the build steps of the module.
- **Parameter definition** (`*_EcucParamDef_confrules.arxml`): which settings exist.
- **Validator** (`*_Validate.oaw`, `*.chk`): rules that a configuration must meet.
- **Generator** (`*_Generate.oaw`, `*.xpt`, `*.ext`): a workflow, the templates and their helper functions.
- **Forwarder** (only `E2EXf`): writes configuration values before the generation.
- **Private headers** (only `Crc`): access to CRC units in hardware, one header per device family.

There is no ready C source file. The code exists only as templates. `E2E` also brings two header templates (`*.h_tpl`) that a
project can complete.

##### Configuration and generated output
| Question | Look here |
|---|---|
| Values set by the project | `NeoConf/NeoE2EServices`, one folder per module |
| Values that belong to a message on the network | Next to the network data, in `NeoComVeh/NeoComScl_NetMtrx` |
| Settings of the transformer for one signal group | Created by the forwarder. Only general settings are in `NeoConf` |
| Generated code | `_neoout`: `Crc.c`, `E2E.c` with one file per profile, `E2EXf.c`, `neo_E2EWP.c` |

The build merges values from both places. So a search in the project folder alone can miss a setting.

> [!TIP]
> To understand the code, read the generated file in `_neoout`. To change it, go to the values or to the template.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Modules of any layer | CRC functions on a block of bytes |
| In | RTE | Transformer functions of `E2EXf` |
| In | Glue code of the communication stack | Inline functions of the wrapper |
| Inside | `E2E` to `Crc` | Check number of the protected data |
| In, at build time | General transformer module of the RTE | The forwarder of `E2EXf` reads and extends its values |

A library keeps no state of its own. The caller, the transformer or the wrapper supplies the state of a message.

##### Scheduling
None. The functions run in the context of their caller.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| CRC library (SWS_CRCLibrary 8.3) | `Crc` |
| E2E library (SWS_E2ELibrary 8.3) | `E2E` |
| E2E transformer (SWS_E2ETransformer) | `E2EXf` |
| E2E protection wrapper (SWS_E2ELibrary 12.1, a usage hint) | `neo_E2EProtnWrpr` |

The standard gives the wrapper to the software component that uses it. Here it is one module for the whole ECU.

##### Related topics
- [Protected Communication](../../../11_Basic-Software/07_Protected-Communication/README.md): how the four modules are built,
  step by step
- [Communication Stack](../../11_Communication-Stack/README.md): the packages that carry the messages
- [Configuration Process](../../../03_Configuration-Process/README.md): manifests, validators and forwarders

This page says nothing about which protection a particular message has.

#### 4. Elsewhere
In a small project, a hand-written CRC function and a counter per message often do the same job without a generator.

### Summary Section
<!-- Written by me, from memory, after practising. -->
