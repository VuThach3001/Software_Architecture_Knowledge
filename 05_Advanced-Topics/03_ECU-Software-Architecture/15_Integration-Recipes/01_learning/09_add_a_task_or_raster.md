---
id: ecu-integration-recipes-n-09-add-a-task-or-raster
title: Add a task or raster
kind: recipe
packages: [NeoConf, NeoOs, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.3, 10.2.9, 10.2.31" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTask, OsApplication] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_EcucValues.arxml", symbols: [OsTaskMapping] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsMeasmt/neo_OsMeasmt_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_RasterCnt_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Add a task or raster

### Cue Column
- Do I need a new task, or only a new line in an existing one?
- Which five places must know the new task?
- Who activates a slow task, and who activates a fast one?
- Which four questions must a new task answer with "yes"?
- How do I measure that the raster is right?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Exists<br/>OS task, owner, core"] --> B["Has content<br/>schedule block"]
  B --> C["Gets activated<br/>table or counter"]
  C --> D["Is measured<br/>counter, response time"]
  classDef os fill:#e0e0e0,color:#222222
  class A,B,C,D os
```
*Four questions about a new task. Each one has its own file and its own check.*

A **task** is a unit that the OS can start and interrupt. It has a priority, and it belongs to one OS application and
therefore to one core (SWS_OS 10.2.9 and 10.2.31). A **raster** is the period in which a task runs. Nothing in the task
object itself makes it periodic. Something else must activate it, for example a schedule table
(SWS_OS 7.3).

General topic: [Timing and Multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md).

#### 2. In the Reference Package

The recipe follows an invented task through all configuration files of the package.

##### Do you need a new task?

Check the cheaper answers first:

| Wish | Better answer |
|---|---|
| "My function needs 100 ms", and a 100 ms task exists | Add a line to this task ([note 01](01_add_an_application_component.md)) |
| "My function needs 200 ms" | Run it in the 100 ms task and skip every second call |
| "My function is needed on another core" | Look for the same raster on this core |
| A raster that no divider reaches, or another priority | A new task |

Each task costs a place in the priority order and measurement data. It also makes the timing
harder to understand.

##### What you need first

- The period, the longest accepted delay and the expected run time.
- The core, the OS application and the place in the priority order. The system architect decides this,
  because it affects every other task on the core.

##### The steps

The task is invented. It has a period of 40 ms and runs on core A. Its name follows the rule
`NeoTask_<Core>_<Partition>_<Period>`.

| # | File | Change | Check |
|---|---|---|---|
| 1 | `Os_EcucValues.arxml` | Add the `OsTask`: priority, activation limit, schedule type, resources. Copy a neighbour with the same role | The task is in the OS export |
| 2 | Same file | Add the task to its `OsApplication`. Give access to the application that activates it, also if it is on another core | Owner in the task list of the report |
| 3 | `neo_OsArSchedExtn_EcucValues.arxml` | Map the real task to a *virtual task*. A new period also needs settings: cycle and measurement raster | Cycle in the task list of the report |
| 4 | `neo_osarschedextn_schedcfg.neosched` | Add a task block with the processes and events in the right order | The block is in the reduced schedule |
| 5 | `neo_OsShell_ModeM_Cfg.c` | For a slow raster: add the start value and the reload value, count down, and activate the task | The raster counter grows |
| 6 | `neo_OsMeasmt_EcucValues.arxml` | Add the task to the list of measured tasks | The task is in the measurement report |
| 7 | – | Build | A file with the name of the task in the RTE output |

**Step 5 depends on the period.** Fast rasters are points in a schedule table of the OS. Slower
rasters do not have their own point. An event near the end of a fast task, the *base task*, counts down and activates them. See
[Processes and rasters](../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md).

So a slow raster must be a multiple of the base period. The examples in this note use an invented base of 5 ms. A raster of
12 ms does not fit into this counter. The schedule report and the counter code show the base of a project.

**The start value matters too.** If all slow tasks started in the same step, they would all want the CPU at once.
Different start values spread them.

##### What is generated

| Output | Content |
|---|---|
| `neo_OsArSchedExtn_OsConfigExport_EcucValues.arxml` | The OS configuration that the kernel generator really reads |
| `<task>.c` in the RTE output | The task body with all calls |
| `neo_OsArSchedExtn_Cfg.c` | Start and end hook of the task |
| `neo_OsArSchedExtn_RasterCnt_Cfg.c` | A counter that grows by one with each run |
| `neo_OsArSchedExtn_Report.html` | The task with priority, owner, cycle and content |

##### Verify from the end

1. **Report.** Find the task in the list. Check cycle and owner.
2. **Task body.** Open the generated file. Are all calls there, in the right order?
3. **On the target.** Measure the raster counter over one second. A 50 ms task must add 1,000 / 50 = 20.
4. **Neighbours.** Compare the response times of the other tasks on this core before and after the change.

Steps 1 and 2 prove that the task exists and has content. Step 3 proves the activation.

##### What to check

| Check | Why | Where |
|---|---|---|
| Something activates the task | The task object has no period | Raster counter on the target |
| The name is the same in the OS configuration, the mapping and the schedule | Each file describes one part of the same task | Task body and task list of the report |
| Reload value × base period = period of the task | Filters and timers calculate with the period | Growth of the raster counter per second |

#### 3. Worked Example

`FanDemo` gets a speed controller that must run every 40 ms. All numbers are invented.

**Is a new task right?** The 20 ms task exists, and 40 is a multiple of 20. A divider by 2 would work. The team
still chooses a new task for this example, because the controller must have a lower priority than the 20 ms functions.

**The counter.** The base is 5 ms.

| Value | Calculation | Result |
|---|---|---|
| Reload | 40 / 5 | 8 |
| Start value | Chosen, different from the neighbours | 3 |
| First run | 3 steps × 5 ms | 15 ms after the start |
| Runs per second | 1,000 / 40 | 25 |

**The load.** The controller needs 0.3 ms. This is 0.3 / 40 = **0.75 %** of the core. The average looks
harmless. But a task with a lower priority can now wait up to 0.3 ms longer in a single activation.

**The test.** After one second the raster counter shows 20, not 25. The reload value is 10: the
developer had copied the line of a 50 ms task, and 50 / 5 = 10. The controller calculates with 40 ms per step, but it runs every 50 ms.
Its integral part grows too slowly by the factor 40 / 50 = 0.8. The fan reaches its speed a little late, and the reason
is in the OS configuration, not in the controller.

#### 4. Elsewhere

| Question | Reference package | Usual AUTOSAR project | FreeRTOS |
|---|---|---|---|
| Activation of slow tasks | Counter in a fast base task | Alarm or schedule table | The task waits with a delay function |
| Content of the task | Common schedule file | Mapping in the RTE configuration | Function calls in the task code |
| Central overview | Schedule report | RTE and OS configuration | None |

With alarms, each slow task is independent. With the counter, all slow tasks have a fixed order relative to each
other and to the base task. In return, a delay of the base task moves all of them.

**Related**
- [Task naming](../../09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md) · [Rate division inside a task](../../09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md)
- [From schedule to configuration values](../../09_OS-and-Scheduling/01_learning/09_from_schedule_to_configuration_values.md) · [Runtime and stack measurement](../../09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md)
- Next: [Integrate a prebuilt library](10_integrate_a_prebuilt_library.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
