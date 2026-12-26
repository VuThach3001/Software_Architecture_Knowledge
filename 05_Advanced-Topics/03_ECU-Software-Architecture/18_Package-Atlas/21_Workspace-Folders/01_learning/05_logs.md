---
id: atlas-workspace-folders-n-05-logs
title: "_neolog — which log answers which question"
kind: package
packages: [logs, root_files, build_framework_state, ci_reports]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.7" }
  code:
    - { package: logs, path: "_neolog/neobuild" }
    - { package: logs, path: "_neolog/neofw" }
    - { package: logs, path: "_neolog/bsw" }
    - { package: logs, path: "_neolog/problems_bak.log" }
status: reviewed
---

# Cornell Notes

## Topic: _neolog — which log answers which question

### Cue Column
- The build failed. In which order do I open the logs?
- Which part of `_neolog` belongs to which phase?
- How do I repeat the compilation of one file?
- A list says ERROR, but the build passed. How do I read that?

### Notes Section

#### 1. Essence
A build with many tools writes many logs. You start with the short status, then read only the log of the first step that failed. General topic: [CI/CD pipelines](../../../../../02_Software/09_Testing/02_CI-CD-Pipelines/README.md).

#### 2. In the Reference Package

##### Purpose
`_neolog` collects the logs of all tools, sorted by the part of the build that called them.

| Question | Answer |
|---|---|
| Who writes it? | Every tool that runs: schedule converter, configuration process, software build, scripts and checks after the build |
| In which stage? | All: before phase 1, phase 1, phase 2 and after the build |
| Who reads it? | People, and a build server that reads the status files |
| May I edit it? | No. A changed log is no evidence any more. |
| May I delete it? | Yes, but the evidence of the last run is lost. Some logs are registered outputs of actions, so an incremental build may repeat these actions (to verify). |

##### Position
Cluster *Workspace Folders*. All stages write to it.

```mermaid
flowchart LR
  A["Phase 1"] --> L["_neolog"]
  B["Phase 2"] --> L
  C["Scripts and checks<br/>after the build"] --> L
  L --> S["1. Status"]
  S --> D["2. First failed<br/>action"]
  D --> F["3. Log of one<br/>tool or file"]
  F --> U["Repeat one<br/>command"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class A,B,C inp
  class S,L,D,F out
  class U oth
```
*On the left, who writes. On the right, the order of reading.*

##### Folder tree
| Folder | Belongs to | Content |
|---|---|---|
| `_neolog/bsw` | Phase 1 | Logs of the generators of the configuration process, reports of some modules |
| `_neolog/neofw` | Framework, both phases | Course of the last phase 1, list and graph of the actions of phase 2 |
| `_neolog/neofw/debug` | Phase 2 | One file per action and kind of data: which files did the action receive? |
| `_neolog/neobuild` | Phase 2 | Status, times, versions of the tools, all commands |
| `_neolog/neobuild/module/<stage>` | Phase 2 | Logs of the tools of one stage |
| `_neolog/neobuild/filegroup/compiler/src_files` | Phase 2 | One log per compiled file |
| `_neolog/neobatch` | Scripts of the project | Did the scripts before and after the software build end well? |
| `_neolog/mtp` | After the build | Reports of the access and allocation checks |

The large `build.log` is not here but in the [root folder](10_root_files.md).

##### Files by role
| Problem | Open first |
|---|---|
| Did the build pass? | `_neolog/neobuild/build_status.log` |
| Which action failed? | The summary at the end of `build.log` in the root folder |
| Phase 1 stopped or its result is strange | `_neolog/problems_bak.log`, then the log of the action in [.buildframework](07_build_framework_state.md) |
| A C file does not compile | The log with the name of the file in `filegroup/compiler/src_files` |
| How do I repeat one command by hand? | `_neolog/neobuild/All_Commands.log` |
| My file was not used by a stage | The list of the action in `_neolog/neofw/debug` |
| The same source gives another result | `_neolog/neobuild/tool_vers.log` of both builds |
| Which step takes long? | `_neolog/neobuild/performanceLog.txt` |

##### Configuration and generated output
A `.log` file is text for people. A `.ulf` file is XML with one entry per message and a category such as INFO, WARN or ERROR, so a script can filter it.
Many tools write both with the same name.

How to read them:

1. **Read the status first.** Each tool grades its messages by its own rule. The word ERROR alone does not mean that the build stopped.
2. **Compare with a good build.** A message that is in both logs is rarely the cause.
3. **Repeat one step.** Run only this command from the list.

> [!TIP]
> A new run replaces most logs. Copy `_neolog` before the next build when you want to compare two runs.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Out | Build server | Status files in the form `KEY=value`, results in JSON |
| Out | Stage `writeback` | A few logs that belong to the registered results |
| Out | People | Everything else |

##### Scheduling
Does not apply. The folder holds files on the disk of the build computer. Nothing in it runs in the ECU.

##### AUTOSAR mapping
AUTOSAR expects that a generator checks its part of the configuration (TR_Methodology 2.7.7). It does not define logs.

##### Related topics
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): reading the build log and finding the cause
- [Configuration Process](../../../03_Configuration-Process/README.md): the actions of phase 1
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): status files and gates

#### 4. Elsewhere
In a build with Ninja, `ninja -t commands` prints the commands that rebuild a target, in the right order. This is the counterpart of `All_Commands.log`. See the
[Ninja manual](https://ninja-build.org/manual.html).

### Summary Section
<!-- Written by me, from memory, after practising. -->
