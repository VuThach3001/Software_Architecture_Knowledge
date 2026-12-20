---
id: ecu-code-generation-n-02-rte-generator-run
title: "The RTE generator run: inputs, outputs and who reads them"
kind: flow
packages: [Rte, NeoOs, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1, 3.4, 3.4.2, 3.4.3, 4.2.9.4, 5.3, 6.3" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen", symbols: [RtegenOptions.txt, autosar_files_all.lst, Rte_BSWMD.arxml, Rte_McSupportData.arxml, iocNeeds.arxml, osNeeds.arxml] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: [Rte.c, Rte_Lib.c, "NeoTask_<task>.c"] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen", symbols: [Rte_Type.h, Rte_Hook.h, Rte_Cfg.h] }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/rtegen.log" }
status: reviewed
---

# Cornell Notes

## Topic: The RTE generator run: inputs, outputs and who reads them

### Cue Column
- Which AUTOSAR phase of the RTE generator does the build run, and which one does it skip?
- How many input files does the generator read, and which of them were written minutes earlier?
- What are the four kinds of C file it writes, and how many task files are there?
- Which header pairs exist per component and per BSW module?
- Which generated description files go to the OS generator, the A2L generator and the bypass preparation?
- Why does a clean build print 33,727 RTE warnings, and which single warning makes up almost all of them?
- How does the compiler find the generated RTE?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    V["ECU configuration values<br/>incl. Rte and EcuC"] --> G["RTE generator<br/>generation phase"]
    D["Component and BSW<br/>descriptions"] --> G
    G --> C["RTE code: C files"]
    G --> H["RTE headers"]
    G --> B["BSW module description<br/>of the generated RTE"]
    G --> M["MC-support description"]
    G --> I["IOC configuration"]
    classDef rte fill:#ffe4b3,stroke:#333
    class G,C,H,B,M,I rte
```
*The generation phase in the standard: code and headers for the compiler, three descriptions for the rest of the build.*

The RTE generator works in several roles (SWS_RTE 3). In the **contract phase** it writes
only a component's application header, so the component can be written and compiled
before the ECU is integrated (SWS_RTE 3.1.1). In the **generation phase** it reads the
complete ECU configuration and writes the RTE and the Basic Software Scheduler code
(SWS_RTE 3.4, 3.4.2). It must also describe what it generated: a BSW module description
of the RTE (3.4.3), measurement-and-calibration support data (4.2.9.4) and, when the
IOC is used, the IOC configuration (3.4.2). The file names are fixed by the standard:
`Rte.h`, `Rte_Main.h`, `Rte_<Component>.h`, `Rte_<Component>_Type.h`, `Rte_Type.h`,
`Rte_Cfg.h`, `Rte_Hook.h` (SWS_RTE 5.3) and `SchM_<Module>.h` with
`SchM_<Module>_Type.h` for BSW modules (SWS_RTE 6.3). How the RTE works at run time is
the general topic [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant BF as build action rtegen.codegen.rtegen
    participant W as config_rtegen 2.24.0
    participant R as RTA-RTE 12.2.1
    participant FS as _neogen and _neolog
    BF->>W: options file config_rtegen.xml
    W->>W: check parameters, write RtegenOptions.txt
    W->>R: options + 577 input files + task recurrence
    R->>FS: 99 C files to src_files/rtegen
    R->>FS: 2,685 headers to includes/rtegen
    R->>FS: BSWMD, MC-support, IOC and OS needs to module/rtegen
    R->>FS: rtegen.log, RteErr.xml to _neolog
    W->>FS: IOC patch step, config_rtegen.log
    Note over BF,FS: 49 s in the recorded build
```
*A wrapper prepares the command line, the commercial generator does the work, and a small
patch step runs after it.*

##### The call
The action `rtegen.codegen.rtegen` runs after the configuration generator of
[note 01](01_rte_configuration_generation.md), with one short configuration step (`rtegen.conf.rips`) in
between. It calls a project wrapper, `config_rtegen`
(version 2.24.0), with `_neogen/neobuild/module/rtegen/opt/config_rtegen.xml`. The wrapper checks
the parameters, writes the real option file `_neogen/neobuild/module/rtegen/RtegenOptions.txt` and
starts the generator, ETAS RTA-RTE 12.2.1. Afterwards it runs an "IOC patch" script and
reports success. Only the **generation phase** is run: the folder
`includes/rte_contract` is created but stays empty, so contract headers play no part in
the integration build.

Read in own words, `RtegenOptions.txt` says:

- route `*.c` to `src_files/rtegen`, `*.h` to `includes/rtegen`, everything else to
  `module/rtegen`, the error report to `_neolog`;
- read the input list `_neogen/neobuild/module/rtegen/autosar_files_all.lst` (577 files) and
  build the RTE for one named ECU instance;
- target RTA-OS (the OS environment), allocate implicit-communication buffers per task,
  keep exclusive-area optimisation off and the configuration check *weak*;
- demote two named errors to warnings;
- add the task periods from `neortecfggen_rteopts.txt` (56 tasks).

Of the 577 inputs, 298 come straight from the packages and `NeoConf`. 274 come from `_neoout`,
written earlier in the same build by the configuration process: generated BSW module and
component descriptions, type definitions and the scheduling extension's exports. The last
five are the outputs of `neortecfggen`, written a minute before.

