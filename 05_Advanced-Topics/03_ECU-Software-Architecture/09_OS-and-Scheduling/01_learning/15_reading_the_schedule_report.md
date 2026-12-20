---
id: ecu-os-and-scheduling-n-15-reading-the-schedule-report
title: "Reading the schedule report"
kind: recipe
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "10.2.31" }
    - { release: R19-11, document: SWS_RTE, section: "4.5.1, 8.5.1" }
  code:
    - { package: NeoOs, path: "_neoout/neo_OsArSchedExtn_Report.html" }
    - { package: NeoOs, path: "_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt" }
    - { package: NeoOs, path: "_neoout/neo_OsMeasmt_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Reading the schedule report

### Cue Column
- Which three reports does a build write about scheduling?
- What are the four parts of the scheduling extension's HTML report?
- Which columns of the task list answer "when, where, at what priority"?
- How do I find in which tasks a process runs, and how often?
- Which tables point at mistakes in the schedule file?
- What does the reduced schedule file leave out?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    G["Generate action of the scheduling extension"] --> H["Report.html: 4 parts, 17 tables"]
    G --> R["NeoSched_Reduced.txt: schedule as built"]
    M["measurement module post-processing"] --> MR["neo_OsMeasmt_report.txt: monitored tasks and ISRs"]
    H --> Q1["Where and at what priority does a task run?"]
    H --> Q2["Where does a process run?"]
    H --> Q3["What is wrong in the schedule file?"]
    R --> Q4["Exact order after filtering"]
    classDef svc fill:#e6d9ff,stroke:#333
    classDef q fill:#cfe8ff,stroke:#333
    class G,H,R,M,MR svc
    class Q1,Q2,Q3,Q4 q
```
*Each build explains its own scheduling: the HTML report answers "where", "when" and "what is wrong", the reduced file shows the order that was actually built.*

Generated configuration is hard to read, so good tool chains write a human-readable
summary next to it. For the OS and RTE, the questions are always the same: which tasks
exist with which priority, period and owner; which runnables run in which task and in
what order (SWS_RTE 8.5.1); which events are triggered from outside (SWS_RTE 4.5.1);
and what the generator had to ignore. In the reference package these answers live in
three files in `_neoout`.

#### 2. In the Reference Package

##### The HTML report at a glance
`_neoout/neo_OsArSchedExtn_Report.html` (about 730 KB, with a style sheet next to it) has
17 tables in four parts:

| Part | Tables | Answers |
|------|--------|---------|
| Extension general | parameters, extra required processes, components without memory-mapping generation | how the extension was configured |
| OS with extended configuration | AUTOSAR version, software tasks (97), ISRs (80) | the task and ISR model |
| AUTOSAR support | ASW trigger sources, BSW release triggers, start-hook and end-hook scheduling | how events and hooks were wired |
| Scheduling report | processes used, processes not required, AUTOSAR events scheduled, undefined events, ISR entities, bypassed processes, processes in both worlds | where calls run and what is wrong |

##### The task list
Each row of the software-task table combines OS values and the extension's virtual
task settings:

| Column | Meaning | Example for `NeoTask_C1_Q1_1ms` |
|--------|---------|-------------------------------|
| priority, owning application | from OS values | 13, `NeoApp_1_Q_1` |
| task type | software task (ISRs have their own table) | `SOFTWARE` |
| event type | `I` init, `T` timed, `BG` background, `ETO` external trigger | `T` |
| schedule | preemptive, or the internal resource that groups it | `Preemptive` |
| activation | activation limit | 1 |
| task cycle | period in ms, or `ONCE`, `NONE`, `SYNC` | `1` |
| measurement raster | raster under which measurement tools show the task | `1ms` |
| response-time monitor | whether note 14's monitor runs | `true` |
| chain task | `ChainTask` target, if any | — |

With one sorted view you can check that every raster has the intended priority on
every core, which tasks are cooperative through an internal resource (the slow core-0
and core-5 groups), and which ones chain.

##### The ISR list and the trigger tables
The ISR table has 80 rows with priority, owning application, interrupt source and
category; it is the quickest way to see the priority bands of note 06 and which core
serves which peripheral. The two trigger tables (31 rows each) map every externally
triggered task to its trigger source — for example each engine-synchronous task to its
task-link trigger — so a task with event type `ETO` but no trigger row would never run.

##### Where a process runs
"MSR processes used in one or more tasks or ISRs" lists 4,312 legacy processes with
`n times` (how often the process is scheduled) and the tasks or ISRs that call it.
4,070 are scheduled once; 98 twice, 32 three times, 110 four times and 2 six times. A
repeat can be in the same task: counted by distinct tasks and ISRs, 4,112 processes run
in one, 196 in two, one each in three and four, and two in six (the cross-core ISR
process on all six cores and a memory-protection self-test process in six tasks). A process in several tasks is either code shared
between operating modes (normal and calibration wake-up, drive and init) or a candidate
for a mistake — compare its rasters.

##### Tables that point at problems
| Table | Count | What to do |
|-------|-------|------------|
| processes configured but not required | 897 | names in the schedule file with no software description requiring them: dead lines or missing components |
| undefined AUTOSAR events | 27 | events named in the schedule file that no component defines: renamed or removed runnables |
| processes in both AUTOSAR and legacy form | 5 | possible double call |
| bypassed processes | 0 (empty in this build) | processes replaced by a bypass for rapid prototyping |

> [!TIP]
> After a merge of the schedule file, diff these four tables against the previous
> build. A new "undefined event" usually means a runnable was renamed and silently
> stopped running.

##### The reduced schedule
`_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt` repeats the schedule file in its own
format, after filtering: 100 tasks, 96 ISRs, 11 end hooks, but 4,320 processes and 526
events instead of 5,529 and 556. It is the best answer to "in what order does task X
really call things in this build", without reading generated C.

##### The measurement report
`_neoout/neo_OsMeasmt_report.txt` lists the 96 tasks (priority, activation limit, core)
and 55 ISRs (priority, category, core) that the measurement module monitors — a quick
cross-check that a new task is covered by response-time monitoring. The only task
missing is a dummy sync-init task of `NeoApp_2_Q_1`, the one row of the task list with
response-time monitoring `false`.

#### 3. Worked Example
Read two real rows side by side. `NeoTask_C0_Q1_100ms`: priority 3, `NeoApp_0_Q_1`, event
type `T`, schedule `NeoRes_COOP_ASW0`, cycle `100`, measurement raster `100ms` — a timed
task that runs cooperatively with the other slow core-0 tasks. `NeoTask_SyncS0`:
priority 11, event type `ETO`, cycle `SYNC`, measurement raster `SYNC_0`, chain task
`NeoTask_C0_Q1_NeoMo_SyncS0` — an externally triggered, angle-synchronous task (note 12).

Now a hypothetical question: "Why does my 100 ms function run every 10 ms?" Look up
its process in "MSR processes used". If it lists two tasks, the 100 ms task and a
10 ms task, open the reduced schedule to see in which group of the 10 ms task it sits.
Either the line was copied by mistake, or the function has its own divider — check its
source before removing the line.

#### 4. Elsewhere
| Tool chain | Human-readable output |
|------------|-----------------------|
| Reference package | HTML report, reduced schedule, measurement list |
| RTA-OS alone | configuration summary HTML in `_neolog` (note 03) |
| AUTOSAR RTE generators | contract and mapping reports, timing exports |

**Related**
- [08 Schedule specification file](08_schedule_specification_file.md) · [09 From schedule to configuration values](09_from_schedule_to_configuration_values.md) · [14 Runtime and stack measurement](14_runtime_and_stack_measurement.md)
- [Configuration process](../../03_Configuration-Process/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
