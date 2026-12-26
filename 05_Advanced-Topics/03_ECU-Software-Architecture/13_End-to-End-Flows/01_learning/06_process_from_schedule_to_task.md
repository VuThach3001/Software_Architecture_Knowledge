---
id: ecu-end-to-end-flows-n-06-process-from-schedule-to-task
title: Process from schedule to task
kind: flow
packages: [NeoConf, NeoOs, Rte, forwarded_values, configuration_output, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6" }
    - { release: R19-11, document: SWS_OS, section: "7.3" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
    - { package: logs, path: "_neolog/NeoSchedToAutosar_Converter" }
    - { package: forwarded_values, path: "_neofwd" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Component_SWCD.arxml" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Process from schedule to task

### Cue Column
- In how many files does the name of one process appear before the compiler sees a call?
- Which of these files may you edit?
- What turns a plain C function into a runnable?
- A process does not run. How do you find the stage that lost it?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Schedule file<br/>one line"] --> B["ECUC values<br/>one list entry"]
  B --> C["Component description<br/>event and runnable"]
  C --> D["Task body<br/>one C call"]
  D --> E["Machine code<br/>on one core"]
  T["Schedule table"] -.-> E
  classDef app fill:#cfe8ff,color:#152f43
  classDef rte fill:#ffe4b3,color:#4a3510
  classDef oth fill:#e0e0e0,color:#222222
  class A app
  class B,C,D rte
  class E,T oth
```
*The process is only a name until the task body calls it. The schedule table decides when the task runs.*

This flow follows a **line of text**, not a measured value. An integrator writes one line into the schedule file. At the end a function
runs periodically on one core. In between, each tool reads the name and writes it in its own format.

The RTE specification calls the key step *mapping of runnable entities to tasks* (SWS RTE 4.2.2.6). The parts are
explained in [processes and rasters](../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md),
[the schedule file](../../09_OS-and-Scheduling/01_learning/08_schedule_specification_file.md) and
[generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md).

#### 2. In the Reference Package

The example is **invented**: the component `DemoTemp` checks a temperature, as step 5 of [note 01](01_sensor_to_actuator.md)
does it. Its function `DemoTemp_Proc_10ms` runs in a 10 ms task on core B. The task has a name of the usual form
`NeoTask_<Core>_<Partition>_<Period>`. The files and the hand-overs are those of the package.

```mermaid
sequenceDiagram
  participant I as Integrator
  participant C as Schedule converter
  participant X as neo_OsArSchedExtn
  participant R as RTE generator
  participant K as Compiler and linker
  participant O as OS at run time
  I->>C: line in the schedule file
  C->>X: ECUC values, entry with a position
  X->>R: component description and overall schedule
  X->>X: report for people
  R->>K: task body as C code
  K->>O: machine code
  O->>O: expiry point activates the task
```
*Five hand-overs at build time, one at run time. The name of the process is the only link through all of them.*

##### The step table

| # | File or stage | Written by | What the process looks like here | What starts the next step |
|---|---|---|---|---|
| 1 | Component `DemoTemp` | Developer | A C function without arguments, plus its name in the component description | Integration |
| 2 | `neo_osarschedextn_schedcfg.neosched` | Integrator | One line in the list of one task | Build |
| 3 | ECUC values in `_neofwd` | Schedule converter | Entry of the call list, with its position in the name | Extension reads it |
| 4 | `…_Component_SWCD.arxml` | `neo_OsArSchedExtn` | A runnable, and an event that starts it | RTE generator reads it |
| 5 | `…_OsOverallConf.xml` | `neo_OsArSchedExtn` | One entry of the complete schedule, in order | RTE configuration, data and A2L steps |
| 6 | `…_NeoSched_Reduced.txt` | `neo_OsArSchedExtn` | One line of a report | A person reads it |
| 7 | `<task name>.c` in the folder `rtegen` | RTE generator | One call between two trace hooks | Compiler |
| 8 | Image | Linker | A call instruction | OS activates the task |

##### Hand-over 1: the line gets a position

In the schedule file the order is simply the order of the lines. ECUC values are containers, and their order is not a safe carrier. So
the converter writes the position into the name of the entry. In our example we assume the number 40 (invented).

##### Hand-over 2: a function becomes a runnable

The RTE generator does not know the word *process*. It knows components, events and runnables. The extension therefore
writes a component description for the old code. One process gives:

| Element | Content for the example |
|---|---|
| Runnable | Its short name begins with `RE_` and holds the process name |
| Symbol | The name of the C function |
| Event | Names the runnable and the task |

After this step old processes and real AUTOSAR runnables look the same. One file describes all old components in this way.

##### Hand-over 3: the call

The generated body is easy to read. For each process there are three lines: a start hook, the call, a return hook.
The hooks belong to the tracing of the RTE ([trace instrumentation](../../05_Code-Generation/01_learning/05_trace_instrumentation.md)). A task body
can hold old processes and RTE events side by side. The example is one of the processes.

##### Hand-over 4: from code to time

Nothing in the task body says "10 ms". The time comes from the schedule table `NeoTable_Drv`. It repeats and has several expiry points
(SWS OS 7.3). One of them activates this task. The task then runs all processes in order, once.

So two questions stay separate: **is the process in the body?** and **is the task activated?**

##### Where would I look?

Search for the name of the process, stage by stage. The first file without it marks the lost step.

| Name is missing in | Likely reason |
|---|---|
| Schedule file | Nobody has scheduled it, or the line is under a condition of another variant |
| `_neofwd` | The converter has not run or has reported an error. See `_neolog` |
| Component description | The extension has dropped it, see its report |
| Task body | The RTE generation is older than the schedule |
| Image, but it is in the body | The build used old object files, or the search was in the wrong image |
| Nowhere, and it still does not run | The task is not activated, or it is a task for one operating phase only |

Two tips for the search. First, use the complete name with `(` when you search in C code. Many process names begin with the same text.
Second, edit only steps 1 and 2. The next build overwrites everything else.

#### 3. Worked Example

You want to move the example from the 10 ms task of core B to a 20 ms task of core A. This is a thought experiment. All
numbers are **invented**.

**What changes in each file**

| Stage | Before | After |
|---|---|---|
| Schedule file | Line in the list of the 10 ms task | Line in the list of the 20 ms task |
| ECUC values | Position 40 of the old list | A new position in the other list |
| Component description | Event names the 10 ms task | Event names the 20 ms task |
| Task bodies | Call in the 10 ms body | Call in the 20 ms body |
| C function | – | **Not changed**. Its name still ends with `10ms` |

The name now says something wrong. The scheduler does not care, but the next reader does.

**What changes in the run time.** The process needs 20 µs per run (invented).

$$\frac{20\ \text{µs}}{10{,}000\ \text{µs}} = 0.2\,\% \qquad \frac{20\ \text{µs}}{20{,}000\ \text{µs}} = 0.1\,\%$$

Core B wins 0.2 %, and core A pays 0.1 %.

**What else changes**

- The message copy: its suffix names the priority and the core of the task, so it changes. The generator does this alone.
- The order: other processes of the old task that ran after it and used its result now see an older value.
- The time step: a filter in the function that counts calls becomes slower by a factor of 2. A filter of 50 calls takes 50 × 10 = 500 ms before
  and 50 × 20 = 1,000 ms after. The schedule does not warn about this.

The third point is the usual trap. The build is without errors, and the function is still wrong.

#### 4. Elsewhere

In a pure AUTOSAR project there is no separate schedule file. The integrator maps events to tasks in the RTE configuration, with a
position in the task. Steps 1 to 5 become one step in one tool. In a small project without generators you write the task body by hand, and then the
C file itself is the schedule.

**Related**
- [08 · Power on to first task](08_power_on_to_first_task.md): when the schedule table starts
- [From schedule to configuration values](../../09_OS-and-Scheduling/01_learning/09_from_schedule_to_configuration_values.md)
- [Reading the schedule report](../../09_OS-and-Scheduling/01_learning/15_reading_the_schedule_report.md)
- [Processes wrapped as runnables](../../10_RTE-and-Legacy-Processes/01_learning/09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
