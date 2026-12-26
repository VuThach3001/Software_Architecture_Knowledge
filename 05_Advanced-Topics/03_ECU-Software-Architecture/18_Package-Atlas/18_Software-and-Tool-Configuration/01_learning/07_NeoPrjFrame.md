---
id: atlas-software-and-tool-configuration-n-07-neoprjframe
title: "NeoPrjFrame — the root of the component tree"
kind: package
packages: [NeoPrjFrame, NeoConf, NeoGConf, NeoTOOLCONF, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.3" }
  code:
    - { package: NeoPrjFrame, path: "NeoPrjFrame" }
    - { package: logs, path: "_neolog/neofw/debug" }
status: reviewed
---

# Cornell Notes

## Topic: NeoPrjFrame — the root of the component tree

### Cue Column
- What does the tree of components start with?
- I look for a build setting. Why is this the wrong package?
- What can I read in the architecture description, and what not?
- Is the frame a component with code?

### Notes Section

#### 1. Essence
Large software is a **tree**: the project consists of packages, a package of components, a component of modules. A tool needs one
root to walk through this tree. The root itself has no function. It says which parts belong to the project, and in which version. General
topic: [Git](../../../../../02_Software/07_Version-Control/01_Git/README.md), where submodules play a similar role.

#### 2. In the Reference Package

##### Purpose
`NeoPrjFrame` is this root. It describes the project as the top component and lists packages and components below it. It holds no code, no
configuration values and no build settings.

The tree is not complete. It shows the older components in detail. For packages in AUTOSAR style it often stops at the package or at a
group and does not name the single modules. The complete list is `ProjectComponents.json` in the root folder of the workspace.

##### Position
Cluster *Software and Tool Configuration*. In the list of components, it is the only entry of the kind *project frame*.

```mermaid
flowchart TB
  F["NeoPrjFrame<br/>root"] --> P1["Package"]
  F --> P2["Package"]
  P1 --> C1["Component"]
  P1 --> C2["Component"]
  P2 --> C3["Component"]
  F -.->|"read by"| D["Data stage and<br/>RTE configuration"]
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class F cfg
  class P1,P2,C1,C2,C3 app
  class D oth
```
*The frame knows its parts, but the parts do not know the frame. A component can move to another project without a change.*

##### Folder tree
There is one module folder, `__NeoPrjFrame`, with a source folder. Two description files are in it.

| File | Content |
|---|---|
| Architecture description | The tree of packages and older components |
| Description of the top component | A NeoParVar file with empty lists of imports and exports |

##### Files by role
**Architecture description.** A tool generates it. Per component it holds:

- the name,
- the kind, for example structure, function or base component,
- the references to its sub-components,
- the version and data of the configuration management.

**Description of the top component.** The tools expect such a file for each component, so the frame has one too. Its lists are empty,
because a root has no neighbour that it could exchange signals with.

> [!NOTE]
> The architecture description tells you *what belongs together*. It does not tell you which signals flow or in which order the
> processes run. For these questions, read the component descriptions and the schedule.

##### Configuration and generated output
There is nothing to set here. The name of the package can mislead. These are the right places for settings:

| You look for | Open |
|---|---|
| Settings of the build | `NeoTOOLCONF/NeoMake` |
| Build constants | `NeoGConf` |
| Configuration values, headers of the project | `NeoConf` |
| All parts with their versions | `ProjectComponents.json` in the root folder |
| Versions of the tools | Files in the root folder of the workspace |

The package produces no C file. The build log in `_neolog/neofw/debug` lists the architecture description among the inputs of the
data stage and of a step before the RTE is configured.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Configuration management | Components and their versions, when a tool writes the file |
| Out | Data stage, RTE configuration | The tree of components |
| Out | A reader | The file has the form of a document: one chapter with a table per component |

Do not edit the tree by hand. The next export from the configuration management replaces the file.

##### Scheduling
Does not apply. The package has no code.

##### AUTOSAR mapping
There is no direct counterpart. The nearest idea is the top-level composition of the ECU. The two differ:

| | Top-level composition | Project frame |
|---|---|---|
| Place | `NeoConf/__CONFIG` | `NeoPrjFrame` |
| Contains | Component instances and their connections | Packages and older components with versions, no connections |
| Used for | RTE generation | Structure, input of the data stage |

##### Related topics
- [Architecture Overview](../../../01_Architecture-Overview/README.md): packages, components and modules
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): the stages that read the file
- [Description Formats](../../../04_Description-Formats/README.md): the family of XML files

#### 4. Elsewhere
A manifest of a multi-repository tool, or a software bill of materials, answers the same question: which parts, in which version?

### Summary Section
<!-- Written by me, from memory, after practising. -->
