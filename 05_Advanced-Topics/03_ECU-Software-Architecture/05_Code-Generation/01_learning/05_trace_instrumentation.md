---
id: ecu-code-generation-n-05-trace-instrumentation
title: "Trace instrumentation: VFB hooks and the timing tracer's generated configuration"
kind: flow
packages: [NeoOs, Rte, NeoConf, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "5.3.7, 5.11" }
    - { release: R19-11, document: SWS_ClassicPlatformARTI, section: "1" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_SwTrace", symbols: [T1_projGen.pl, T1_RtaOs.pm] }
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt", symbols: [neo_OsMeasmt_PostProcess.pl, neo_OsMeasmt_T1PostProcess.pl] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_SwTrace", symbols: [T1_UserCfg.inv, T1_OsCfg.inv, T1_Cfg_CAN.inv] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/swtrace", symbols: [T1_config.h, T1_bid.h] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/swtrace/T1_configGen.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_Hook.h" }
    - { package: logs, path: "_neolog/neobuild/module/corepost/swtrace/neo_OsMeasmt_PostProcess.log" }
status: reviewed
---

# Cornell Notes

## Topic: Trace instrumentation: VFB hooks and the timing tracer's generated configuration

### Cue Column
- Which two kinds of trace instrumentation does the build generate, and which one is active?
- Why is `Rte_Hook.h` 7 MB yet costs nothing at run time?
- Which build action generates the timing tracer's configuration, and from which three input files?
- What are the four outputs of that action, and which one never reaches the ECU?
- What is the build-id header for?
- How do the generated trace files get into the image: compile group, include path, libraries?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph RTEL["RTE"]
        R["generated RTE code"] -->|"hook call at each event"| HK["Rte_Hook.h"]
    end
    subgraph OSL["OS"]
        K["kernel"] -->|"task and ISR start/end"| CB["OS callbacks"]
    end
    HK --> TC["trace client"]
    CB --> TC
    TC --> BUF["trace buffer on target"]
    BUF -->|"read out by a PC tool"| PC["timing analysis"]
    classDef rte fill:#ffe4b3,stroke:#333
    classDef os fill:#e0e0e0,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class R,HK rte
    class K,CB os
    class TC,BUF,PC svc
```
*Two places to observe a running ECU: the RTE's hooks around every component interaction, and the OS's callbacks around every task and ISR. A trace client turns both into a buffer a PC tool can read.*

Tracing needs instrumentation in the code, and in a generated system the
instrumentation is generated too. The RTE standard defines **VFB tracing**: the generated
RTE calls a hook function at each interesting event (a runnable starts, a value is
written, a mode switches), and the hooks are declared in the VFB tracing header
`Rte_Hook.h` (SWS_RTE 5.3.7, 5.11). VFB tracing is switched on or off when the RTE is
generated; when it is off, no hook is called at all (5.11). The OS side has its own
hook and callback points around tasks and interrupts. AUTOSAR R19-11 also standardised a
run-time interface for debuggers and tracers, ARTI (SWS_ClassicPlatformARTI, chapter 1):
the OS and RTE generators also write an "ARTI file" describing their objects, and a tool
uses it to create the tracing hooks for a chosen trace channel. Timing tracers such as GLIWA T1
use these points, keep a ring buffer per core, and let a PC tool read the buffer.

#### 2. In the Reference Package

```mermaid
flowchart LR
    INV["NeoConf/NeoOs/neo_SwTrace<br/>T1_UserCfg.inv · T1_OsCfg.inv · T1_Cfg_CAN.inv"] --> PG
    SL["script list<br/>T1_projGen.pl · T1_RtaOs.pm · T1PostProcess.pl"] --> PG
    PG["corepost.swtrace<br/>neo_OsMeasmt_PostProcess.pl, 4 s"] --> H["includes/swtrace<br/>T1_config.h · T1_bid.h"]
    PG --> C["src_files/swtrace<br/>T1_configGen.c"]
    PG --> P["module/corepost/swtrace<br/>T1_project.t1p"]
    H --> CC["build.compile"]
    C --> CC
    LIB["6 prebuilt T1 libraries<br/>from NeoOs, per device and compiler"] --> LK["link"]
    CC --> LK
    P --> PCT["T1 PC tool"]
    classDef os fill:#e0e0e0,stroke:#333
    class INV,SL,PG,H,C,P,LIB os
