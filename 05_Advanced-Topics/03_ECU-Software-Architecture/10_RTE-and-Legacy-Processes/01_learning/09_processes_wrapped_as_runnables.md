---
id: ecu-rte-and-legacy-processes-n-09-processes-wrapped-as-runnables
title: Processes wrapped as runnables
kind: flow
packages: [NeoAirMod, NeoConf, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "7.2, 7.2.3, 7.3.2" }
    - { release: R19-11, document: SWS_RTE, section: "8.5.1, 8.5.1.1" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon/neoegrclglp_mon.c" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Component_SWCD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Rte_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_NeoEGRClgLP_Mon.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_Hook.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_100ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_IniEnd.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_DSM_Clear.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_Ini.c" }
status: reviewed
---

# Cornell Notes

## Topic: Processes wrapped as runnables

### Cue Column
- Which field identifies the runnable’s C entry point?
- How do you distinguish a timing event from an external trigger?
- Can positions 404 and 240 establish order across two tasks?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Event-to-task mapping"] -->|RteEventRef| E["Timing event"]
  E -->|startOnEvent| R["Runnable entity"]
  R -->|symbol| C["Original C process"]
  M -->|RteMappedToTaskRef| T["OS task"]
  T -.->|generated call| C
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  classDef os fill:#e0e0e0
  class R,C app
  class M,E rte
  class T os
