---
id: atlas-workspace-folders-n-07-build-framework-state
title: ".buildframework — the memory of the build framework"
kind: package
packages: [build_framework_state, logs, NeoTOOLCONF]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.5.2.19" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2.1" }
  code:
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
    - { package: build_framework_state, path: ".buildframework/default/persistence" }
status: reviewed
---

# Cornell Notes

## Topic: .buildframework — the memory of the build framework

### Cue Column
- Two folders `actionLogging` exist. Which phase does each one belong to?
- An action of phase 1 failed. Where is its own log?
- How do I find out why action A runs before action B?
- What do I do after I delete this folder?

### Notes Section

#### 1. Essence
A build framework runs actions in the right order. For this it needs a plan: which action reads and writes what? It also needs a memory: what
happened in the last run? AUTOSAR has a format for the plan, the build action manifest (TPS_GenericStructureTemplate 10.2.1). The memory is a matter of the tool.
General topic: [Make and CMake](../../../../../02_Software/05_Build-System/02_Make-CMake/README.md).

#### 2. In the Reference Package

##### Purpose
`.buildframework` holds the plan and the memory of the framework that runs **both** phases. It also has the most exact log of each configuration action.

| Question | Answer |
|---|---|
| Who writes it? | The build framework |
| In which stage? | Phase 1 and phase 2, each in its own folder |
| Who reads it? | The framework at the next start. People read the logs of the actions. |
| May I edit it? | No. The plan is calculated from the manifests. Change the manifest. |
| May I delete it? | Possible, but not needed. Then run both phases as a full rebuild, because the memory of the last run is gone (to verify for a single phase). |

##### Position
Cluster *Workspace Folders*. It belongs to the framework, not to a module.

```mermaid
flowchart LR
  M["Build action<br/>manifests"] --> F["Build<br/>framework"]
  F --> C["Plan<br/>buildframework.cfg"]
  F --> L["actionLogging<br/>one log per action"]
  F --> S["Saved state"]
  S -.->|"next run"| N["Build<br/>framework"]
  L --> H["People"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class M inp
  class C,L,S out
  class F,H,N oth
```
*The plan comes from the manifests. The logs are for people, and the state is only for the framework itself.*

##### Folder tree
| Folder | Phase | Content |
|---|---|---|
| `.buildframework/default/actionLogging` | 1 | One log per action of the configuration process |
| `.buildframework/default/persistence` | 1 | Plan and saved state |
| `.buildframework/NeoBuildTool/actionLogging` | 2 | One log per action of the software build |
| `.buildframework/NeoBuildTool/persistence` | 2 | Plan and saved state |
| `.buildframework/NeoBuildTool/module/catalog` | 2 | Inventory: which files exist, and to which class does each one belong? |

The name `default` is easy to misread. It stands for the configuration process.

##### Files by role
| File | Kind | For you? |
|---|---|---|
| `<Module>_<Phase name>.txt` | Log of one action | Yes |
| `buildframework.cfg` | Plan as XML: each action with inputs, outputs, predecessors and successors | Yes, for difficult questions |
| `buildframework-roles.cfg` | The kinds of data that connect the actions | Rarely |
| `*.ser` | State of the last run in a binary format | No |

| Problem | Open first |
|---|---|
| The generator of module X fails | `default/actionLogging/X_Generate.txt` or a similar name |
| Did the action run at all? | The log in the same folder: it ends with the line that the execution finished |
| Why does A run before B? | The plan `buildframework.cfg`: look for the output of A among the inputs of B |
| Which manifest defines this action? | The plan. It names the path of the manifest. |
| An action of phase 2 fails | `build.log` or `NeoBuildTool/actionLogging`: both show the output of the action |

##### Configuration and generated output
The framework calculates the plan at the start of a run:

1. It reads the manifests: in phase 1 those of the modules, in phase 2 those of the build tool.
2. It connects the actions: what one action writes, another one reads.
3. It saves the result as `buildframework.cfg`.
4. It runs the actions and writes one log for each.

So a wrong order is never repaired in this folder. The reason is a missing input or output in a manifest.

> [!NOTE]
> Do not delete single files to "force" one action. Use a rebuild of the phase. It starts with a clean step for each action, so that files and state
> fit together.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Package folders | Build action manifests of phase 1 |
| In | Build tool | Build action manifests of phase 2 |
| In | `NeoTOOLCONF/NeoMake` | Settings of the software build |
| Out | `_neolog/neofw` | Course of the run, and for phase 2 the list and the graph of the actions |
| Out | Next run | The saved state |

##### Scheduling
Does not apply to the ECU. The folder describes the order of the *build actions*. The order of the tasks in the ECU is a different subject.

##### AUTOSAR mapping
| AUTOSAR | Here |
|---|---|
| Build action manifest (TR_Methodology 3.5.2.19) | The manifests lie in the package folders (phase 1) or in the build tool (phase 2). This folder holds the plan that the framework made from them. |
| Order of the actions (TPS_GenericStructureTemplate 10.2.1) | Calculated from the data and from explicit predecessors |

##### Related topics
- [Configuration Process](../../../03_Configuration-Process/README.md): manifests and the names of the action phases
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): the stages of phase 2 and the build graph
- [Tool Inventory](../../../16_Tool-Inventory/README.md): the framework as a tool
- Other logs: [_neolog](05_logs.md)

#### 4. Elsewhere
Ninja has the same two parts. The plan is the file `build.ninja`, and the memory is the file `.ninja_log` in the build folder. With it Ninja sees
that the command for an output has changed. See the [Ninja manual](https://ninja-build.org/manual.html).

### Summary Section
<!-- Written by me, from memory, after practising. -->
