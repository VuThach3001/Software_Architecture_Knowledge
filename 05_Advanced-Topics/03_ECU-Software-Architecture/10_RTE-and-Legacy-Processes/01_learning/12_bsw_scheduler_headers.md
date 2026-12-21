---
id: ecu-rte-and-legacy-processes-n-12-bsw-scheduler-headers
title: BSW scheduler headers
kind: concept
packages: [generated_intermediates, Mem, configuration_output]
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
inventory counts generated interfaces. Task counts come from the OS configuration.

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
3. Open `src_files/rtegen/NeoTask_C1_Q1_Bg.c` under the file group. There is a local declaration near the beginning and a call between the start and return hooks for the NvM schedulable entity. The generated `Rte.c` includes `SchM_NvM.h`. The task file itself can be traced through its local declaration.

This mapping identifies a background event. None of these declarations promises a fixed interval between
invocations. For an actual interval, measure successive entries under representative load.

##### Check exclusive areas independently

`SchM_Enter` and `SchM_Exit` delimit access to an exclusive area. The generated mechanism depends on the
area and configuration. Searching the interlink headers here for `SchM_Enter_` finds definitions in
`SchM_Rte_Rips_SRCom.h`. It supplies two enter macros and two matching exits. The expansions invoke start
and return hooks. Follow those hook definitions in `Rte_Hook.h` before inferring any execution cost.

> [!WARNING]
> A scheduler header can contain a main function declaration without any exclusive area macros. An enter macro's name alone also cannot establish that interrupts are disabled.

#### 3. Worked Example

Suppose a trace shows entry into `NvM_MainFunction` but the expected internal work is missing. Where
should the next observation go?

```mermaid
sequenceDiagram
  participant T as Background task
  participant N as NvM main function
  participant W as Internal worker
  T->>N: NvM_MainFunction
  N->>N: Try to acquire lock
  opt Lock acquired
    N->>W: NvM_Prv_MainFunctionIntern
    W-->>N: Return
    N->>N: Release lock
  end
  N-->>T: Return
```
*The outer call can return without entering the worker. Place a trace on the decision as well as on the task call.*

In `NvM_MainFunction.c`, the result of `NvM_Prv_TryToGetLock` guards the internal call and the subsequent
release. Compare entry counts at the outer function and at the worker along this path. If the task calls
the outer function four times and the lock succeeds three times, this path enters the worker three times.
The fourth call still reached NvM. Changing the event mapping would address a different problem.

Compare that trace with a run in which the background task reaches NvM only three times and the worker
runs on every visit. Both runs show three worker entries. Counting the worker alone hides whether time
was lost before entering the module or at its internal lock. The number of outer calls distinguishes the
two runs, and the lock result tests the proposed explanation.

For a separate compilation failure, start at the opposite end of the chain. Check the preprocessed main
function source for the declaration supplied through the scheduler header. If the declaration is missing,
verify the include conditions and the actual header path chosen by the compiler. Measuring background
task timing cannot resolve a missing prototype.

#### 4. Elsewhere

A different integration might map a main function to a periodic task or invoke it from an explicit loop.
Look for the caller and the event source in each case. The distinction between a declaration, a dispatch
and a successful unit of work remains useful even with a handwritten scheduler.

**Related**
- [AUTOSAR BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/README.md)
- [04 · Generated RTE files](04_generated_rte_files.md)
- [05 · RTE plugins in use](05_rte_plugins_in_use.md)
- [09 · Processes wrapped as runnables](09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