```
*The solid arrows follow model references. The dashed arrow shows the call to look for in the generated task body.*

The debugger stops in a process whose name ends in `_Proc`. The RTE configuration mentions a runnable
whose name starts with `RE_`. Where is the call between those two functions? In this example there is
only one function. The runnable has a model name and a separate field for the C entry point.

A runnable describes a unit of work. An RTE event identifies a reason to run it. A timing event carries a
period, and its `START-ON-EVENT-REF` selects a runnable within the component's internal behavior. The
runnable's `SYMBOL` tells the generator which entry point implements the work. Keeping these fields
separate lets an integrator describe existing C code without renaming its public functions.

For a task-based invocation, follow the event to the ECU configuration. The mapping associates the event
with an OS task. The configured position helps order work within that task. It carries no unit of time.
To find out what triggers the call, check whether the task evaluates a condition at that position
or calls the runnable every time the task reaches it.

#### 2. In the Reference Package

![The 100 ms event targets a runnable and maps to task position 240. The generated task calls the process symbol.](assets/09_processes_wrapped_as_runnables-dispatch.svg)
*Follow the event along both branches. The symbol identifies the function to call, and the mapping identifies its caller.*

##### Follow one scheduled process

The schedule in `NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched` lists `NeoEGRClgLP_Mon_Proc`
under `NeoTask_C0_Q1_100ms`. The component source under `NeoAirMod` supplies the function. Look in the
scheduling extension's output to see how those two independently named objects enter the RTE model.

1. Open `_neoout/neo_OsArSchedExtn_Component_SWCD.arxml` and select the application component type named `NeoEGRClgLP_Mon`. Use the complete short name. Another component in this file shares the first part of the name.
2. Within its internal behavior, find the timing event. Its period is 0.1 seconds. Follow the event's start reference to `RE_NeoEGRClgLP_Mon_Proc` and compare the runnable's symbol with the process name in the schedule.
3. In `NeoRteCfgGen_Rte_EcucValues.arxml`, find the `RteEventToTaskMapping` whose `RteEventRef` resolves to that event. Check `RteMappedToTaskRef` and `RtePositionInTask` together. The target is the 100 ms task, the position is 240 and the configured activation offset is zero.
4. Open `NeoTask_C0_Q1_100ms.c` in the generated `src_files/rtegen` group. Search for the symbol as a function call. The task includes `Rte_NeoEGRClgLP_Mon.h` and calls the original process directly between runnable start and return hooks.

The hook names carry the runnable name, so searching for `RE_` alone can leave a reader looking at
instrumentation. Check the statement between the hooks. For a breakpoint on the computation, use the
process symbol. To investigate tracing, inspect the hook definitions in `Rte_Hook.h`. A hook appearing in
task source does not establish that it records anything in the compiled image.

##### Check all three entries of this wrapper

| Process suffix after `NeoEGRClgLP_Mon` | Event kind | Target task | Position |
|---|---|---|---|
| `_Proc` | Timing | `NeoTask_C0_Q1_100ms` | 240 |
| `_Proc_Ini` | External trigger | `NeoTask_C1_Q1_IniEnd` | 404 |
| `_DSMClear_Proc` | External trigger | `NeoTask_DSM_Clear` | 97 |

The initialization suffix describes the purpose of the function. Reading the event shows how the model
starts it. In this wrapper both external triggers have required ports with trigger interfaces. The cyclic
event gets its cadence from the period field. Inferring an `InitEvent` from the spelling of the second
function would send a search to the wrong event class.

In this build, activation of the corresponding task supplies each external trigger. Open
`NeoTask_C1_Q1_IniEnd.c` for initialization and `NeoTask_DSM_Clear.c` for diagnostic clearing.
Both task bodies call the monitor process unconditionally between its runnable hooks. Neither
contains an `if` that tests the trigger again. To investigate a missing call, first trace the
activation of the task that owns it.

Across this single wrapper file, 1,078 application component types contain 4,191 runnable entities.
Counting events separately gives 2,474 timing events, 1,441 external trigger events, 706 initialization
events and 56 background events. Multiple events can refer to the same runnable. To count distinct entry
points reached by those events, resolve their targets and inspect the symbols before counting. Summing
event elements answers a different question.

Build an index of runnable paths from the package, component type, internal behavior and runnable
name. Resolve the 4,677 start references against it. They all resolve, reaching 4,131 distinct paths.
Of these paths, 3,891 occur once and 240 occur more than once. That leaves 60 of the 4,191 runnable
declarations without a start reference in this file. Check other inputs and generated callers before
drawing any conclusion about whether those functions execute.

##### Match the full component name

A prefix search brings up two similarly named components. Compare the exact component in each
event reference before placing the breakpoint.

| Wrapper | Cyclic position in `NeoTask_C0_Q1_100ms` | Initialization event | Task and position |
|---|---:|---|---|
| `NeoEGRClgLP_MonEta` | 239 | Initialization | `NeoTask_C1_Q1_Ini` at 103 |
| `NeoEGRClgLP_Mon` | 240 | External trigger | `NeoTask_C1_Q1_IniEnd` at 404 |

The generated 100 ms task calls the two cyclic functions in that order. A breakpoint in the first
initialization task, however, misses the second component's setup entirely.

#### 3. Worked Example

Suppose a reviewer compares positions 404 and 240 for `NeoEGRClgLP_Mon` and
concludes that initialization must run later. First group the entries by task. These positions belong to
different tasks, so a numerical comparison cannot establish their execution order.

To check the cyclic rate separately, convert the timing event's 0.1 seconds to 100 milliseconds. Ten such
intervals span one second. That is the nominal cadence. A trace of actual start times would also reflect
delays between task activation and reaching this particular call.

#### 4. Elsewhere

An application that supplies its own component description can specify the runnable, entry symbol and
event directly. In the example above the scheduling extension supplies those model elements. The same
debugging method works for both origins. Resolve the event, identify the implementing symbol and verify
the actual caller before drawing conclusions about timing.

**Related**
- [Task mapping of runnables](../../../../02_Software/19_AUTOSAR/04_RTE/01_learning/04_task_mapping_of_runnables.md)
- [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)
- [06 · Process concept](06_process_concept.md)
- [04 · Generated RTE files](04_generated_rte_files.md)
- [10 · Native component vs legacy process](10_native_component_vs_legacy_process.md)
- [From schedule to configuration values](../../09_OS-and-Scheduling/01_learning/09_from_schedule_to_configuration_values.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
