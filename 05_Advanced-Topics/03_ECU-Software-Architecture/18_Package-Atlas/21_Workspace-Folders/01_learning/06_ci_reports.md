---
id: atlas-workspace-folders-n-06-ci-reports
title: "_ci — reports about the source, made by the build server"
kind: package
packages: [ci_reports, logs, NeoGConf]
sources:
  code:
    - { package: ci_reports, path: "_ci" }
    - { package: ci_reports, path: "_ci/NeoDiffStats" }
    - { package: ci_reports, path: "_ci/neo_sc_analyzer" }
    - { package: ci_reports, path: "_ci/_neo_unused_sysconst" }
    - { package: logs, path: "_neolog/neobatch/executeBatchStatus.log" }
status: reviewed
---

# Cornell Notes

## Topic: _ci — reports about the source, made by the build server

### Cue Column
- Which report helps me before an update of the platform?
- A switch is in the list of unused switches. May I delete it at once?
- Where are the results of the build itself, if not in `_ci`?
- Does the build need the folder `_ci`?

### Notes Section

#### 1. Essence
A build server can do more than build. It can also measure the source: how far is it from the common platform, how complex are its variants, what is
left over? Such reports are for people and for trends. They do not decide if the program is correct. General topic:
[CI/CD pipelines](../../../../../02_Software/09_Testing/02_CI-CD-Pipelines/README.md).

#### 2. In the Reference Package

##### Purpose
`_ci` holds reports about the **source** of the project. The results of the **build** are in [_neolog](05_logs.md).

| Question | Answer |
|---|---|
| Who writes it? | Jobs of the build server |
| In which stage? | None of the two phases. The jobs run beside the build. |
| Who reads it? | People: the architect, the integrator, the owner of a component |
| May I edit it? | No. Write your review into your own document, because the next run replaces the report. |
| May I delete it? | Yes. Nothing must be built again. Only the check must run again when somebody needs the report. |

##### Position
Cluster *Workspace Folders*. It lies beside the build and not in its chain.

```mermaid
flowchart LR
  S["Source of<br/>the project"] --> J["Jobs of the<br/>build server"]
  P["Platform<br/>version"] --> J
  J --> R["_ci<br/>reports"]
  R --> H["People"]
  S --> B["Build"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class S,P inp
  class R out
  class J,H,B oth
```
*The jobs read the same source as the build. No arrow goes from the reports back to the build.*

##### Folder tree
| Folder | Question of the report |
|---|---|
| `_ci/NeoDiffStats` | How different is this project from the platform version? |
| `_ci/neo_sc_analyzer` | How complex are the variants of the software? |
| `_ci/_neo_unused_sysconst` | Which build switches does nobody use? |

The third folder separates the report from the working files of the tool: one subfolder has the result, the other one the steps on the way.

##### Files by role
The first two reports are spreadsheets, the third one is a list as CSV and text.

| Report | How to read it |
|---|---|
| Comparison | One row per file. A low similarity means: this file needs work at the next platform update. Look at large files with a low value first. |
| Complexity | One row per component, with its switches and the depth of its conditions. High values mean: more variants to test. |
| Unused switches | A list of candidates. The tool searches the name as text. A name that a tool puts together from parts looks unused, but it is not. |

| Problem | Open first |
|---|---|
| How much work is the next platform update? | The comparison report |
| Which component has too many variants? | The complexity report |
| May I remove a switch? | The list of unused switches, then search the generators for a part of the name |
| Did the build or a script fail? | Not here: `_neolog/neobuild/build_status.log` and `_neolog/neobatch/executeBatchStatus.log` |
| How full is the memory? | Not here: the results of the resource analysis in `_neolog` |

##### Configuration and generated output
The switches that the third report checks are defined in `NeoGConf`. The folder holds only results. It does not say which value is still accepted.

A further folder of this kind lies directly in the root. It holds the report of a check that collects and sorts messages of the
configuration process, so that a person can review them.

> [!TIP]
> Do not compare one number with a fixed idea of "good". Compare it with the last delivery of the same project. The direction says more than the value.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Package folders, `NeoConf`, `NeoGConf` | Source files and the list of switches |
| In | Platform version | The other side of the comparison |
| Out | People | Spreadsheets and lists |

No stage of the build reads `_ci`.

##### Scheduling
Does not apply. The folder holds files on the disk of the build computer. Nothing in it runs in the ECU.

##### AUTOSAR mapping
There is no counterpart. AUTOSAR describes how software is made and exchanged, not how a project measures its source.

##### Related topics
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): status, reports, gates and reviewed findings
- [Multicore and Variants](../../../14_Multicore-and-Variants/README.md): build switches and how they are used
- Package with the switches: [Software and Tool Configuration](../../18_Software-and-Tool-Configuration/README.md)
- [Post-Build](../../../07_Post-Build/README.md): the resource model

#### 4. Elsewhere
Open build servers keep such reports outside the workspace, as files of the job. GitHub calls them
[workflow artifacts](https://docs.github.com/en/actions/concepts/workflows-and-actions/workflow-artifacts). The advantage: the report stays when somebody
cleans the workspace.

### Summary Section
<!-- Written by me, from memory, after practising. -->