##### What comes out
| Where | Files | Content (own words) |
|---|---|---|
| `src_files/rtegen` | `Rte.c` (2.1 MB) | Buffers, API functions, initialisation of the whole RTE |
| | `Rte_Lib.c` (27 KB) | Library helpers the generated code shares |
| | 97 × `NeoTask_<task>.c` | One task body per OS task, see [Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md) |
| `includes/rtegen` | 1,168 `Rte_<Comp>_Type.h` and as many `Rte_<Comp>.h` | Type header and application header per component type |
| | 169 `SchM_<Mod>.h` + 169 `SchM_<Mod>_Type.h` | Scheduler interlink headers per BSW module |
| | `Rte.h`, `Rte_Main.h`, `Rte_Type.h` (475 KB), `Rte_Cfg.h`, `Rte_Const.h`, `Rte_Intl.h`, `Rte_Cbk.h`, `Rte_Buffers.h`, `Rte_DataHandleType.h`, `iocNeeds.h` | Fixed RTE-wide headers |
| | `Rte_Hook.h` (7 MB) | VFB trace hooks, all empty here, see [note 05](05_trace_instrumentation.md) |
| `module/rtegen` | `Rte_BSWMD.arxml` (17 MB) | BSW module description of the generated RTE |
| | `Rte_McSupportData.arxml` (129 MB) | Measurement and calibration support for RTE buffers |
| | `iocNeeds.arxml`, `osNeeds.arxml` | IOC channels and OS objects the RTE needs |
| | `rte_measurable.xml`, `rte_rteobjects.xml`, `dependency.txt` | Reports and a make-style dependency list |

##### Who reads what
- **The compiler.** The 99 C files are 99 of the 6,551 entries of the project compile list
  (`_neogen/neobuild/filegroup/compiler/src_lists/_prj_c_compilegroup.lst`); `includes/rtegen` is
  the third folder of the include path, after the flattened package headers and the
  configuration headers. A component includes its own `Rte_<Comp>.h`; 382 compiled C
  files include an `Rte_…` header directly, 99 of them the RTE's own C files.
- **The OS generator** (`corepost.rtaos`, [note 04](04_os_generation.md)) reads
  `iocNeeds.arxml` and writes `_neogen/neobuild/module/corepost/Rte_McSupportData_updated.arxml`,
  a copy of the RTE's MC-support data in which the symbol names of the IOC buffers are
  filled in (the RTE leaves a placeholder for each of the 12 IOC communications that are
  measured; `iocNeeds.arxml` defines 31 IOC communications in all).
- **The A2L generator** (`asap2.ara2lgen`) reads that *updated* file; the bypass-hook
  preparation (`exectarget.ehooks`) reads the original.
- **Nobody** reads `osNeeds.arxml`: the generator says so itself in an info message (the OS
  objects must be integrated upstream), and in this project the scheduling extension
  supplies them.

##### 33,727 warnings, 0 errors
The run ends with "0 errors, 33,727 warnings and 6,489 info messages", and
`_neolog/neobuild/module/rtegen/RteErr.xml` holds them in machine-readable form (17 MB).
One code accounts for 32,839 of the warnings: an RTE event that no event-to-task mapping
references. The legacy processes declare many events that the schedule never uses, so
the warning is expected and is not a triage target. Of the other 888, the largest groups
are 568 "component type has no ports" warnings, 97 flat-map instances that reference
several component prototypes and 83 components mapped to the same partition more than
once; small groups include eight data items without MC-support and eight activation-limit
hints.

> [!WARNING]
> Count warnings **per code** before and after a change. A new code, or a jump in a small
> group, is a signal; the 32,839 unmapped events are background noise.

#### 3. Worked Example
**From a component to its compiled RTE call.** A component type `MyComp` (invented) has a
runnable that reads one port with implicit communication.

1. `neortecfggen` mapped the runnable's timing event to a 10 ms task (note 01).
2. RTA-RTE writes `includes/rtegen/Rte_MyComp_Type.h` (its data types) and
   `includes/rtegen/Rte_MyComp.h` (the API macros it may call), and adds the runnable call
   with its copy-in and copy-out to that task's `NeoTask_<task>.c`.
3. The component's own C file only includes the application header:

```c
#include "Rte_MyComp.h"          /* found in includes/rtegen */

void MyComp_Run10ms(void)        /* runnable, called from NeoTask_<task>.c */
{
    uint16 rpm = Rte_IRead_MyComp_Run10ms_EngSpd_Val();
    Rte_IWrite_MyComp_Run10ms_Load_Val(rpm / 4u);
}
```

4. `build.compile` compiles the component file and `NeoTask_<task>.c` with the same include path,
   so both see the same buffer names from `Rte_MyComp.h` and `Rte.c`.

If the header is missing, the component was not part of the generated RTE: look for it in
the flat view and the RTE values of note 01 before anything else.

#### 4. Elsewhere

| Aspect | Reference package | Other commercial RTE generators | Open tooling |
|---|---|---|---|
| Generator | RTA-RTE behind a project wrapper | Vector MICROSAR RTE, Elektrobit RTE (to verify the exact product names) | No complete open RTE generator; projects write thin hand-made RTE layers |
| Phases used in the build | Generation only | Contract phase for suppliers, generation at integration | — |
| Extra outputs | BSWMD, MC-support, IOC and OS needs | Same set, required by SWS_RTE 3.4 | — |
| Warning handling | Count per code, ignore the known flood | Same | — |

**Related**
- Before: [RTE configuration generation](01_rte_configuration_generation.md) · next: [Memory map header generation](03_memory_map_header_generation.md), [OS generation](04_os_generation.md)
- [Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md) · [Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)
- [RTE and legacy processes](../../10_RTE-and-Legacy-Processes/README.md) (planned: generated RTE files)
- General: [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
