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
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_100ms.c" }
status: draft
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
`_neogen/neobuild/filegroup/`. The directory `includes/rtegen/` contains 2,685 header files in this
snapshot. Its sibling `src_files/rtegen/` contains 99 C files. These counts cover direct children of the
two directories, excluding plugin code in other file groups.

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

The header count also includes 338 files beginning with `SchM_`. Of these, 169 end in `_Type.h`. A BSW
module typically starts its search in this family. Counting every header as an application component
would therefore introduce a large error before even considering common RTE headers.

##### Choose the right translation unit

| C file group | Count | Where it helps |
|---|---:|---|
| `Rte.c` | 1 | Generated component instance data, communication and service calls |
| `Rte_Lib.c` | 1 | Shared runtime functions, including lifecycle entry points |
| Individual task sources | 97 | Runnable invocation, conditions and order inside a task |

There is one `TASK` definition in each of the 97 task files. To investigate a process that runs late,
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

For a scheduling question, choose the task by its full name. Four generated task filenames contain
`100ms`. Open `NeoTask_C0_Q1_100ms.c` for `NeoEGRClgLP_Mon_Proc`. Compare the hooks on either
side of the call with their definitions in `Rte_Hook.h`. Inspect the expansion to see what the
compiler actually receives. Note 05 shows why even the order of a hook and the operation it names
deserves a check.

#### 3. Worked Example

Set out to locate the startup of the sender-receiver plugin. The declaration of `Rte_Start` in
`Rte_Main.h` tells you the result type and arguments. That is enough to check a caller. It does not show
which support code starts.

Find the definition in `Rte_Lib.c`. Within it, locate `Rte_Rips_SRCom_Rte_Start`. The matching stop path
also appears in this file. For individual read and write operations, move to `Rte.c`, where the
corresponding APIs call plugin functions. A lifecycle breakpoint and a communication breakpoint therefore
belong in different translation units. Neither one by itself establishes how often a task runs.

Suppose a debugger shows that the write worked on the first attempt but the target value looks stale.
Verify the destination after macro expansion before moving the breakpoint. If the expression updates a
temporary copy, watching a separate backing object at that instant can give a misleading result. Identify
the code that transfers the copy, then stop on either side of the transfer. The legacy example in note 07
gives a concrete case in which two watches on the same logical quantity legitimately show different
values.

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
