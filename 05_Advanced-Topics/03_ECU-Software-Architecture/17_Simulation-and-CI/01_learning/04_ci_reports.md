---
id: ecu-simulation-and-ci-n-04-ci-reports
title: CI reports
kind: concept
packages: [ci_reports, logs, NeoTOOLCONF]
sources:
  code:
    - { package: ci_reports, path: "_ci/NeoDiffStats/NeoDiffStats_Result.xlsm" }
    - { package: ci_reports, path: "_ci/neo_sc_analyzer" }
    - { package: ci_reports, path: "_ci/_neo_unused_sysconst" }
    - { package: logs, path: "_neolog/neobuild/build_status.log" }
    - { package: logs, path: "_neolog/neobatch/executeBatchStatus.log" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools" }
status: reviewed
---

# Cornell Notes

## Topic: CI reports

### Cue Column
- What does a build server look at before it says "good" or "bad"?
- What is the difference between a status, a log, a report and a metric?
- Which questions do the three reports in the `_ci` folder answer?
- How can a check accept known findings and still catch new ones?
- What can the server start after a build, and how does it know?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C["Change"] --> B["Build"]
    B --> K["Checks"]
    K --> R["Reports"]
    R --> G{"Gate"}
    G -->|"pass"| N["Next step:<br/>tests, release"]
    G -->|"fail"| P["Back to<br/>the person"]
    R --> T[("Trend<br/>over time")]
    classDef a fill:#cfe8ff,color:#17324d
    classDef g fill:#ffe4b3,color:#4d3310
    class B,K,R a
    class G g
```
*A gate needs a clear yes or no. Everything else in the reports is for people and for trends.*

**Continuous integration** (CI) means: every change is built and checked by a server, not
only on the PC of the person who made it. The server cannot read a long log like a
person. It needs small, fixed answers. Four kinds of output help:

| Kind | Answers | Reader |
|---|---|---|
| Status | Did it work? | Server |
| Log | What happened, in which order? | Person who searches an error |
| Report | What did a check find, and where? | Person responsible for the module |
| Metric | How large, how many, how full? | Trend chart, planning |

A gate is only as good as the rule behind it. Three rules are common: *no findings at all*,
*no new findings*, and *a number stays under a limit*. The second one is the usual choice for
large old software.

One more question is always useful: **what exactly sets the status?** "The script ran to
its end" and "the check found nothing" are two different statements.

#### 2. In the Reference Package

The results are in two folders: `_ci` holds reports about the *source*, and `_neolog` holds
everything about the *build*.

```mermaid
flowchart TB
    subgraph S["_ci: reports about the source"]
        D["Comparison with<br/>the platform"]
        V["Variant<br/>complexity"]
        U["Unused<br/>switches"]
    end
    subgraph L["_neolog: results of the build"]
        ST["Build status"]
        BA["Status of the pre<br/>and post scripts"]
        CH["Reports of<br/>extra checks"]
        ME["Resource<br/>metrics"]
    end
    S --> Q["People: review<br/>and clean-up"]
    ST --> G["Server: go on<br/>or stop"]
    BA --> G
    CH --> Q
    ME --> TR["Trend"]
    classDef a fill:#cfe8ff,color:#17324d
    classDef b fill:#e6d9ff,color:#302448
    class D,V,U a
    class ST,BA,CH,ME b
```
*Which output suits which reader. The files are in the package. The rules of a server are not.*

##### Three reports about the source
| Report | Question | How it works |
|---|---|---|
| `NeoDiffStats` | How far is this project from the platform version? | Compares both trees file by file, `.c` and `.h` only. Comments and empty lines do not count. |
| `neo_sc_analyzer` | How complex are the variants? | Counts compile-time switches per component, how deep conditions are nested, and the share of variant code |
| `_neo_unused_sysconst` | Which switches does nobody use? | Takes the list of all switches and searches each name in the files |

The first report has one row per file. It shows both versions, the number of lines, how much is
common and a similarity value. It can also find renamed files, by comparing the content.
Where the similarity is low, the next platform update needs more merging work.

The third report gives a list for clean-up. A text search is a first hint only. A name
that a tool puts together at build time looks unused, but it is not. So a person checks
before a switch is deleted.

##### Status files a server can read
| File | Content |
|---|---|
| `_neolog/neobuild/build_status.log` | Seven `KEY=value` lines; two of them are the status of the build and of the write-back step |
| `_neolog/neobatch/executeBatchStatus.log` | One line for each project script: the path and its result |
| `*.ulf` | XML with one entry per message and a category: INFO, WARN, ERROR, SYSTEM or DEBUG |
| Resource results (JSON) | Nine metrics. Each has a name, value, unit, severity, data source and tool. |

`KEY=value` lines are easy: one search and the answer is there. The JSON file is made for a
dashboard, because each metric explains itself. How to read these logs after a failed build is in
[Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md).

##### Project scripts around the build
The project adds its own steps with batch files. A pre script runs before the software build
and adapts the tool settings. A post script runs after it, restores the settings and starts
extra checks: it exports a model from the ELF file (note 05), runs access and allocation
checks on this model, and compares generated files with stored ones.

Another check shows how specific such tools can be. The RTE offers many functions as macros. If
a macro uses its argument without parentheses, a call with an expression such as `a + b` can
be calculated in the wrong order. A small tool scans the RTE headers and the application code
for this case. It writes a short summary beside the full log.

##### Known findings: compare with a reviewed reference
Some checks write a table with one row per finding, and a person reviews each row. The review
should be done once, not for every build. So the package keeps a reviewed *reference* report
beside the rules. For the access checks, a JSON file tells the compare tool what to do:

1. Which columns identify a finding: the caller, the called function and the call path.
2. Which columns to take over from the reference: reviewer, date, status and comment.
3. Which review status counts as accepted.

A finding with the same key takes over the old review. A finding without a match needs a new one.
The rule lives next to the code, so it has a version like the code.

##### After the build
A JSON file in the project lists actions for the server. An action has a type, a name and input
parameters, and it can contain further actions. So one finished build can start the next job.
The simulation has its own file of this kind, for example to start tests after a virtual ECU build.
The order of the jobs is data in the project, so it has a version like the code.

#### 3. Worked Example
**A gate with a reviewed reference.** All names are invented. The key is *caller, called
function, call path*.

| Row in the new report | In the reference? | Result |
|---|---|---|
| `LampTask → Log_Write`, path 1 | Yes, status OK | Review is taken over |
| `LampTask → Log_Write`, path 2 | No, other path | **New: needs a review** |
| `FanTask → Diag_Set`, path 1 | Yes, status open | Still open |
| `FanTask → Diag_Get`, path 1 | No | **New: needs a review** |

The reference also has the row `PumpTask → Log_Write`. It is missing in the new report: the
finding is gone, and the row can leave the reference.

- Rule "no findings": 4 findings, fail.
- Rule "nothing new and nothing open": 2 new and 1 open, fail.
- After both new rows are reviewed and the open one is solved: pass.

Line numbers would be a bad key. One new line at the top of a file would turn every old
finding into a new one.

#### 4. Elsewhere
| Need | Reference package | Open alternatives |
|---|---|---|
| Status | `KEY=value` file | Exit code of each step |
| Test results | Not studied here | JUnit XML, read by Jenkins and GitLab |
| Findings | Excel and ULF | SARIF, an OASIS standard; GitHub can show it in a pull request |
| Known findings | Reviewed reference file | Baseline file of detekt; exclusion file of the Maven PMD plugin |
| Next job | JSON hook file | `needs:` in GitHub Actions, stages in GitLab |
| Metrics | JSON per build | Prometheus and Grafana, artifact history |

Excel is good for a review by people. For a server a text format is better, because it can be
compared line by line.

**Related**
- [SIL build scripts](03_sil_build_scripts.md) · [Timing model export](05_timing_model_export.md)
- [Resource model](../../07_Post-Build/01_learning/10_resource_model.md) · [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md)
- General: [CI/CD pipelines](../../../../02_Software/09_Testing/02_CI-CD-Pipelines/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