```
*One short action produces the target-side configuration of the tracer and the matching project file for the PC tool.*

The reference package generates two kinds of instrumentation; only one is active.

##### 1. VFB trace hooks: generated, but empty
The RTE generator (note 02) writes `includes/rtegen/Rte_Hook.h`, about 7 MB with 11,148
macro definitions: start and return hook pairs for runnables, RTE API calls and lifecycle
events, for example `Rte_Runnable_<Comp>_<Runnable>_Start`. VFB tracing is left
at its default when the RTE configuration is generated (note 01 lists it among the
parameters the configuration generator fills with a default), and the header guards every
hook with a trace switch that defaults to 0. So every hook expands to an empty statement.
The generated task bodies still contain the calls, framed around each runnable
([Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)),
which is why the header is so large and why switching tracing on later would not change a
single task body.

##### 2. The timing tracer: `corepost.swtrace`
The active instrumentation is the GLIWA T1 timing tracer, integrated through the packages
`NeoOs/neo_SwTrace` (the target integration) and `NeoOs/neo_OsMeasmt` (the OS callbacks and
the post-process). Its configuration is generated in the build action `corepost.swtrace`,
which took 4 s, right after the OS generator.

The action calls `NeoOs/neo_OsMeasmt/neo_OsMeasmt_PostProcess.pl` with an options file
that names two lists:

- a **script list**, `_neogen/neobuild/filegroup/src_lists/swtrace_script_files.lst`:
  `neo_OsMeasmt_T1PostProcess.pl`, the project generator `NeoOs/neo_SwTrace/T1_projGen.pl`
  and its OS adapter module `T1_RtaOs.pm` (for RTA-OS);
- an **inventory list**, `swtrace_inv_files.lst`: three hand-maintained files in
  `NeoConf/NeoOs/neo_SwTrace`: user settings (`T1_UserCfg.inv`), OS settings (`T1_OsCfg.inv`)
  and the communication settings for the CAN link to the PC tool (`T1_Cfg_CAN.inv`).

| Output | Size | Content (own words) | Consumer |
|---|---|---|---|
| `includes/swtrace/T1_config.h` | 44 KB | Sizing per core: 6 cores, a trace buffer of 1,000 entries per core, stopwatch counts, timer properties, and about 150 `T1_OS_…` macros tied to the OS objects (exact role to verify) | Tracer code and OS callbacks |
| `includes/swtrace/T1_bid.h` | 2 KB | A build id that changes with every build | Tracer code; compared by the PC tool |
| `src_files/swtrace/T1_configGen.c` | 159 KB | Per-core data: trace buffer, task data and stack, stopwatch configuration, result and name buffers (six of each) | Compile, NeoOs group |
| `module/corepost/swtrace/T1_project.t1p` | 0.9 MB | The PC tool's project: names, ids and the build id; also records where the ELF will be for symbol look-up | Only the PC tool |

The post-process log, `_neolog/neobuild/module/corepost/swtrace/neo_OsMeasmt_PostProcess.log`,
only lists the generated files; the actual steps ("patching build id header", "reading and
writing the T1 project file") are printed into `build.log`.

##### How it reaches the image
- `T1_configGen.c` is one of the 23 entries of the NeoOs compile group
  (`_neogen/neobuild/filegroup/compiler/src_lists/_neoos_c_compilegroup.lst`), the only file from
  `_neogen` in that group (four others are configuration output from `_neoout`).
- `includes/swtrace` is the last folder of the include path.
- The tracer's core is not compiled at all: six prebuilt archives (`libt1base.a`,
  `libt1cont.a`, `libt1delay.a`, `libt1flex.a`, `libt1mod.a`, `libt1scope.a`) from
  a device- and compiler-specific folder `NeoOs/neo_SwTrace<Device>` are in the project's link library list.

> [!TIP]
> When the PC tool refuses to connect or shows nonsense names, compare the build id in
> `T1_bid.h` of the flashed build with the one in the `.t1p` you opened: a project file from
> another build is the most common cause (to verify against the tool's manual).

#### 3. Worked Example
**Adding a stopwatch around a function.** A developer wants the run time of one function
on core 2.

1. The function is bracketed with the tracer's stopwatch start and stop macros (from the
   tracer's interface header in `NeoConf/NeoOs/neo_SwTrace`).
2. The number of user stopwatches per core is a setting of the inventory files (most likely
   `T1_UserCfg.inv`, to verify); if all are used, it is raised there, not in a generated file.
3. The next build's `corepost.swtrace` writes the new count into `T1_config.h`, sizes the
   stopwatch arrays in `T1_configGen.c`, gives the stopwatch a name in `T1_project.t1p`, and
   writes a new build id.
4. Compile and link pick up both files; the PC tool, opened with the new project file,
   shows the stopwatch by name.

The sequence shows the pattern of the whole topic: edit the inventory, let the generator
write C, never edit `_neogen`.

#### 4. Elsewhere

| Aspect | Reference package | Other common choices |
|---|---|---|
| RTE-level tracing | VFB hooks generated, all empty | VFB hooks mapped to a tracer, often only during integration |
| OS-level tracing | OS callbacks feed GLIWA T1 | Vector TA Tool Suite, Percepio Tracealyzer, Lauterbach hardware trace |
| Configuration | `.inv` files → generated header, C file and project file | Tool-specific configuration, increasingly ARTI-based |
| Open tooling | — | SEGGER SystemView, or ARTI hooks writing a ring buffer read over XCP (to verify maturity) |

Hardware trace (an on-chip trace port) needs no code instrumentation at all, but needs the
debug hardware and bandwidth; software tracers like T1 run in the field.

**Related**
- [Runtime and stack measurement](../../09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md) — what the OS callbacks feed
- [OS generation](04_os_generation.md) · [RTE generator run](02_rte_generator_run.md)
- [NeoOs atlas page](../../18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)
- General: [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
