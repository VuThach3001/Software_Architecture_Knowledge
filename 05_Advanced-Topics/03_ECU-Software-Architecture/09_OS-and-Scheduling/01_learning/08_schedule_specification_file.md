---
id: ecu-os-and-scheduling-n-08-schedule-specification-file
title: "The schedule specification file"
kind: concept
packages: [NeoConf, NeoOs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6, 8.5.1" }
    - { release: R19-11, document: SWS_OS, section: "7.1, 10.2.31" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
status: reviewed
---

# Cornell Notes

## Topic: The schedule specification file

### Cue Column
- Where is the call order of every task written down?
- What kinds of blocks does the file contain?
- What is the difference between a `Process` line and an `Event` line?
- What do groups, comments and the task end hook add?
- How big is the file, and what does that say about how it is maintained?
- What does the file *not* contain?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    F["schedule specification file"] --> T["Task blocks: 100"]
    F --> I["Isr blocks: 96"]
    F --> B["BswModuleInstance blocks: 8"]
    T --> TB["TaskBody: ordered calls"]
    T --> TE["TaskEndHook: calls after the body"]
    TB --> P["Process name: legacy function"]
    TB --> E["Event component :: event: AUTOSAR runnable trigger"]
    TB --> G["Group name: range kept together"]
    I --> IP["Process or IsrEntity"]
    classDef os fill:#e0e0e0,stroke:#333
    classDef app fill:#cfe8ff,stroke:#333
    classDef rte fill:#ffe4b3,stroke:#333
    class F,T,I,B,TB,TE os
    class P,G,IP app
    class E rte
```
*The file is a tree: tasks and ISRs at the top, ordered calls inside, and two kinds of call — a plain process or an RTE event.*

In a pure AUTOSAR flow the RTE configuration maps each runnable's event to a task and a
position (SWS_RTE 4.2.2.6, 8.5.1). The reference package keeps that order in a **text
file** instead, one per project: `NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched`.
It names every task and ISR and lists, in run order, what each one calls. Tools of the
scheduling extension turn it into AUTOSAR configuration (note 09). Only the timing
skeleton — which tasks exist, priorities, schedule tables — stays in the OS values
(note 02).

#### 2. In the Reference Package

##### File shape
The first line states the format version (3.0). After a generated header comes a flat
list of blocks with C-like braces:

| Block | Count | Holds |
|-------|-------|-------|
| `Task <name>` | 100 | `TaskBody { … }` and `TaskEndHook { … }` |
| `Isr <name>` | 96 | `Process` lines or one `IsrEntity component :: entity` |
| `BswModuleInstance <name>` | 8 | a reference to the module's BSW implementation (six FlexRay modules plus `Com` and `ComM`) |

The file has 7,212 lines (about 390 KB) with 5,529 `Process` lines, 556 `Event` lines and
33 `Group` blocks. The header says it was produced by a scheduling tool from a
spreadsheet-style specification; many comments in the body record manual take-overs
from basic-software updates, which shows that both routes are used in practice.

##### Calls in a task body
A task body is an ordered list of three kinds of entries:

- `Process <function>` names a legacy C function. The scheduling extension represents
  each process as a runnable in the generated component description (see
  [Processes wrapped as runnables](../../10_RTE-and-Legacy-Processes/01_learning/09_processes_wrapped_as_runnables.md)).
- `Event <component> :: <event>` names an event on a software component or BSW module
  instance. The generator follows the event to the function it triggers.
- `Group <name> { … }` — a named range. Names follow patterns such as
  `Codesharing<raster>Section` (calls that share code with another task) and
  `FixedEndSequence<raster>` (calls that must stay last, e.g. at the end of init).

The two call entries differ only in what they reference in the schedule. In
`NeoTask_C0_Q1_100ms.c`, compare the BSW event near line 750 with the process
`NeoEGRClgLP_Mon_Proc` near line 3005. Both sites make a direct C call between the
`Rte_Runnable_…_Start` and `Rte_Runnable_…_Return` hooks, followed by `Schedule()`.

Markers like `__Template_ASW_Start__` and `__Template_ASW_End__` frame the application
part of a task so tools can switch it off (see "ASW disabling" in note 15). Comments
carry design intent, for instance that a task chains to another one.

##### Hooks and ISRs
`TaskEndHook` lists calls that run after the body; 11 tasks use it. The calls are
measurement work that should see the finished results of the raster — calibration-tool
event channels and display-table sampling for 1 ms to 1 s — plus the three processes
that activate the core-5 slow tasks (note 07). The raster-counter processes of the
scheduling extension are *not* written here; the tools add them to the end hooks
themselves (note 15).
ISR blocks are short: a counter ISR lists one process, and the software-triggered
engine-synchronous pre-task ISR names an `IsrEntity` of the engine-synchronous task
link component.

##### Big and small tasks
| Task | Processes | Events |
|------|-----------|--------|
| `NeoTask_C1_Q1_2ms` | 29 | 3 |
| `NeoTask_C1_Q1_1ms` | 93 | 7 |
| `NeoTask_SyncS0` | 249 | 22 |
| `NeoTask_C0_Q1_100ms` | 713 | 6 |
| `NeoTask_C2_Q1_10ms` | 824 | 57 |

The file also contains task blocks that the OS does not configure (a calibration
wake-up background task and two CAN ISR blocks). They are carried into the reduced
schedule listing in `_neoout` and go no further: no OS or RTE export, no task body and no
line in the converter or generator log mentions them. Conversely, the file has no priorities, periods or cores — those
belong to the OS values.

> [!WARNING]
> The file is the single source of call order. After you add or move a process, look at
> the schedule report (note 15) or a timing measurement. They show in which task the
> process now runs.

#### 3. Worked Example
A self-written miniature in the same style (names invented, end hook folded onto one line):

```text
Task NeoTask_C1_Q1_5ms
{
    TaskBody
    {
        Process FuelPres_Sample_Proc
        Event CPT_FuelPresCtl :: TE_FuelPresCtl_5ms
        Group FixedEnd5ms
        {
            Process FuelPres_Publish_Proc
        }
    }
    TaskEndHook { Process Meas_Sample5ms_Proc }
}
```

Reading it: every 5 ms the sampling process runs, then the controller runnable through
the RTE, then the publish process that must stay last, and finally a measurement sample of
the finished values.

#### 4. Elsewhere
| Aspect | Schedule specification file | AUTOSAR RTE configuration |
|--------|------------------------------|---------------------------|
| Format | plain text, one file | ARXML `RteEventToTaskMapping` per event |
| Legacy functions | first-class (`Process`) | must be wrapped as runnables |
| Order | line order | `RtePositionInTask` numbers |
| Diff and review | easy, line based | hard, XML noise |

<details><summary>Why keep a text file when AUTOSAR has a mapping container?</summary>

Thousands of legacy processes have no runnable or event. A text list lets them sit next
to AUTOSAR events in one order, and lets engineers review the change set line by line.
The cost is a converter (note 09) and a second source of truth that must agree with the
OS values.

</details>

**Related**
- [07 Processes and rasters](07_processes_and_rasters.md) · [09 From schedule to configuration values](09_from_schedule_to_configuration_values.md) · [15 Reading the schedule report](15_reading_the_schedule_report.md)
- [Configuration process](../../03_Configuration-Process/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
