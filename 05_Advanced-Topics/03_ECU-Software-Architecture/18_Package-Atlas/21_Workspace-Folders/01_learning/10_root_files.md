---
id: atlas-workspace-folders-n-10-root-files
title: "Root files — what is delivered, which tools, what happened"
kind: package
packages: [root_files, NeoTOOLCONF, NeoPrjFrame, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2.3" }
  code:
    - { package: root_files, path: "ProjectComponents.json" }
    - { package: root_files, path: "proj_properties.txt" }
    - { package: root_files, path: "build.log" }
    - { package: root_files, path: "neoworkunit.db3" }
    - { package: root_files, path: ".neocm/neosnapshot.db3" }
    - { package: root_files, path: "NeoEcuResModel.xmi" }
status: reviewed
---

# Cornell Notes

## Topic: Root files — what is delivered, which tools, what happened

### Cue Column
- Which one of the root files may I edit?
- How do I find out if a file is delivered or generated?
- A build worked last week and fails today. Which two root files do I compare?
- Which root files must I never delete?

### Notes Section

#### 1. Essence
A delivery of software needs three lists beside the source: which parts are in it, which tools make the product, and what happened in the last build. General topic: [Build System](../../../../../02_Software/05_Build-System/README.md).

#### 2. In the Reference Package

##### Purpose
The files in the root folder describe the **workspace as a whole**.

| Question | Answer |
|---|---|
| Who writes it? | The configuration management (CM), the build server, the software build and the analysis after the build |
| In which stage? | Most lists before phase 1, `build.log` in phase 2, the resource model after the build |
| Who reads it? | The start of every build reads the pin file. The build tool uses the workspace database. People read the lists and logs. |
| May I edit it? | Only the pin file, as a planned change of a tool version. All others are exports, databases or logs. |
| May I delete it? | Logs and the resource model: yes. Pin file and the two databases: no. They come with the check-out, and no step of the build makes them again. |

##### Position
Cluster *Workspace Folders*. The files frame the build: some come before it, some after it.

```mermaid
flowchart LR
  C["Configuration<br/>management"] --> P["Pin file"]
  C --> D["Component list,<br/>databases"]
  P --> K["Start of<br/>the build"]
  K --> B["Phase 1 and<br/>phase 2"]
  B --> L["build.log"]
  B -.->|"entries"| D
  B --> A["Analysis"]
  A --> M["Resource<br/>model"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class P,D inp
  class L,M out
  class C,K,B,A oth
```
*Left: what comes with the delivery. Right: what the build leaves behind.*

##### Folder tree
One hidden folder, `.neocm`, belongs to the root files. It holds the database of the check-out.

##### Files by role
| File | Kind | What it tells |
|---|---|---|
| Pin file, a tools `.ini` file | Input | Versions of the workbench, the build tool, the compiler and others |
| `proj_properties.txt` | Generated | The same settings as a list for other tools |
| `ProjectComponents.json` | Export of the CM | Tree of all parts with their versions |
| `rev.txt` | Export of the CM | The version of the project |
| `log.txt` | Log of the check-out | List of the files that were fetched |
| `.neocm/neosnapshot.db3` | Database | The state at the check-out |
| `neoworkunit.db3` | Database | The state now: delivered and generated files |
| `tool_details.json` | Result of a check | Is each tool installed? |
| `build.log` | Log of phase 2 | Output of all actions and the summary |
| `workspace.log` | Log of the build tool | Errors of its plug-ins |
| `NeoEcuResModel.xmi` | Result after the build | Model of the memory use and the structure |

| Problem | Open first |
|---|---|
| Which version of a component do I have? | `ProjectComponents.json` |
| A tool is not found | The pin file, then `tool_details.json` |
| It worked last week | Compare the pin file and `ProjectComponents.json` of both workspaces |
| Is this file delivered or generated? | `neoworkunit.db3`: delivered files are read-only, generated ones read-write |

##### Configuration and generated output
The pin file is the only configuration in this group. One script changes it before the software build, and a second one restores it afterwards.
If a build stops between the two, check the file before you start the next one.

The last stage of phase 2 enters the results into the workspace database. The clean step of a rebuild removes the old results **and** these entries. If you delete
output folders by hand, the entries stay. So prefer the rebuild.

> [!WARNING]
> Logs and exports can contain names of people and computers. Read such a file before you send it to somebody outside the project.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Configuration management | Lists and databases |
| Out | Start of the build | Versions of the tools |
| In | Software build | `build.log`, entries for the generated files |

##### Scheduling
Does not apply. The folder holds files on the disk of the build computer. Nothing in it runs in the ECU.

##### AUTOSAR mapping
| AUTOSAR | Here |
|---|---|
| Environment of a build action (TPS_GenericStructureTemplate 10.2.3) | An action can name its environment. This package fixes the tool versions for all actions in one pin file. |

##### Related topics
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): component list, tool pinning and reading `build.log`
- [Tool Inventory](../../../16_Tool-Inventory/README.md): configuration management
- [Post-Build](../../../07_Post-Build/README.md): the resource model
- Structure without versions: `NeoPrjFrame` in [Software and Tool Configuration](../../18_Software-and-Tool-Configuration/README.md)

#### 4. Elsewhere
An open project needs the same lists. In the Rust world, the file `rust-toolchain.toml` in the project pins the compiler version, see the
[rustup book](https://rust-lang.github.io/rustup/overrides.html).

### Summary Section
<!-- Written by me, from memory, after practising. -->
