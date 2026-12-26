---
id: atlas-workspace-folders-n-09-ide-settings
title: "Project files of the workbench and the build tool"
kind: package
packages: [ide_settings, root_files, generator_classes_and_accessors]
sources:
  code:
    - { package: ide_settings, path: ".project" }
    - { package: ide_settings, path: ".classpath" }
status: reviewed
---

# Cornell Notes

## Topic: Project files of the workbench and the build tool

### Cue Column
- Why are there three project files for one workspace?
- I add a Java generator to a module. Which file must know its folder?
- The workbench does not open the folder as a project. What do I check?
- Which of these files may I delete?

### Notes Section

#### 1. Essence
The workbench is built on Eclipse. Eclipse needs a small file for each project: its name, its **natures** (which kind of project is it?) and its
**builders** (which programs run when a file changes?). Without this file, the folder is only a folder. General topic: [Make and CMake](../../../../../02_Software/05_Build-System/02_Make-CMake/README.md)
for the build behind the user interface.

#### 2. In the Reference Package

##### Purpose
These files tell the Eclipse-based tools how to treat the workspace. They say nothing about the software of the ECU.

| Question | Answer |
|---|---|
| Who writes it? | The tools that open the workspace. A script can set the name of the project in `.project` before phase 1. |
| In which stage? | When a tool opens the workspace: the workbench for phase 1, the build tool at the start of phase 2 |
| Who reads it? | The workbench, the build tool and the generator of the RTE configuration |
| May I edit it? | Better not by hand. Use the dialogs of the workbench. A personal setting does not belong here. |
| May I delete it? | The metadata folder: yes. The project files: better not. They are not in the list of the checked-out files, so tools write them, but no log proves that every tool writes its file again. No build result depends on the metadata. |

##### Position
Cluster *Workspace Folders*. The files lie in the root folder. Their names start with a dot, so many file lists hide them.

```mermaid
flowchart LR
  P[".project"] --> W["Workbench"]
  C[".classpath"] --> W
  T[".projectNeoBuildTool"] --> B["Build tool<br/>of phase 2"]
  K[".projectneortecfggen"] --> R["RTE configuration<br/>generator"]
  W --> M[".bin"]
  B -.-> X["Same workspace,<br/>three views"]
  R -.-> X
  W -.-> X
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class P,C,T,K inp
  class M out
  class W,B,R,X oth
```
*Each Eclipse-based tool has its own project file. All three describe the same folder.*

##### Folder tree
| File or folder | Belongs to | Content |
|---|---|---|
| `.project` | Workbench | Name, natures and builders. One nature marks the folder as an AUTOSAR project. |
| `.classpath` | Workbench | Folders with Java sources, libraries, and `.bin` as output folder |
| `.projectNeoBuildTool` | Build tool of phase 2 | The same workspace with fewer natures and builders |
| `.projectneortecfggen` | Generator of the RTE configuration | Only the AUTOSAR nature |
| `.settingsNeoBuildTool` | Build tool of phase 2 | Small text files with settings: modes, import, log, checks |
| `workspace` | An Eclipse-based tool that runs without a window | Metadata of this tool with its own log |

One more hidden file in the root keeps the model that the tools loaded, in a compressed form. It is large and only for tools.

##### Files by role
| Problem | Open first |
|---|---|
| The workbench shows a folder instead of a project | `.project`: does it exist, and is the name right? |
| A Java generator is not compiled | `.classpath`: is its folder in the list? If not, compare with a module that works: its Java folder holds an empty marker file. |
| The build tool runs in an unexpected mode | The settings for the command line in `.settingsNeoBuildTool` |
| An Eclipse-based tool ends without a clear message | `workspace.log` in the root folder, then the log in `workspace/.metadata` |

##### Configuration and generated output
Three project files are needed because three tools look at the same folder. Each tool wants its own natures and builders. The workbench needs the
Java builder, the other two do not.

Do not search here for settings of the product or of the build:

| You look for | Open |
|---|---|
| Settings of a build stage | `NeoTOOLCONF/NeoMake` |
| Versions of the workbench and of the build tool | The pin file, see [Root files](10_root_files.md) |
| Configuration values of a module | `NeoConf` |

> [!TIP]
> Give the project the same name as its folder. Tools store paths that start with the project name. If you copy a workspace, check this first.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Workbench, build tool | They write and update the files |
| In | Package folders | Marker files. The list in `.classpath` names the same folders, except those of the virtual ECU. |
| Out | Java builder | List of source folders, output folder [.bin](08_generator_classes_and_accessors.md) |
| Out | AUTOSAR editors | The nature that switches them on |

##### Scheduling
Does not apply. The folder holds files on the disk of the build computer. Nothing in it runs in the ECU.

##### AUTOSAR mapping
AUTOSAR does not define project files of an editor. The only link is the AUTOSAR nature. It belongs to Artop, the tool platform of the AUTOSAR partners.

##### Related topics
- [Tool Inventory](../../../16_Tool-Inventory/README.md): the workbench and its two doors, window and command line
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): which tool runs in which phase
- [Configuration Process](../../../03_Configuration-Process/README.md): the generators that the Java builder compiles

#### 4. Elsewhere
Most editors keep such settings in a hidden folder or file of the project. The rule is the same everywhere: a setting that the whole team needs is shared, a personal one is not.

### Summary Section
<!-- Written by me, from memory, after practising. -->
