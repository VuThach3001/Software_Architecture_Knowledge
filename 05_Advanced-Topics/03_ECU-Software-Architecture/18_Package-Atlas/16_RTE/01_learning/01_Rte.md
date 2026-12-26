---
id: atlas-rte-n-01-rte
title: "Rte — the inputs of the generated runtime environment"
kind: package
packages: [Rte, NeoConf, NeoOs, generated_intermediates, configuration_output, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.4.2, 7.1" }
  code:
    - { package: Rte, path: "Rte" }
    - { package: Rte, path: "Rte/Rte_Rips_SRCom" }
    - { package: Rte, path: "Rte/Rte_TimerStimulation" }
    - { package: NeoConf, path: "NeoConf/Rte" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_rte_ecucvalues.arxml" }
    - { package: NeoConf, path: "NeoConf/SWAdp/swadp.c", symbols: [Rte_Start_Proc] }
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen" }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/rtegen.log" }
status: reviewed
---

# Cornell Notes

## Topic: Rte — the inputs of the generated runtime environment

### Cue Column
- What is in the package `Rte`, and what is not?
- In which folders do `Rte.c`, the task bodies and the component headers lie?
- Which folder do you open when a runnable sits in the wrong task?
- What are RTE plugins, and where does their code appear?
- Who starts the RTE?

### Notes Section

#### 1. Essence
The runtime environment (RTE) connects software components with each other and with the basic
software. It is generated for each ECU: a tool reads the descriptions of all components and the
ECU configuration, and writes C code (SWS_RTE 3.4.2). A plugin can take over the code for certain
connections (SWS_RTE 7.1). General topic:
[RTE](../../../../../02_Software/19_AUTOSAR/04_RTE/README.md).

#### 2. In the Reference Package

##### Purpose
`Rte` is a small package with a misleading name. It does **not** contain the RTE. It holds what the
generator needs beside the component descriptions: the parameter definitions, header templates, two
plugins with their generators and a timer helper. The build creates the RTE itself.

##### Position
Cluster *RTE*, layer: rte. Application components are above the generated RTE, the basic software and
the OS are below it.

```mermaid
flowchart LR
    PKG["Rte package:<br/>definitions, plugins"] --> GEN["RTE generator"]
    CFG["NeoConf:<br/>RTE settings"] --> GEN
    SWC["Component and BSW<br/>descriptions"] --> GEN
    SCH["Process schedule<br/>from NeoOs"] --> NCG["neortecfggen"]
    SWC --> NCG
    NCG -->|"task mapping, extract"| GEN
    GEN --> OUT["_neogen: Rte.c, task bodies,<br/>component headers"]
    PKG -->|"plugin generators"| PLG["_neoout:<br/>plugin output"]
    OUT --> IMG["ECU image"]
    PLG --> IMG
    classDef app fill:#cfe8ff,color:#17344d
    classDef rte fill:#ffe4b3,color:#4a2f00
    classDef os fill:#e0e0e0,color:#222222
    class SWC app
    class PKG,CFG,NCG,GEN,OUT,PLG rte
    class SCH,IMG os
```
*The package is only one of several inputs. The generated code appears in two places: the RTE in `_neogen`, the plugins in `_neoout`.*

##### Folder tree
| Module folder | What it is | AUTOSAR |
|---|---|---|
| `Rte` | Parameter definition of the RTE configuration, two header templates for the project | Rte |
| `Rte_Rips` | Common part of the plugins: module description, a header template, a memory copy function in C | RTE Implementation Plugin |
| `Rte_Rips_SRCom` | Plugin for sender-receiver communication: Java generator, templates, parameters | RTE Implementation Plugin |
| `Rte_Rips_CSSafety` | Plugin for client-server calls, built in the same way | RTE Implementation Plugin |
| `Rte_TimerStimulation` | C function that can derive the periodic ticks of the RTE from one fixed call rate | Extra module |
| `__Rte` | Description of the package, no code | – |

##### Files by role
- **Definitions:** `Rte_EcucParamDef_confrules.arxml` says which parameters an RTE configuration may
  have. It holds no project values.
- **Templates for the project:** `Rte_UserCfg.h_tpl`, `Rte_LdComTp_Cbk.h_tpl`, `Rte_Rips_Cfg.h_tpl`. The
  filled-in headers are in `NeoConf/Rte`.
- **Plugin generators:** Java classes and FreeMarker templates in the two plugin folders, each with a
  build action manifest (`*_NEOBAM.arxml`).
- **Static C:** only two files, the copy function and the timer helper.

##### Configuration and generated output
Three places hold inputs that a person edits:

| Place | Content |
|---|---|
| `NeoConf/Rte` | Headers for the project: how the RTE takes short locks, tick time of the plugins, memory sections. Also ARXML values for the plugins |
| `NeoConf/__CONFIG` | ARXML files: top-level composition, ECU extract, settings of the RTE and of the plugins |
| Process schedule in `NeoConf/NeoOsShell` | Which process runs in which task. The scheduling extension in `NeoOs` exports it, and `neortecfggen` turns the export into the RTE task mapping |

Everything else is generated:

| Where the output lies | What you find there |
|---|---|
| `_neogen/neobuild/module/rtegen/neortecfggen` | RTE configuration values, ECU extract and flat view |
| `_neogen/neobuild/filegroup/src_files/rtegen` | `Rte.c`, `Rte_Lib.c` and one C file per task body |
| `_neogen/neobuild/filegroup/includes/rtegen` | `Rte_<Component>.h`, `Rte_Type.h`, and the `SchM_<Module>.h` headers of the BSW scheduler |
| `_neogen/neobuild/module/rtegen` | Descriptions for later tools: `Rte_BSWMD.arxml`, `Rte_McSupportData.arxml`, `iocNeeds.arxml` |
| `_neoout` | Everything the plugin generators write (`Rte_Rips_*`), C code included |
| `_neolog/neobuild/module/rtegen` | Log and error report of the generator |

Never edit these files. The next build overwrites them. To move a runnable to another task, change the
schedule. To give a component a new `Rte_Read`, change its description.

The generator is a commercial tool and not part of the package. Its place is
[Tool inventory](../../../16_Tool-Inventory/README.md).

##### Interfaces in and out
- **Into the generator:** the component and module descriptions of nearly all packages, listed in
  `autosar_files_all.lst` in `_neogen/neobuild/module/rtegen`.
- **Upwards at run time:** the API macros in the header of each component.
- **Downwards at run time:** OS services, Com, BSW services through their ports, and the IOC when data
  crosses a partition.
- **To other tools:** the OS generator reads the IOC needs. The measurement chain reads the measurement
  support file.

##### Scheduling
The RTE has no task of its own. It *is* the content of the tasks: each generated task body calls its
runnables and BSW main functions in order. `Rte_Start_Proc` in `NeoConf/SWAdp` calls `Rte_Start` early in
an init task.

##### AUTOSAR mapping
| AUTOSAR | In the reference package |
|---|---|
| Rte | Generated into `_neogen` from the inputs above |
| SchM (BSW scheduler) | Generated by the same run as `SchM_*.h`. Many lock functions come from hand-written `*_Cfg_SchM.h` headers instead |
| RTE Implementation Plugins | `Rte_Rips` and its two plugin folders |
| None | `Rte_TimerStimulation` |

##### Related topics
- [RTE and legacy processes](../../../10_RTE-and-Legacy-Processes/README.md): package tour, generated files, plugins
- [Code generation](../../../05_Code-Generation/README.md): the two generator runs
- [OS and scheduling](../../../09_OS-and-Scheduling/README.md): the schedule and the task bodies
- [System services atlas](../../15_System-Services/README.md): the package `NeoOs`

#### 4. Elsewhere
ROS 2 is an open system with a similar idea. A package describes its messages and services in small
[interface files](https://github.com/ros2/ros2_documentation/blob/humble/source/Concepts/Basic/About-Interfaces.rst),
and tools generate source code from them. The connections are different: nodes
[find each other at run time](https://github.com/ros2/ros2_documentation/blob/humble/source/Concepts/Basic/About-Discovery.rst),
while the RTE generator reads the connections from the component descriptions before compilation.

### Summary Section
<!-- Written by me, from memory, after practising. -->
