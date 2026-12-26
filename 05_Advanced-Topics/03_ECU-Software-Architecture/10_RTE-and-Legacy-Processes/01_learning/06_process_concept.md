---
id: ecu-rte-and-legacy-processes-n-06-process-concept
title: Process concept
kind: concept
packages: [NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "7.2, 7.2.3" }
    - { release: R19-11, document: SWS_RTE, section: "8.5.1" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Process concept

### Cue Column
- How does a process relate to its calling task?
- Why can a short process body hide a substantial calculation?
- Why might a breakpoint fire only at startup?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph Tasks["Generated task bodies"]
    I["End of initialization"]
    P["100 ms task on core Y"]
    D["Clear request"]
  end
  subgraph M["One monitoring component"]
    A["Initialize"]
    B["Evaluate"]
    C["Handle clear request"]
  end
  I -->|calls| A
  P -->|calls| B
  D -->|calls| C
  classDef app fill:#cfe8ff
  classDef os fill:#e0e0e0
  class A,B,C app
  class I,P,D os
```
*Read each arrow independently. Three functions in the same source file have three different callers.*

A legacy **process** in the reference package is a function that the integration schedule names as a unit
of work. When its turn comes, a task calls it. Control returns to that caller when the function finishes.
The name can mislead readers used to a desktop operating system. There is no separate address space or
operating system task implied by a process entry here.

AUTOSAR describes a related unit of executable behavior as a **runnable entity**. A component description
can associate an event with the runnable. A timing event, for example, expresses a requested period.
Event-to-task mapping then connects that behavior to a task in the integrated ECU. These are separate
decisions. The source of a calculation can stay the same while its place in a schedule changes.

Keep three questions separate when reading a process. Which function implements the work? Which task
calls it? What makes the task reach that call? Each answer comes from a different part of the build.

#### 2. In the Reference Package

##### Start with the callable functions

The example of notes 06 to 10 is **invented**: a component `NeoDemo_Mon` that monitors a temperature. It has
the usual structure of a legacy component in the reference package. Its tasks belong to the
[training project](../../09_OS-and-Scheduling/01_learning/02_os_configuration_values.md) with the cores X, Y and Z;
only the event task `NeoTask_Demo_Clear` is added.
The public header `neodemo_mon_pub.h` declares three functions with no arguments and no return value.
The aggregate header `neodemo.h` includes that public header. A caller can learn how to call each
entry point from this pair, but the declarations say nothing about how often it runs.

| Entry point | Generated task containing the call | Purpose |
|---|---|---|
| `NeoDemo_Mon_Proc_Ini` | `NeoTask_CX_Q1_Ini` | Prepare the monitor during initialization |
| `NeoDemo_Mon_Proc` | `NeoTask_CY_Q1_100ms` | Run the periodic calculation |
| `NeoDemo_Mon_Clear_Proc` | `NeoTask_Demo_Clear` | Handle a clear request |

The different cores in the first two rows matter when setting a breakpoint. Watching core Y during
initialization can miss the entry that prepares this component. Conversely, observing initialization on
core X tells you very little about subsequent periodic execution on core Y.

##### Find the body behind a short function

In `neodemo_mon.c` the three definitions are short enough to make the monitor look almost empty. Look
at the include directives inside the braces. The file includes `neodemo_mon_priv.h` five times in
total. The first two inclusions occur outside the functions. The other three bring different sections of
the same private header into the function bodies.

The preprocessor selects the contents using `CODE_SECTION`. The initialization function selects section
2, the clear function selects section 3 and the cyclic function selects section 4. The private
header tests the selector and undefines it. Reading the header from top to bottom as one uninterrupted
calculation would combine work that runs under different conditions.

The cyclic section uses data that never appears in the argument list. Follow
`neodemo_mon_inf.h` into two different directories under `_neogen/neobuild/filegroup/includes/`.
Look for message declarations in `neomsgcp/neodemo_msg.h` and component data declarations in
`data/neodemo_mon_dat.h`. To understand when an input changes, follow the message path in note 07.

##### Check the caller

Which core handles a clear request? The name `NeoTask_Demo_Clear` gives no core number. In
`NeoConf/NeoOs/Os/Os_EcucValues.arxml`, follow the task assignment to its OS application, then follow
`OsApplicationCoreRef`. Both the clear task and the cyclic task belong to `NeoApp_Y_Q_1` on core Y.
The initialization task belongs to `NeoApp_X_Q_1` on core X. Filtering a trace by core Y still leaves
two different paths into the monitor. Keep the task and function name with every hit.

Find each full name in `NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched`. Search for the complete
process token because the cyclic name also begins the initialization name. The schedule places the three
entries under different tasks.

Then inspect the corresponding C files in `_neogen/neobuild/filegroup/src_files/rtegen`. The cyclic call
sits between generated runnable start and return hooks. A scheduling point follows that group. The task
can do more work after the process returns. Counting every appearance of the process name would count the
two hook names alongside the one call of interest.

> [!TIP]
> Check for a call of the exact C function. A match inside a hook name or a prototype gives a useful lead but cannot establish a second invocation.

#### 3. Worked Example

Suppose a monitor appears to run only once, shortly after power-up. A breakpoint report shows
`NeoDemo_Mon_Proc_Ini`. First identify the caller in the report. Finding the initialization task
accounts for that observation.

Move the breakpoint to the call of `NeoDemo_Mon_Proc` in the 100 ms task on core Y. If the task
reaches the call, follow the cyclic section of the private header and inspect the inputs. If the task
never reaches it, check task activation and the path through the generated caller before changing the
calculation.

The nominal period gives ten opportunities per second in steady operation. That arithmetic assumes every
period is serviced. A count of actual executions needs a trace over a defined time window.

Start a two-second trace just after a cyclic call. With calls exactly 100 ms apart, the trace
contains the next 20 cyclic entries. One clear request brings the total to 21 entries into
the component on core Y. Filter on the exact caller and symbol before treating the extra hit as
a scheduling fault.

#### 4. Elsewhere

A native software component can expose a runnable whose activation is described directly in its internal
behavior. In this example the integration starts with named C entry points and a process schedule. Both
investigations meet at generated task code. The different starting points explain why a search confined
to component descriptions can miss the original scheduling decision.

**Related**
- [Runnables and events](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/09_runnables_and_events.md)
- [AUTOSAR Software Components and VFB](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md)
- [07 · Message-based data exchange](07_message_based_data_exchange.md)
- [09 · Processes wrapped as runnables](09_processes_wrapped_as_runnables.md)
- [10 · Native component vs legacy process](10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
