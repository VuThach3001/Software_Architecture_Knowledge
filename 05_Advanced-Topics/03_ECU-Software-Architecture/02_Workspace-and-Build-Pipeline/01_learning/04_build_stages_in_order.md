---
id: ecu-workspace-and-build-pipeline-n-04-build-stages-in-order
title: Build stages in order
kind: flow
packages: [Rte, NeoOs, NeoConf, NeoBswLib, logs, generated_intermediates, binaries]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.7, 2.7.8" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2.1" }
  code:
    - { package: logs, path: "_neolog/neofw/build_configuration_report.txt" }
    - { package: logs, path: "_neolog/neofw/buildgraph_neobam.gml" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay" }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
status: reviewed
---

# Cornell Notes

## Topic: Build stages in order

### Cue Column
- How many actions does the software build run, and how are they grouped into stages?
- What do the two kinds of edges in the build graph mean?
- Which actions of the data stage run at the same time, and how can you tell from the logs?
- Which single action decides when `corepost` may start?
- Which actions take no time at all, and why are they still in the list?
- What are the "special targets", and when would you run one?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    RTE["generate RTE"] --> OS["generate OS"]
    RTE --> C["compile"]
    OS --> C
    DATA["generate data code"] --> C
    C --> L["link"]
    L --> A2L["A2L addresses"]
    L --> HEX["hex"]
    A2L -.->|"order only"| HEX
```
*A build as a graph: solid arrows carry data (the target reads what the source wrote), the dashed arrow only fixes an order. Anything not connected may run in parallel.*

Every build is a directed acyclic graph of actions. AUTOSAR's build action manifest makes
this explicit: each action lists the data it reads, creates and modifies, and may name
predecessors (TPS_GenericStructureTemplate 10.2.1). From the data alone a scheduler can
derive a valid order — generators before the compiler, the compiler before the linker,
the linker before everything that needs final addresses (TR_Methodology 2.7.7, 2.7.8).
Two practical consequences follow. First, the *critical path* — the longest chain of
dependent actions — fixes the minimum wall-clock time; speeding up an action off that
path gains nothing. Second, a log written action by action can look sequential even
when actions overlap, so timings must be read with their start times. The compile and
link steps themselves are covered in
[Compilers / GCC](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md).

#### 2. In the Reference Package

![The build of the reference package, stage by stage: phase 1, then nine software-build stages lighting up in order, with a to-scale timeline below](assets/04_build_stages_in_order-pipeline.svg)

*Animated: the boxes light up in build order and the timeline segment of the same step
lights up with them. As a still picture: the timeline of the invented demo build shows that phase 1, the data stage
and the compile take most of the time.*

##### 47 actions in nine stages
`_neolog/neofw/build_configuration_report.txt` lists the software build's 47 **main actions**
in order and groups them into 16 **action clusters**, some of them nested (`build` holds
`build.config`, `build.preprocess`, `build.compile` and `build.link`; `rtegen` holds
`rtegen.conf` and `rtegen.codegen`; `hexmod` spans `exectarget` and `writeback`). Twelve
of them split the list without overlap: `configure`, `coreproc`, `rtegen`, `data`,
`corepost`, `build.config`, `build.preprocess`, `build.compile`, `build.link`, `asap2`,
`exectarget`, `writeback`. The nine stages of
[note 01](01_from_sources_to_a_flashable_image.md) merge a few small clusters. An
action's name is `<cluster>.<action>`; its log block in `build.log` starts with
`Execute action:` and ends with its time.

<details>
<summary>All 47 actions</summary>

| Stage | Actions |
|-------|----------------|
| configure, coreproc | `configure.configure` (version check), `configure.projectinfo`, `coreproc.coreproc`, `coreproc.process_core_headerfiles`, `coreproc.process_core_invfiles`, `coreproc.mdx2msr` |
| rtegen | `rtegen.conf.gfaeos`, `rtegen.conf.condc`, `rtegen.conf.neortecfggen` (RTE configuration), `rtegen.conf.rips`, `rtegen.codegen.rtegen` (RTE generator), `rtegen.codegen.armemmap` (MemMap headers) |
| data | `data.eos` (loads all descriptions), `data.msrdatavalidate`, `data.data`, `data.neoparvalospgen`, `data.msra2lgen` (A2L parts) |
| corepost | `corepost.dsmplausibility`, `corepost.rtaos` (OS kernel), `corepost.swtrace` (trace project and build-id header) |
| compile | `build.config.header_default`, five `build.preprocess.*` actions, `build.compile.assemble`, `.precompile`, `.compile`, `.postcompile`, `.libgen` (archives), `.neosafe_compile_compare` (optional comparison of objects) |
| link | `build.link.linkerpreproc` (linker file), `.linker.relocatable`, `.linker.vared` (`gvared` redirects references to message copies), `.linker.absolute`, `.hexgen` |
| asap2 | `asap2.ara2lgen`, `asap2.adc.greenhills` (addresses from the ELF), `asap2.a2lmerge`, `asap2.a2lext1`, `asap2.a2lext2` |
| exectarget | `exectarget.icecdp` (calibration data patch), `exectarget.hexmod` (hex merge and checksums), and the hooks preparation (collects what a bypass-hook tool needs) |
| writeback | `writeback.write_results_initializer`, `writeback.write_build_results` |

</details>

Every action stays in the list, also when a project does not need its work, so the order is
the same for every project. Build parameters control what an action does.

##### The build graph
`_neolog/neofw/buildgraph_neobam.gml` is the framework's graph export: 58 nodes (the 47 main
actions and 11 **special targets**) and 341 edges, 48 dashed and 293 solid. All main actions but one have a dashed edge from the
action before them in the list (`build.link.linkerpreproc` gets its dashed edge from
`build.compile.libgen` instead); solid edges connect
an action to earlier actions it takes files from — `corepost.rtaos` from
`rtegen.codegen.rtegen` and `data.data`, `asap2.a2lmerge` from both linker runs. My
reading: dashed = sequence, solid = data dependency (to verify in the framework
documentation).

```mermaid
flowchart LR
    AM["rtegen.codegen.armemmap"] -.-> EOS["data.eos"]
    EOS -.-> MV["data.msrdatavalidate"]
    MV -.-> DD["data.data"]
    DD -.-> PV["data.neoparvalospgen"]
    PV -.-> A2["data.msra2lgen"]
    EOS --> A2
    A2 -.-> DP["corepost.dsmplausibility"]
    MV --> DP
    DP -.-> OS["corepost.rtaos"]
    DD --> OS
    RG["rtegen.codegen.rtegen"] --> OS
```
*An excerpt of the graph around the data stage, edges as drawn in the export: dashed = list order, solid = takes data from.*

##### What really runs in parallel
The performance log gives each action's start time, and they show what `build.log`
hides: after `data.eos`, the other four data actions start close to each
other and overlap. The diagram and all times below belong to the invented demo build of
[note 01](01_from_sources_to_a_flashable_image.md).

```mermaid
gantt
    title Data stage of the demo build (invented times)
    dateFormat HH:mm:ss
    axisFormat %H:%M
    data.eos            :e, 10:05:00, 10:07:00
    data.msrdatavalidate :crit, v, 10:07:00, 10:17:00
    data.data           :d, 10:07:00, 10:13:00
    data.neoparvalospgen   :p, 10:07:00, 10:08:00
    data.msra2lgen      :a, 10:08:00, 10:15:00
    corepost starts     :milestone, c, 10:17:00, 0m
```
*The red bar is the critical one: `corepost` starts the second `data.msrdatavalidate` ends — the action it has a solid edge from — not when the dashed predecessor `data.msra2lgen` ends.*

So the data stage's actions add up to 2 + 10 + 6 + 1 + 7 = 26 minutes but fill 12 minutes of wall clock,
and the whole demo build's 54 minutes of action time fit into 40 minutes. Outside the
data stage the start times follow each other without overlap. Why only this cluster runs
in parallel is not visible in the logs (to verify).

> [!WARNING]
> The `Time taken` lines in `build.log` are printed when an action **ends**, and an
> action's whole output appears as one block. Adding them up overstates the build time;
> use `_neolog/neobuild/performanceLog.txt` for real timings.

##### Special targets
Eleven actions are not run by a normal build but can be started on their own, for
example `build.c_to_o` and `build.c_to_temps` (compile one file, or keep its preprocessed
and assembly output), `build.check_duplicate_symbols`, `build.check_debug_info`,
`build.gen_no_debug_info`, an action that writes A2L and hex for a hook tool, and
`postproc.archive_cleanup`. They are
the build's tools for investigating a single file or a single deliverable (own reading of
the names, to verify).

#### 3. Worked Example
**Where would a faster action pay off?** Suppose two improvements are on offer: make
`data.data` four minutes faster, or make `data.msrdatavalidate` four minutes faster. The times are those of the demo build.

- `data.data` (6 min) runs alongside `data.msrdatavalidate` (10 min) and nothing waits
  for it alone: `corepost` waits for the validation. Gain: about **0 minutes**.
- `data.msrdatavalidate` is on the critical path: `corepost.dsmplausibility` starts the
  moment it ends. Four minutes faster would move it from 10:17 to 10:13 —
  the end of `data.data`, and still before `data.msra2lgen` ends (10:15).
  Whether `corepost` would then wait for `data.msra2lgen` depends on how the framework
  treats dashed edges; at worst it starts at 10:15. Gain: **2 to 4 minutes**.

Likewise the compile
is on the critical path: every following stage needs its objects.

#### 4. Elsewhere
| | Reference package | Make / Ninja / CMake |
|---|---|---|
| Graph source | Build-action manifests, framework action list | Rules and their inputs/outputs |
| Order edges | Dashed (list order) + solid (data) | Only data dependencies (plus order-only prerequisites in Ninja) |
| Parallelism | Inside the data cluster; the compile with several threads | Any independent edge, `-j N` |
| Timings | `performanceLog.txt` | `ninja -d stats`, `.ninja_log`, CMake `--profiling-output` |

In an open toolchain the same picture can be drawn with `ninja -t graph | dot -Tsvg`; the
first question to ask of it is always *which chain is the longest?*

**Related**
- [From sources to a flashable image](01_from_sources_to_a_flashable_image.md) · [Two-phase build](03_two_phase_build.md) · [Build logs and failure triage](05_build_logs_and_failure_triage.md)
- [Compiler and Linker](../../06_Compiler-and-Linker/README.md) · [Post-Build](../../07_Post-Build/README.md)
- General: [Make / CMake](../../../../02_Software/05_Build-System/02_Make-CMake/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
