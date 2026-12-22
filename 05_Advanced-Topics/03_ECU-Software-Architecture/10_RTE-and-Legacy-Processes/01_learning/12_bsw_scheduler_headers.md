---
id: ecu-rte-and-legacy-processes-n-12-bsw-scheduler-headers
title: BSW scheduler headers
kind: concept
packages: [generated_intermediates, Mem, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "6.3.1, 6.3.2, 6.5.1, 6.5.2" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.6.1" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/SchM_NvM.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/SchM_NvM_Type.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/SchM_Rte_Rips_SRCom.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_Hook.h" }
    - { package: Mem, path: "Mem/NvM/NvM_Prv_HideRteApi.h" }
    - { package: Mem, path: "Mem/NvM/NvM_MainFunction.c" }
    - { package: NeoConf, path: "NeoConf/Mem/NvM/NvM_Cfg_SchM.h", symbols: [SchM_Enter_NvM_Main, SchM_Exit_NvM_Main] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/project/NvM_Cfg_SchM.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg_BSWMD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Rte_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_Bg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
status: reviewed
---

# Cornell Notes

## Topic: BSW scheduler headers

### Cue Column
- Which header provides the scheduler interface, and where do its types come from?
- Which artifact identifies the task assigned to the NvM background event?
- What does the NvM exclusive area protect, and when does the worker run?
- How could the outer call run without reaching the internal worker?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  H["SchM_NvM.h"] -->|includes| Y["SchM_NvM_Type.h"]
  Y -->|includes| R["Rte_Type.h"]
  H -->|declares| M["NvM_MainFunction"]
  D["NvM background event"] -->|mapped to| T["NeoTask_C1_Q1_Bg"]
  T -->|calls| M
  C["NvM_MainFunction.c"] -->|defines| M
  classDef svc fill:#e6d9ff
  classDef rte fill:#ffe4b3
  classDef os fill:#e0e0e0
  class D,M,C svc
  class H,Y,R rte
  class T os
```
*Three paths converge on the same NvM function. Follow the declaration for an interface problem, the task for a scheduling problem and the definition for a behaviour problem.*

A compiler can see the prototype of a background function even when no task calls it. This is the first
distinction to make when opening a Basic Software Scheduler header.

The RTE generator supplies a module interlink header for the BSW scheduler interface and a companion
header for its types. The interlink header exposes the interface used by a BSW implementation. The types
header lets the generator supply the associated type information separately. SWS_RTE 6.3 describes both
files. SWS_BSWGeneral 5.1.6.1 gives the module author's perspective on including the interlink header.

For a service such as the nonvolatile memory manager (NvM), keep two questions in view. Which
declarations does the implementation see when compiled? Which scheduled entity does the integrated ECU
invoke? A successful build alone cannot answer the second question.

#### 2. In the Reference Package

##### Identify the pair

In `_neogen/neobuild/filegroup/includes/rtegen`, the pattern `SchM_*.h` matches 338 files. Separate the
names ending in `_Type.h` before counting module interfaces. There are 169 such files and 169
corresponding interlink headers. Checking each basename against its companion confirms the pairing. This
inventory counts generated interfaces. R19-11 SWS_RTE sections 6.3.1 and 6.3.2 associate each pair
with a `BswSchedulerNamePrefix`. Compare the set of prefixes after removing the two suffixes. Two equal
file counts could otherwise hide a missing companion for one prefix and an extra file for another.

| File | What to follow |
|---|---|
| `SchM_NvM.h` | Prototype of `NvM_MainFunction`, memory section markers and includes |
| `SchM_NvM_Type.h` | Include of `Rte_Type.h` for the shared type definitions |
| `Rte_Intl.h` and `Rte_Hook.h` | Additional generated dependencies included by `SchM_NvM.h` |
| `NvM_MemMap.h` | Section handling around the declaration |

Start at `Mem/NvM/NvM_MainFunction.c` to see the module's side. It includes `NvM_Prv_HideRteApi.h`. That
private header makes separate decisions about exposing the RTE services and including the scheduler
interface. The latter depends on the memory library's RTE selection and the NvM configuration for the
main function. To diagnose a missing declaration, follow these conditions with the compiler definitions
for the translation unit in question.

##### Locate the scheduling decision

Work through three files in order. Each resolves a different reference.

1. In `_neoout/NvM_Cfg_BSWMD.arxml`, the background event `EV_MainFunction` starts the schedulable entity `SE_MainFunction`. Its implemented entry is `NvM_MainFunction`. Search for the event within the NvM description because other modules can use similar short names.
2. In `NeoRteCfgGen_Rte_EcucValues.arxml`, find the NvM event reference and read the `RteBswMappedToTaskRef` in the same mapping. Its target is `NeoTask_C1_Q1_Bg`.
3. Open `src_files/rtegen/NeoTask_C1_Q1_Bg.c` under the file group. This task file does not include `SchM_NvM.h`. It declares `NvM_MainFunction` near the top and calls it between the start and return hooks for the NvM schedulable entity. The generated `Rte.c` includes `SchM_NvM.h`.

This mapping identifies a background event. None of these declarations promises a fixed interval between
invocations. For an actual interval, measure successive entries under representative load.

##### Check exclusive areas independently

`NvM_MainFunction.c` also includes `NvM_Cfg_SchM.h`. The hand-maintained configuration header at
`NeoConf/Mem/NvM/NvM_Cfg_SchM.h` has an identical copy in
`_neogen/neobuild/filegroup/includes/project/`. It defines two inline functions.
`SchM_Enter_NvM_Main` takes a non-nesting lock from the BSW service library and
`SchM_Exit_NvM_Main` releases it. A search confined to `SchM_NvM.h` misses this exclusive area.

The header sets the protection switch to `TRUE`. For any setting other than `FALSE`,
`NvM_Prv_TryToGetLock` uses both inline functions around its test and update of the busy flag.
The helper leaves the exclusive area before returning its decision. If it claimed the flag, the
worker runs with the flag set. After the worker returns, `NvM_Prv_ReleaseLock` clears the flag.

Compare `SchM_Rte_Rips_SRCom.h`. Each of its two enter macros expands only to the `_Start` and
`_Return` calls of the corresponding `Rte_EnterHook`. Each matching exit macro does the same with
`Rte_ExitHook`. None of the four expansions calls an OS lock or interrupt service. Inspect
`Rte_Hook.h` to see what the hooks themselves do.

#### 3. Worked Example

Suppose a trace shows entry into `NvM_MainFunction` but the expected internal work is missing. Where
should the next observation go?

```mermaid
sequenceDiagram
  participant T as Background task
  participant N as NvM main function
  participant S as NvM exclusive area
  participant W as Internal worker
  T->>N: NvM_MainFunction
  N->>S: SchM_Enter_NvM_Main
  N->>N: Test the busy flag and set it if free
  N->>S: SchM_Exit_NvM_Main
  opt This call claimed the flag
    N->>W: NvM_Prv_MainFunctionIntern
    W-->>N: Return
    N->>N: Clear the busy flag
  end
  N-->>T: Return
```
*With protection enabled, the SchM lock covers the flag check and update. The worker starts after the exit call and only if this invocation claimed the flag.*

Trace the return value of `NvM_Prv_TryToGetLock`. Even a call that finds the flag busy enters
and leaves the exclusive area. Counting SchM calls alone cannot tell you whether the worker ran.
There are two calls to `NvM_Prv_MainFunctionIntern` in `NvM_MainFunction.c`. Filter the trace by
return address or caller to count only entries from `NvM_MainFunction`.

If the task calls the outer function four times and finds the flag busy once, this path enters the
worker three times. All four calls reached NvM.

| Example trace | Outer calls | Successful flag claims | Worker entries from this caller |
|---|---:|---:|---:|
| Flag already busy once | 4 | 3 | 3 |
| One fewer task visit | 3 | 3 | 3 |

The same worker count fits both runs. Now suppose the second call site also enters the worker once
during the first run. A global counter would read four, exactly matching the four outer calls and
hiding the skipped invocation. Compare the filtered count with the helper's return values to
distinguish the two explanations.

For a separate compilation failure, start at the opposite end of the chain. Check the preprocessed main
function source for the declaration supplied through the scheduler header. If the declaration is missing,
verify the include conditions and the actual header path chosen by the compiler. Measuring background
task timing cannot resolve a missing prototype.

#### 4. Elsewhere

A different integration might map a main function to a periodic task or invoke it from an explicit loop.
Look for the caller and the event source in each case. The distinction between a declaration, a dispatch
and a successful unit of work remains useful even with a handwritten scheduler.

**Related**
- [Basic Software Scheduler](../../../../02_Software/19_AUTOSAR/04_RTE/01_learning/05_bsw_scheduler.md)
- [AUTOSAR BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/README.md)
- [04 · Generated RTE files](04_generated_rte_files.md)
- [05 · RTE plugins in use](05_rte_plugins_in_use.md)
- [09 · Processes wrapped as runnables](09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
