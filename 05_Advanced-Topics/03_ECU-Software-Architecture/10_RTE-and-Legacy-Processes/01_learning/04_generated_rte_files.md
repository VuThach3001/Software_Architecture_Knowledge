---
id: ecu-rte-and-legacy-processes-n-04-generated-rte-files
title: Generated RTE files
kind: concept
packages: [generated_intermediates, logs, NeoESC]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1, 3.4.2, 5.3.1, 5.3.2, 5.3.3, 5.3.4, 5.3.6, 5.3.7, 5.3.8, 5.3.9" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte_Lib.c" }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/rtegen.log" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_Hook.h" }
status: reviewed
---

# Cornell Notes

## Topic: Generated RTE files

### Cue Column
- Where are `Rte_Start` and `Rte_Stop` declared and defined?
- Why might an API in a source file have no matching function symbol?
- Which files show when a process can run?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  Q{"What do you need to find?"}
  Q -->|Component access| H["Rte_neoesc_stack.h"]
  Q -->|Lifecycle| M["Rte_Main.h"]
  Q -->|Call order| T["Task source"]
  H -->|expand the API| A{"Out-of-line call?"}
  A -->|yes| C["Follow symbol to implementation"]
  A -->|no| L["Inspect expression at caller"]
  M --> B["Rte_Lib.c"]
  classDef rte fill:#ffe4b3
  class H,M,C,B rte
  classDef os fill:#e0e0e0
  class T os
```
*A search for an API spelling can end in a macro. Follow the expansion before looking for a function body.*

The RTE appears differently to the developer of a component and to the developer integrating the ECU. A
component needs the types, access operations and runnable declarations that form its contract. The
integrator also needs the implementation chosen for each access and the calls that dispatch the
runnables.

This distinction explains a common debugging problem. The source invokes an API, yet a debugger cannot
find a function with that exact spelling. A generated header can implement an operation as a macro. After
preprocessing, the call may have become a reference to data or a call to a differently named function. A
breakpoint on the caller and an inspection of the preprocessed expression can answer more than a search
through every generated C file.

#### 2. In the Reference Package

##### Find the two output directories

Start with `_neolog/neobuild/module/rtegen/rtegen.log` to identify the generation run. Then work under
`_neogen/neobuild/filegroup/`. The directory `includes/rtegen/` contains the headers. Its
sibling `src_files/rtegen/` contains the C files. To know the size of a build, count the direct children of the
two directories. Plugin code is in other file groups.

| Header | Evidence to look for |
|---|---|
| `Rte.h` | Common declarations used across generated interfaces |
| `Rte_Main.h` | Lifecycle declarations including `Rte_Start` and `Rte_Stop` |
| `Rte_Type.h` | Shared type declarations and includes for `Rte.h` and `Rte_Cfg.h` |
| `Rte_Cfg.h` | Configuration macros, including the `Rte_SysCon_` family |
| `Rte_Hook.h` | Instrumentation points for runnable execution and API activity |
| `Rte_neoesc_stack.h` | The component API and an include of its companion type header |

The application header gives a useful first reduction in search space. In `Rte_neoesc_stack.h`, examples
include `Rte_Call_` macros for operations, `Rte_DRead_` macros for data access and `Rte_IrvIWrite_`
macros for inter-runnable variables. Keep the entire suffix from the call. A search for the prefix alone
can mix different ports or even different mechanisms.

To find a BSW module's scheduler API, start with the `SchM_` family. Half of its
headers end in `_Type.h`. Check the matching interlink header for main function declarations and
exclusive areas. [Note 12](12_bsw_scheduler_headers.md) shows where NvM supplies its separate
exclusive area configuration.

##### Choose the right translation unit

The task count is an **invented** example: the 21 tasks of the
[training project](../../09_OS-and-Scheduling/01_learning/02_os_configuration_values.md) and the event task of note 06.

| C file group | Count | Where it helps |
|---|---:|---|
| `Rte.c` | 1 | Generated component instance data, communication and service calls |
| `Rte_Lib.c` | 1 | Shared runtime functions, including lifecycle entry points |
| Individual task sources | 22 | Runnable invocation, conditions and order inside a task |

There is one `TASK` definition in each task file, so the directory of the example has 22 + 2 = 24 C files. To investigate a process that runs late,
begin with its caller there. A function listed midway through a task can only start after earlier work on
that path has finished. Check conditional calls and rate dividers before treating the task period as the
invocation period of every function inside it.

For a missing value, start at the receiving component header instead. Follow the access to its
implementation. Look for an update in a producer path, then return to the two task bodies to compare
their execution order. This separates a missing write from a read that happened before the write.

##### Test a header search

Trace either of the two `Rte_DRead_` macros in `Rte_neoesc_stack.h`. Start at the spelling the
application uses, then take the function name from the macro expansion. The same header declares
that second name. Its definition in `Rte.c` reaches the start hook site, reads the value, reaches
the return hook site and returns the result. A breakpoint on the expanded function tests both
the name resolution and whether execution reaches that read.

For a scheduling question, choose the task by its full name, because several task filenames can contain
`100ms`. For the invented monitor of note 06, open `NeoTask_CY_Q1_100ms.c` and find `NeoDemo_Mon_Proc`. Compare the hooks on either
side of the call with their definitions in `Rte_Hook.h`. Inspect the expansion to see what the
compiler actually receives. Note 05 shows why the order of a hook and the operation it names
deserves a check.

#### 3. Worked Example

Set out to locate the startup of an RTE implementation plugin (note 05). The declaration of `Rte_Start` in
`Rte_Main.h` tells you the result type and arguments. That is enough to check a caller. It does not show
which support code starts.

Find the definition in `Rte_Lib.c`. A plugin that takes part in the lifecycle has its call there. Its name
starts with `Rte_Rips_<Plugin>_`. The matching stop path belongs to the same file. For individual read and write
operations, move to `Rte.c`, where an API of a selected plugin calls the plugin function. A lifecycle breakpoint and a communication breakpoint therefore
belong in different translation units. Neither one by itself establishes how often a task runs.

For a stale value in a legacy process, [note 07](07_message_based_data_exchange.md) traces the
writer copy, the base and the reader copy across two tasks.

#### 4. Elsewhere

SWS_RTE describes distinct header roles. A generator can distribute implementation work differently
across translation units. When changing generators, begin with the component contract, resolve the
configured macro expansion, then follow the symbols in that build. Reusing an old file count or assuming
that `Rte_Lib.c` always owns lifecycle code can send a search in the wrong direction.

**Related**
- [RTE API and generated accessors](../../../../02_Software/19_AUTOSAR/04_RTE/01_learning/02_rte_api.md)
- [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)
- [01 · RTE package tour](01_rte_package_tour.md)
- [05 · RTE plugins in use](05_rte_plugins_in_use.md)
- [09 · Processes wrapped as runnables](09_processes_wrapped_as_runnables.md)
- [12 · BSW scheduler headers](12_bsw_scheduler_headers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
