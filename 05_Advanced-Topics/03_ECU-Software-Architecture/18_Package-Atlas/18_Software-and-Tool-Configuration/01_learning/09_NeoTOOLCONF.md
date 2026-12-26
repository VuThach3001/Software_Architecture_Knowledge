---
id: atlas-software-and-tool-configuration-n-09-neotoolconf
title: "NeoTOOLCONF — settings and templates for the build tools"
kind: package
packages: [NeoTOOLCONF, NeoConf, NeoGConf, root_files, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.1.5" }
  code:
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoDatGen" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/AGI" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/A2LmergerTmplt" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig" }
status: reviewed
---

# Cornell Notes

## Topic: NeoTOOLCONF — settings and templates for the build tools

### Cue Column
- A tool does something strange. In which folder is its configuration?
- What is the difference between a value in `NeoConf` and a setting in `NeoTOOLCONF`?
- Where is the version of a tool fixed?
- Why can a template change here alter thousands of generated files?

### Notes Section

#### 1. Essence
A build uses many tools: generators, a compiler, a linker, tools that merge description files. Each tool needs settings that belong to the
**project** and not to the installation on a computer. If they are stored with the source code, everybody gets the same result.
General topic: [Make and CMake](../../../../../02_Software/05_Build-System/02_Make-CMake/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoTOOLCONF` collects the project settings and templates of the tools. Nothing in it configures a module of the ECU software.
But it influences how generated code looks and how files are built.

##### Position
Cluster *Software and Tool Configuration*. It is an input for all stages, from the generation to the A2L file.

```mermaid
flowchart LR
  M["NeoMake"] --> B["Build<br/>framework"]
  D["NeoDatGen"] --> G["Data<br/>generation"]
  R["MemMap<br/>templates"] --> T["RTE stage"]
  X["ToolConfig"] --> K["Generators, compiler<br/>options, checks"]
  A["AGI and<br/>A2LmergerTmplt"] --> L["A2L file"]
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef oth fill:#e0e0e0,color:#222222
  class M,D,R,X,A cfg
  class B,G,T,K,L oth
```
*Each folder belongs to one consumer. Find the stage that behaves strangely, then go back to its folder.*

##### Folder tree
| Folder | Belongs to | Content |
|---|---|---|
| `NeoMake` | Build framework | Project settings of the build, list of file types, exclude lists for simulation, calibration data files |
| `NeoDatGen` | Data generation | Templates for the syntax and the pragmas of generated data |
| A folder with MemMap templates | RTE stage | Pragmas per compiler for memory sections |
| `AGI` | A2L file | Interface descriptions, one folder per access path of a measurement tool |
| `A2LmergerTmplt` | A2L merge | Template for the head of the final A2L file |
| `ToolConfig` | Several tools | One subfolder per tool |

##### Files by role
Subfolders of `ToolConfig` that you may need:

| Subfolder | Question that it answers |
|---|---|
| `CompileGroups` | Which special compiler options may a component use? |
| `ConfProcess` | Which helper functions do the Perl generators share? |
| A folder with a severity list | Is a message of the A2L tools a warning or an error? |
| A folder for unit tests | With which settings does the unit test tool run? |
| `NeoSwVerTools` | How do I start single steps, for example documentation, outside the full build? |
| `NeoSimEnv` | How is the environment for the virtual ECU created? |

Three kinds of files exist: **settings** (XML, INI, lists), **templates** (`*.xpt` with `*.ext`) and **scripts**.

##### Configuration and generated output
Ask who reads the value:

| Reader | Place |
|---|---|
| A module of the ECU software | `NeoConf` |
| The preprocessor or a variation point | `NeoGConf` |
| A tool | `NeoTOOLCONF` |
| The installer of the tools (which version) | A file in the root folder of the workspace |

The templates have a wide effect. A change in `NeoDatGen` alters the form of generated data in many components. So compare the
generated files before and after such a change.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Out | All build stages | Settings and templates |
| Out | Simulation | Exclude lists and tool chain of the virtual ECU |
| In | `NeoConf/NeoOSPCust` | Further templates of the project, beside those in `NeoDatGen` |

##### Scheduling
Does not apply to the ECU. The package has no code for the target.

##### AUTOSAR mapping
AUTOSAR describes tools as part of the methodology (TR_Methodology 3.1.5), but it leaves their settings to the tool supplier. So the content of
this package has no standard form.

##### Related topics
- [Tool Inventory](../../../16_Tool-Inventory/README.md): each tool with its input and output
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): the order of the stages
- [Post-Build](../../../07_Post-Build/README.md): the A2L merge
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): the virtual ECU

#### 4. Elsewhere
In a CMake project, a [presets file](https://cmake.org/cmake/help/latest/manual/cmake-presets.7.html) in the repository has a part of this
role. It stores the settings of a build for everybody and can name the toolchain file.

### Summary Section
<!-- Written by me, from memory, after practising. -->
