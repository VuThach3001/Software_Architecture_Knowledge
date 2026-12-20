---
id: ecu-code-generation-n-04-os-generation
title: "OS generation: where the kernel generator sits in the chain"
kind: flow
packages: [NeoOs, Rte, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "5.1.2, 7.10" }
    - { release: R19-11, document: SWS_RTE, section: "3.4.2" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/corepost/os_postproc/neo_OsShell_RTAOS.opt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/corepost", symbols: [Rte_McSupportData_updated.arxml, filelist_corepost_gen_lib.lst] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/src_lists", symbols: [_prj_c_compilegroup.lst, _neoos_c_compilegroup.lst] }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_PostProcess.pl" }
    - { package: logs, path: "build.log", symbols: [corepost.rtaos] }
status: reviewed
---

# Cornell Notes

## Topic: OS generation: where the kernel generator sits in the chain

### Cue Column
- Why does the OS generator run after the RTE generator and not before it?
- Which two files from the RTE stage does it read or rewrite?
- Which include folders does it see, and why does it get its own copy of the package headers?
- Are the kernel sources in `src_files/corepost` compiled by `build.compile`?
- Which generated file passes the kernel to the linker?
- What does the post-process step check in the RTE task bodies?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    RG["RTE generator"] -->|"IOC needs"| OG["OS generator"]
    RG -->|"MC-support data"| OG
    OC["OS configuration values"] --> OG
    OG --> H["OS headers"]
    OG --> L["kernel library"]
    OG -->|"MC-support + IOC symbols"| A2L["A2L generator"]
    H --> CC["compile"]
    L --> LK["link"]
    classDef rte fill:#ffe4b3,stroke:#333
    classDef os fill:#e0e0e0,stroke:#333
    class RG rte
    class OC,OG,H,L os
```
*In a multicore AUTOSAR build the OS generator is downstream of the RTE: the RTE decides which IOC channels exist.*

A static AUTOSAR OS is generated from its configuration. The standard leaves the file
structure of the generated code to the vendor and only requires the IOC generator to write
one extra header, `Ioc.h`, for the users of the IOC (SWS_OS 5.1.2). On a multicore ECU one
input of that generation comes from the RTE: when components on different cores or partitions
exchange data, the RTE generator writes the IOC configuration (SWS_RTE 3.4.2), and the OS
generator turns it into IOC functions and buffers (SWS_OS 7.10). The kernel generator, its
outputs and the reasons for one C file per service are explained in depth in
[The generated kernel and its headers](../../09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md);
this note only places it in the code-generation chain and closes two open questions.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant RT as rtegen stage
    participant PP as corepost.rtaos post-process
    participant OG as RTA-OS generator
    participant CC as build.compile and link
    RT->>PP: iocNeeds.arxml, Rte_McSupportData.arxml
    PP->>PP: copy package headers to includes/rtaos
    PP->>PP: scan RTE task bodies (mixed-mode check)
    PP->>CC: neo_OsShell_Cfg.h in includes/corepost
    PP->>OG: options file, OS and EcuC exports, IOC needs
    OG->>CC: Os.h, Os_Cfg.h, Os_ConfigInterrupts.h, Ioc.h
    OG->>CC: RTAOS.a in module/corepost/libs
    OG->>PP: Rte_McSupportData_updated.arxml
    Note over OG: kernel C kept in src_files/corepost, not compiled by the build
```
*The stage boundary: two files in from the RTE stage, headers and a library out to the compile and link stages.*

##### Position and timing
The action `corepost.rtaos` runs after the whole data stage and a short plausibility check
(`corepost.dsmplausibility`), and took 1 min 22 s in the recorded build (the ordering is analysed in
[Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md)).
It is driven by the scheduling extension's post-process script
`NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_PostProcess.pl` and ends with the summary that
the OS generator reported 13 warnings, pointing to its own log under
`_neolog/neobuild/module/corepost/os_postproc`.

##### Inputs from earlier generators
The generator's options file `_neogen/neobuild/module/corepost/os_postproc/neo_OsShell_RTAOS.opt`
answers the question that the build-pipeline notes left open (why the OS comes after the
RTE). Next to the two exports of the scheduling extension (OS values and EcuC values,
copied from `_neoout`) it lists:

- `_neogen/neobuild/module/rtegen/iocNeeds.arxml`: the IOC channels the RTE generator needs;
- an MC-support file to update, `_neogen/neobuild/module/corepost/Rte_McSupportData_updated.arxml`.
  Before the run it is a copy of the RTE's `Rte_McSupportData.arxml` (the generator's
  backup `Rte_McSupportData_updated.bak` is byte-identical to it). The RTE leaves a
  placeholder where the symbol of each measured IOC communication belongs (12 of the 31 in
  `iocNeeds.arxml` carry a measurement reference); the OS generator
  fills in the names of its IOC buffers (`Os_Ioc_…`), so that the A2L generator can
  describe them later;
- include folders of earlier stages: `corepost`, `corecfg`, `rtaos`, `rtegen`, `armemmap`,
  `neortecfggen`, `rips` and the RTE configuration folder.

`includes/rtaos` is new in this stage. The log says the action "maintains a single
directory of project headers for the OS call": it holds the same 4,744 headers as
`includes/project` (identical folder contents), so the OS tool sees one flat folder
instead of hundreds of package folders.

Before calling the generator, the post-process also scans all 97 RTE task bodies for the
mixed-mode scheduling check and logs every prescaler condition it finds (the rate
division of [Rate division inside a task](../../09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md))
into `neo_OsArSchedExtn_MMS_Check.log`.

##### Outputs and how they are consumed
| Output | Consumer |
|---|---|
| `includes/corepost`: `Os.h`, `Os_Cfg.h`, `Os_ConfigInterrupts.h`, `Ioc.h`, `neo_OsShell_Cfg.h` | Every compiled unit that calls the OS or the IOC; `corepost` is the sixth folder of the include path |
| `src_files/corepost`: 102 C and 7 assembler files | Nobody in the build: read them in the debugger |
| `module/corepost/libs/RTAOS.a` (1.6 MB) and its signature file | The link, via `filelist_corepost_gen_lib.lst` |
| `module/corepost/Rte_McSupportData_updated.arxml` | `asap2.ara2lgen` |

> [!NOTE]
> Does `build.compile` compile the kernel sources a second time? No: neither compile list
> (`_prj_c_compilegroup.lst`, 6,551 entries; `_neoos_c_compilegroup.lst`, 23 entries)
> contains a single file from `src_files/corepost`. The project's link library list
> (`_neogen/neobuild/module/build/prj_libraries.lst`) names `_reduced_rtaos.a`, which
> `build.compile.libgen` makes from `RTAOS.a` by deleting eight objects listed in
> `module/corepost/lib_rtaos_o_filenames.lst`: the interrupt disable, enable, suspend and
> resume services, `GetSpinlock` and `Idle` (to verify where the project supplies these
> eight instead).

#### 3. Worked Example
**A new IOC channel.** A component on core 0 starts sending a value to a component on
core 3 (different OS-Applications).

1. `neortecfggen` and the RTE generator (notes 01 and 02) see the cross-partition connection.
   RTA-RTE adds a channel to `iocNeeds.arxml` and writes the `Rte_` code that calls the IOC.
2. In `corepost.rtaos` the OS generator reads the new channel and generates the matching
   IOC send and receive functions into `Ioc.h` and the kernel library, and writes the
   buffer's symbol name into `Rte_McSupportData_updated.arxml`.
3. `build.compile` compiles the RTE code against the new `Ioc.h`; the link takes the
   functions from the library; the A2L generator describes the new buffer so it can be
   measured.

If someone ran the OS generator before the RTE generator, step 2 would miss the channel
and the compile or link would most likely fail on an undefined IOC function. This is why the order is fixed.

#### 4. Elsewhere

| Aspect | Reference package | Other AUTOSAR stacks | Open kernels |
|---|---|---|---|
| IOC input | `iocNeeds.arxml` from the RTE generator | The same file pattern, or the RTE writes the IOC code itself (to verify per vendor) | Usually no IOC |
| Kernel delivery | Library built by the OS tool | Generated C compiled by the project | Generated tables plus fixed kernel C |
| Measurement of IOC buffers | MC-support updated by the OS tool | Varies | None |

**Related**
- In depth: [The generated kernel and its headers](../../09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md) · [OS-Applications per core](../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)
- [RTE generator run](02_rte_generator_run.md) · [Trace instrumentation](05_trace_instrumentation.md)
- [From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)
- General: [RTA-OS topic](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
