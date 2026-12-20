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
lights up with them. As a still picture: the timeline shows that phase 1, the data stage
and the compile take almost all of the time.*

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
<summary>All 47 actions with their times in one full build</summary>

| Stage | Actions (time) |
|-------|----------------|
| configure, coreproc | `configure.configure` (1 s, version check), `configure.projectinfo` (1 s), `coreproc.coreproc` (2 s), `coreproc.process_core_headerfiles` (13 s), `coreproc.process_core_invfiles` (1 s), `coreproc.mdx2msr` (0 s) |
| rtegen | `rtegen.conf.gfaeos` (0 s), `rtegen.conf.condc` (0 s), `rtegen.conf.neortecfggen` (4 min 11 s, RTE configuration), `rtegen.conf.rips` (0 s), `rtegen.codegen.rtegen` (49 s, RTE generator), `rtegen.codegen.armemmap` (1 min 34 s, MemMap headers) |
| data | `data.eos` (2 min 27 s, loads all descriptions), `data.msrdatavalidate` (15 min 1 s), `data.data` (9 min 9 s), `data.neoparvalospgen` (17 s), `data.msra2lgen` (11 min 21 s, A2L parts) |
| corepost | `corepost.dsmplausibility` (1 s), `corepost.rtaos` (1 min 22 s, OS kernel), `corepost.swtrace` (4 s, trace project and build-id header) |
| compile | `build.config.header_default` (57 s), five `build.preprocess.*` actions (0 s each), `build.compile.assemble` (1 s), `.precompile` (1 s), `.compile` (18 min 41 s), `.postcompile` (2 s), `.libgen` (5 s, archives), `.neosafe_compile_compare` (0 s) |
| link | `build.link.linkerpreproc` (15 s, linker file), `.linker.relocatable` (31 s), `.linker.vared` (5 s, `gvared` redirects references to message copies), `.linker.absolute` (22 s), `.hexgen` (6 s) |
| asap2 | `asap2.ara2lgen` (21 s), `asap2.adc.greenhills` (13 s, addresses from the ELF), `asap2.a2lmerge` (1 min 4 s), `asap2.a2lext1` (18 s), `asap2.a2lext2` (20 s) |
| exectarget | `exectarget.icecdp` (57 s, calibration data patch), `exectarget.hexmod` (10 s, hex merge and checksums), `exectarget.ehooks` (5 min 46 s, bypass-hook preparation) |
| writeback | `writeback.write_results_initializer` (0 s), `writeback.write_build_results` (34 s) |

</details>

Eleven actions take no measurable time, but they stay in the list, so the order is the
same for every project. Three of them say in `build.log` why they do nothing:
`rtegen.conf.gfaeos` (the global parameter `ENABLE_MM_DATA_CONSISTENCY` is `n`),
`rtegen.conf.rips` (`ENABLE_MM_SCHEDULING` is not set) and
`build.compile.neosafe_compile_compare` (its source list is empty). The other eight
log only the folders they create (why they have nothing to do is to verify).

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
hides: after `data.eos`, the other four data actions start within 20 seconds of each
other and overlap.

```mermaid
gantt
    title Data stage, start and end times from the performance log
    dateFormat HH:mm:ss
    axisFormat %H:%M
    data.eos            :e, 14:18:03, 14:20:30
    data.msrdatavalidate :crit, v, 14:20:31, 14:35:32
    data.data           :d, 14:20:32, 14:29:41
    data.neoparvalospgen   :p, 14:20:34, 14:20:51
    data.msra2lgen      :a, 14:20:51, 14:32:12
    corepost starts     :milestone, c, 14:35:32, 0m
```
*The red bar is the critical one: `corepost` starts the second `data.msrdatavalidate` ends — the action it has a solid edge from — not when the dashed predecessor `data.msra2lgen` ends.*

So the data stage's actions add up to 38 minutes but fill 17.5 minutes of wall clock,
and the whole software build's 77 minutes of action time fit into 57 minutes. Outside the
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
`build.gen_no_debug_info`, `ehooks.gen_a2l_hex` and `postproc.archive_cleanup`. They are
the build's tools for investigating a single file or a single deliverable (own reading of
the names, to verify).

#### 3. Worked Example
**Where would a faster action pay off?** Suppose two improvements are on offer: make
`data.data` five minutes faster, or make `data.msrdatavalidate` five minutes faster.

- `data.data` (9 min) runs alongside `data.msrdatavalidate` (15 min) and nothing waits
  for it alone: `corepost` waits for the validation. Gain: about **0 minutes**.
- `data.msrdatavalidate` is on the critical path: `corepost.dsmplausibility` starts the
  moment it ends. Five minutes faster would move it from 14:35:32 to about 14:30:30 —
  just past `data.data` (14:29:41) and still before `data.msra2lgen` ends (14:32:12).
  Whether `corepost` would then wait for `data.msra2lgen` depends on how the framework
  treats dashed edges; at worst it starts at 14:32:12. Gain: **3 to 5 minutes**.

Likewise the compile (18 min 41 s for 6,551 units on 8 threads, about 5.8 units per second)
is on the critical path: every following stage needs its objects.

#### 4. Elsewhere
| | Reference package | Make / Ninja / CMake |
|---|---|---|
| Graph source | Build-action manifests, framework action list | Rules and their inputs/outputs |
| Order edges | Dashed (list order) + solid (data) | Only data dependencies (plus order-only prerequisites in Ninja) |
| Parallelism | Inside the data cluster; the compile with 8 threads | Any independent edge, `-j N` |
| Timings | `performanceLog.txt` | `ninja -d stats`, `.ninja_log`, CMake `--profiling-output` |

In an open toolchain the same picture can be drawn with `ninja -t graph | dot -Tsvg`; the
first question to ask of it is always *which chain is the longest?*

**Related**
- [From sources to a flashable image](01_from_sources_to_a_flashable_image.md) · [Two-phase build](03_two_phase_build.md) · [Build logs and failure triage](05_build_logs_and_failure_triage.md)
- [Compiler and Linker](../../06_Compiler-and-Linker/README.md) · [Post-Build](../../07_Post-Build/README.md)
- General: [Make / CMake](../../../../02_Software/05_Build-System/02_Make-CMake/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
