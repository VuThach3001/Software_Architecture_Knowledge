---
id: ecu-code-generation-n-01-rte-configuration-generation
title: "RTE configuration generation: from the schedule export to RTE values"
kind: flow
packages: [Rte, NeoOs, generated_intermediates, configuration_output, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3, 3.3, 4.2.2.6" }
    - { release: R19-11, document: TR_Methodology, section: "2.5.6, 2.7.4" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen", symbols: [NeoRteCfgGen_Rte_EcucValues.arxml, NeoRteCfgGen_Ecu_Extract.arxml, neortecfggen_rteopts.txt] }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/neortecfggen/neortecfggen.log" }
    - { package: logs, path: "build.log", symbols: [rtegen.conf.neortecfggen] }
status: reviewed
---

# Cornell Notes

## Topic: RTE configuration generation: from the schedule export to RTE values

### Cue Column
- Why does the reference package *generate* the RTE configuration instead of editing it by hand?
- Which two inputs does the RTE configuration generator combine?
- Name the five ARXML files it writes and say who reads each one.
- How many runnable-event-to-task mappings does the generated RTE configuration hold?
- What is the task recurrence file, and which tool option does it become?
- Which side job does this generator do that has nothing to do with the RTE values?
- Why is this the slowest action of the `rtegen` stage?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SYS["System description<br/>components mapped to ECUs"] --> EX["Generate ECU extract"]
    EX --> CFG["Configure the RTE<br/>instances, event-to-task mapping"]
    OS["OS configuration<br/>tasks, periods"] --> CFG
    CFG --> VAL[("RTE configuration values")]
    VAL --> GEN["RTE generator"]
    classDef rte fill:#ffe4b3,stroke:#333
    classDef os fill:#e0e0e0,stroke:#333
    class EX,CFG,VAL,GEN rte
    class OS os
```
*The standard flow: the ECU extract and the OS tasks meet in the RTE configuration; only then can the RTE be generated.*

AUTOSAR splits RTE work into a configuration step and a generation step. The ECU extract
is cut from the system description: it holds only the components mapped to this ECU,
with the composition hierarchy flattened into real instances (TR_Methodology 2.5.6,
SWS_RTE 3). Then an "RTE configuration editor" collects the component instances, their
runnables and RTE events, and maps every event onto an OS task (SWS_RTE 3.3 and 4.2.2.6;
TR_Methodology 2.7.4). The result is ordinary ECU configuration values for the `Rte` and
`EcuC` modules. The standard pictures this as an editor used by an integrator. The
general view of the RTE and its phases is the planned note
[RTE role and generation phases](../../../../02_Software/19_AUTOSAR/04_RTE/README.md).

#### 2. In the Reference Package

![The six generator actions of the build in order, each with its inputs, outputs and output folder, followed by the compile step that reads all output folders](assets/01_rte_configuration_generation-generators-before-compile.svg)

*Animated: the generator rows light up in build order, then the compile box. As a still
picture: six generators fill their output folders, and the compile reads the include
folders through one include path. This note is row 1; the rest of the topic follows the rows.*

In the reference package nobody edits the RTE configuration. With thousands of runnables
the mapping would be unmanageable by hand, and it already exists in another form: the
scheduling extension (`NeoOs/neo_OsArSchedExtn`, see
[OS and Scheduling](../../09_OS-and-Scheduling/README.md)) decides which process runs in
which task. The build action `rtegen.conf.neortecfggen` turns that decision into AUTOSAR
RTE values.

```mermaid
flowchart LR
    L["943 ARXML files<br/>SWCD, BSWMD, definitions, values"] --> G
    S["_neoout/neo_OsArSchedExtn_OsOverallConf.xml<br/>processes and runnables per task"] --> G
    G["neortecfggen 1.9.1<br/>build action rtegen.conf.neortecfggen"] --> X["ECU extract, flat view, flat map"]
    G --> R["Rte and EcuC partition values"]
    G --> T["task recurrence options"]
    G --> M["1,072 component MemMap headers"]
    X --> RG["RTE generator run, note 02"]
    R --> RG
    T --> RG
    M --> CC["compile"]
    classDef rte fill:#ffe4b3,stroke:#333
    classDef os fill:#e0e0e0,stroke:#333
    class G,X,R,T,M,RG rte
    class S os
```
*One generator, two kinds of input: the whole AUTOSAR model and the scheduling extension's
export. Everything it writes except the MemMap headers goes to the RTE generator.*

##### The run
The action logs into `build.log` and `_neolog/neobuild/module/rtegen/neortecfggen/neortecfggen.log`.
It starts because a global build switch for mixed-mode scheduling is on; with it off the
action would do nothing. The tool is an Eclipse-based Java application (version 1.9.1)
that reads its options from `_neogen/neobuild/module/rtegen/neortecfggen/neortecfggen.opt`. In the
recorded build it ran for 4 min 10 s, the longest action of the `rtegen` stage:

| Phase (from the log) | Time |
|---|---|
| Load the 943 files of `all_autosar_files.lst` into one model, merging split elements | about 2 min 20 s |
| Write the ECU extract, flat view and flat map | about 30 s |
| Map the scheduling export onto RTE elements | about 30 s |
| Write the RTE values, the task recurrence file, the partition values | about 40 s |
| Write the component MemMap headers | 2 s |

Loading the model dominates. The extract and the values are cheap once the model is in
memory, which is why the merged-element and proxy lists it writes to the log folder
(`NeoRteCfgGen_MergedElements.txt`, `NeoRteCfgGen_ProxyURIList.txt`) are the first place to
look when it gets slower.

##### What comes out
All files land in `_neogen/neobuild/module/rtegen/neortecfggen` unless noted.

| File | Size | Content (own words) | Read by |
|---|---|---|---|
| `NeoRteCfgGen_Ecu_Extract.arxml` | 1.3 MB | System mappings for this ECU: component prototype to ECU, component to implementation | RTE generator |
| `NeoRteCfgGen_FlatView_swcd.arxml` | 1.2 MB | The top-level composition flattened: one prototype per component instance | RTE generator |
| `NeoRteCfgGen_FlatMap.arxml` | < 1 KB | An empty flat map: only the named element, no entries. The log notes that the package already has a flat-map entry for the one component it would add | RTE generator |
| `NeoRteCfgGen_Rte_EcucValues.arxml` | 17 MB | The RTE configuration proper (counts below) | RTE generator |
| `NeoRteCfgGen_EcucPartition_EcucValues.arxml` | 1.2 MB | 12 EcuC partitions, one per OS-Application | RTE generator |
| `neortecfggen_rteopts.txt` | 1.5 KB | A `--task-recurrence` option giving the period of 56 tasks in seconds | RTE generator command line |
| `includes/neortecfggen/*_MemMap.h` | 1,072 files | Component memory-mapping headers | compile, see note 03 |

The 17 MB RTE values file is easy to summarise by counting its containers: 1,168
component instances, 5,040 RTE-event-to-task mappings, 57 BSW module instances, 205
BSW-event-to-task mappings and 22 task chains. The task chains link tasks that the OS
runs back to back, for example the calibration wake-up tasks of the six cores.

> [!NOTE]
> The values file is the place to answer "which task runs this runnable?" without
> reading generated C: search it for the runnable's event and read the mapped task and
> position.

##### What the log warns about
A clean build still prints 249 warnings and many info notes here. By code: 157 say a BSW
module instance "is already instantiated" (the same module is met several times), 26 trigger
ports are connected to nothing, 25 parameters have no default value (24 of them in the
partition container), 15 events refer to a component instance that does not exist or was
skipped, and 11 RTE generation parameters get the tool's default. Among the info notes, 90
component prototypes of the flat view have no configuration in the input (service
components such as `BswM`, `Dcm` and `Dem` among them). The default-value group matters: VFB tracing, measurement and
calibration support are left at their defaults here, which shapes what notes 02 and 05
find in the generated code.

#### 3. Worked Example
**Follow one runnable into a task.** Suppose a feature has a 10 ms process wrapped as the
runnable `MyFeat_Proc10ms` (an invented name).

1. The schedule specification puts it into the 10 ms task of core 2; the configuration
   process writes that into the scheduling export `_neoout/neo_OsArSchedExtn_OsOverallConf.xml`.
2. `neortecfggen` finds the component instance in the flat view and the runnable's timing
   event in its internal behaviour, and writes one `RteEventToTaskMapping` into
   `NeoRteCfgGen_Rte_EcucValues.arxml`: the event, the task, and the position in the task.
3. It also adds the task's period (0.01 s) to `neortecfggen_rteopts.txt`.
4. The RTE generator (note 02) reads both and writes the call into the task body
   `NeoTask_C2_Q1_10ms.c` (the body's layout is explained in
   [Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)).

If the runnable shows up in the wrong task, the order of checks is therefore: schedule
specification, scheduling export, RTE values, task body. Never the task body first.

#### 4. Elsewhere

| Aspect | Reference package | Typical commercial flow | Open-tool idea |
|---|---|---|---|
| ECU extract | Generated in every build from the system description | Generated once by the system tool, then edited | Script over the ARXML model |
| Event-to-task mapping | Derived from the schedule specification | Drawn in the RTE editor of the configuration tool | Python generator from a YAML schedule |
| Partitions | One per OS-Application, generated | Configured by hand in EcuC | Same table as the OS-Applications |
| Result | Plain `Rte` and `EcuC` values | Same | Same: the RTE generator does not care who wrote them |

The lesson carries over to any toolchain: keep one source of truth for scheduling and
generate the RTE configuration from it, so the OS, the RTE and the reports cannot drift
apart.

**Related**
- Next: [RTE generator run](02_rte_generator_run.md) · [Memory map header generation](03_memory_map_header_generation.md)
- [From schedule specification to configuration values](../../09_OS-and-Scheduling/01_learning/09_from_schedule_to_configuration_values.md) · [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md)
- [RTE and legacy processes](../../10_RTE-and-Legacy-Processes/README.md) (planned: ECU extract and flat map)
- General: [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
