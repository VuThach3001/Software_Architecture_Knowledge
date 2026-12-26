---
id: atlas-workspace-folders-n-03-forwarded-values
title: "_neofwd — the converted schedule and the record of forwarded values"
kind: package
packages: [forwarded_values, NeoConf, NeoOs, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.3, 3.6.2.9" }
  code:
    - { package: forwarded_values, path: "_neofwd" }
    - { package: forwarded_values, path: "_neofwd/ecuc_configuration_values_fwd.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: _neofwd — the converted schedule and the record of forwarded values

### Cue Column
- Two files lie in `_neofwd`. Which one is an input and which one is a record?
- A container is in the generated code, but nobody wrote it in `NeoConf`. How do I find the author?
- Does the software build read this folder?
- How do I change a forwarded value?

### Notes Section

#### 1. Essence
Many values of one module follow from another module. A component that wants to store data needs a block in the memory configuration. AUTOSAR
derives such values from the needs of the components (TR_Methodology 2.7.3). It leaves the way to the tool. In the reference package a module
**forwards** values: an action writes them into the configuration of another module. General topic:
[ECU Configuration](../../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md).

#### 2. In the Reference Package

##### Purpose
`_neofwd` keeps generated configuration values away from the values that people wrote. The two files in it have different jobs.

| Question | Answer |
|---|---|
| Who writes it? | The schedule converter writes one file, the configuration framework the other one |
| In which stage? | The converted schedule **before** phase 1, the record of forwarded values at the **end** of phase 1 |
| Who reads it? | Phase 1 reads the converted schedule. People read the record. Phase 2 reads neither. |
| May I edit it? | No. Each run writes both files again. |
| May I delete it? | Yes. Then the converter and phase 1 must run again. Phase 2 follows, because `_neoout` is new. |

##### Position
Cluster *Workspace Folders*. It belongs to phase 1.

```mermaid
flowchart LR
  S["Process<br/>schedule"] --> K["Converter"]
  K --> T["Converted<br/>schedule"]
  T --> M["Values in memory<br/>phase 1"]
  F["Forwarding<br/>actions"] --> M
  M --> G["Generators"]
  M -->|"at the end"| E["Record of<br/>forwarded values"]
  E --> H["People"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class S,F inp
  class T,E out
  class K,M,G,H oth
```
*Only the converted schedule (left) goes into phase 1. The record (right) comes out of it and has no reader in the build.*

##### Folder tree
There are no subfolders. The folder holds two ARXML files.

| File | Content |
|---|---|
| Converted schedule | The process schedule of the project in the form of configuration values for `neo_OsArSchedExtn` |
| `ecuc_configuration_values_fwd.arxml` | All values that one action forwarded to a module |

##### Files by role
The second file is the more useful one for a search. Each forwarded container has a mark. It names the **action** that wrote it and the script or
Java file of this action. A mark can also say that a container was removed.

| Problem | Open first |
|---|---|
| A container has no author in `NeoConf` | The record. Search the name of the container and read the mark. |
| A container from `NeoConf` is missing in the output | The record. Look for the mark of a deletion. |
| A process is in the wrong task | The schedule file in `NeoConf`, then the converted schedule |
| The converter failed | The log of the converter in `_neolog`, not this folder |

##### Configuration and generated output
To change a forwarded value, change its source:

1. Read the name of the action in the mark.
2. Find the module that owns the action. The name of the action starts with the name of the module in most cases.
3. Find the source: a description of a component, a value of the forwarding module, or the switch that enables the action.
4. Change it there and run phase 1.

The record does not contain the values that people wrote. So it is never the complete configuration of a module. For the complete view use
the report or the completed values in [_neoout](02_configuration_output.md).

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `NeoConf/NeoOsShell` | The process schedule, through the converter |
| In | Forwarding actions of the modules | Containers with the mark of the author |
| Out | `neo_OsArSchedExtn` in phase 1 | The converted schedule |
| Out | Reader | The answer to "who added this?" |

During the run, the values go from module to module in the memory of the framework. The record is only saved at the end. A generator therefore never
reads it.

##### Scheduling
Nothing in the folder runs in the ECU. But the converted schedule describes what will run: it is the origin of the process lists per task.

##### AUTOSAR mapping
| AUTOSAR | Here |
|---|---|
| ECU configuration values (TR_Methodology 3.6.2.9) | All sources together: `NeoConf`, package folders and the forwarded values |

AUTOSAR allows more than one source for the values of a module. A separate file for forwarded values is a solution of this package.

##### Related topics
- [Configuration Process](../../../03_Configuration-Process/README.md): how forwarding works
- [OS and Scheduling](../../../09_OS-and-Scheduling/README.md): from the schedule to the tasks
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): the border between the phases
- Package: [System Services](../../15_System-Services/README.md) with `NeoOs`

#### 4. Elsewhere
The same rule helps in every generator project: store derived values in their own file and note who made them. A lock file of a package manager is a
similar record. Nobody writes it by hand, and it shows what the tool decided.

### Summary Section
<!-- Written by me, from memory, after practising. -->
