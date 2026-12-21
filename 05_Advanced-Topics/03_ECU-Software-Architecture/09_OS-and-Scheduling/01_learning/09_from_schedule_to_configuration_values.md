---
id: ecu-os-and-scheduling-n-09-from-schedule-to-configuration-values
title: "From schedule specification to configuration values"
kind: flow
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6, 8.5.1" }
    - { release: R19-11, document: SWS_OS, section: "10.2.31" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_EcucValues.arxml", symbols: [OsTaskMapping, VirtualTaskSetting, OsTaskChain] }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
status: reviewed
---

# Cornell Notes

## Topic: From schedule specification to configuration values

### Cue Column
- Which tool turns the schedule text into AUTOSAR values?
- What does the scheduling extension read besides the schedule file?
- Which outputs go to the OS generator, and which to the RTE generator?
- Where do `OsTaskPeriod` values and RTE counters come from?
- What checks run before anything is generated?
- At which build stage does this happen?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    TS["schedule specification file"] --> CV["converter: text to ECUC values"]
    CV --> FWD["forwarded scheduling values: 100 task call lists"]
    OSV["OS values: tasks, priorities, tables"] --> EXT["scheduling extension: prepare, check, generate"]
    EXTV["extension values: task mapping, virtual tasks, chains"] --> EXT
    FWD --> EXT
    EXT --> OSX["OS export values"]
    EXT --> RTX["RTE export values + overall schedule file"]
    EXT --> CC["C sources: config, ISR wrappers, raster counters"]
    OSX --> OSG["OS generator: kernel"]
    RTX --> RTG["RTE generator: task bodies"]
    RTG --> TB["NeoTask_....c"]
    classDef os fill:#e0e0e0,stroke:#333
    classDef rte fill:#ffe4b3,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class TS,CV,FWD,EXT,EXTV,CC svc
    class OSV,OSX,OSG os
    class RTX,RTG,TB rte
```
*One schedule text, two consumers: the scheduling extension merges it with the OS values and hands an export to the OS generator and another to the RTE generator.*

AUTOSAR expects the order of runnables in a task in the RTE configuration
(`RteEventToTaskMapping`, SWS_RTE 4.2.2.6) and the RTE generator to build task bodies
from it (SWS_RTE 8.5.1). The reference package writes the order in its own text file
(note 08), so a tool chain must translate it into exactly those values. That chain is
the **scheduling extension**, `NeoOs/neo_OsArSchedExtn`.

#### 2. In the Reference Package

##### Step 1: text to ECUC values
A converter reads the schedule file and writes
`_neofwd/…_neoschedToEcucvalues_fwd.arxml`: 100 task call lists with 5,959 entries
(5,403 processes and 556 RTE events, each event with an instance parameter), 100
end-hook lists with 21 entries, 100 start-hook lists (all empty), 96 ISRs with 106 ISR
entities and the 8 BSW module instances. It runs in about five seconds and logs to `_neolog/NeoSchedToAutosar_Converter/`. The output is a
"forward" file: values for another module's container, not edited by hand.

##### Step 2: the extension's own configuration
`NeoConf/NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_EcucValues.arxml` adds what neither the
OS values nor the schedule file know:

| Container | Count | Purpose |
|-----------|-------|---------|
| `OsTaskMapping` | 97 | real task → virtual task (`NeoTask_C1_Q1_1ms` → `NeoTask_1ms`) |
| `VirtualTaskSetting` | 20 | cycle, measurement raster, event type, trigger source per virtual task (on top of 33 generic settings shipped with the extension, note 04) |
| `OsChainTask` | 22 | chain relations to emit as `ChainTask` |
| general parameters | — | mixed-mode scheduling, ISR counter, hook mode, raster counters, ASW disabling |

##### Step 3: prepare, check, generate
The extension's build description (`neo_OsArSchedExtn.neobam`) declares 19 actions. They
do not run as a block in this order: the configuration process interleaves them with
other modules' actions, ordered by data dependencies (`_neolog/neofw/project.log`).

| Action | Kind | Result |
|--------|------|--------|
| Prepare | forwarder | collects values from OS, RTE and the forward file |
| OsConfigCheck, NeoSchedCheck | validator | check tasks, events and ISRs of the schedule file against the OS values |
| OsConfigExport, EcucExport, RteConfigExport (each for AUTOSAR 4.5, 4.6 and 4.7) | exporter | the three export files |
| Generate | generator | C sources, report |
| Trigger_Generate / Trigger_Forward | generator / forwarder | trigger-source files for event-driven tasks |
| OsTaskPeriod_Forward | forwarder | `OsTaskPeriod` for the RTE |
| RasterCounter_Generate | generator | raster-counter C files |
| EcucProc | generator | binary post-processing input for the kernel step |

##### Step 4: the outputs
In `_neoout` the main files are:

| File | Size | Consumer |
|------|------|----------|
| `…_OsConfigExport_EcucValues.arxml` | 1.2 MB | OS generator (note 03) |
| `…_RteConfigExport_EcucValues.arxml` | 180 KB | RTE generator |
| `…_EcucConfigExport_EcucValues.arxml` | 66 KB | EcuC (cores, partitions) |
| `…_OsOverallConf.xml` | 1.1 MB | read as schedule input by the RTE configuration step, the data, A2L and `coreproc` steps |
| `…_Component_SWCD.arxml`, `…_Composition_SWCD.arxml` | 5.7 / 1.0 MB | RTE generator — one application component type per legacy component |
| `…_Cfg.c/.h`, `…_Isr_Cfg.c`, `…_RasterCnt_Cfg.c/.h` | small | compiled into the image |
| `…_Report.html`, `…_NeoSched_Reduced.txt` | 730 / 264 KB | people (note 15) |

The OS export is the one the kernel is built from, not the hand-written OS values. It
adds `OsTaskPeriod` (SWS_OS 10.2.31: information for the RTE, e.g. 0.001 s for 1 ms
tasks, 0.0025 s for the 2.5 ms task) and the extra RTE counters and alarms — which is
why the generated kernel has six counters while the OS values declare four.

> [!TIP]
> When the kernel and the OS values disagree, read the OS export in `_neoout` first: it is
> what the generator actually saw.

##### Legacy processes become components
To let the RTE generator call processes, the extension writes a generated software
component description in which processes appear as runnables with events. The RTE then
treats legacy and AUTOSAR calls the same way and keeps the order from the schedule file.
`_neoout/neo_OsArSchedExtn_Component_SWCD.arxml` contains 1,078 application component
types and 4,191 runnables. For example, the single type `NeoEGRClgLP_Mon` has three
runnables, one for each of its three processes.

##### When it runs, and what it typically finds
All of this happens in the configuration and generation stage of the build, before the
RTE generator and long before the kernel post-processing step (note 03). The order
matters: the RTE generator needs the RTE export and the overall schedule file, and the
kernel step needs the binary post-processing input written by `EcucProc`. A change in
the schedule file therefore re-runs the whole chain down to the kernel.

The report written in the same run (note 15) shows what the checks found. In this
build it lists 897 processes that are configured somewhere but not required by the
schedule, 27 events named in the schedule that no component defines, and 5 processes
that appear both as AUTOSAR runnables and as legacy processes. None of these stop the
build; they are warnings for the integrator to review (to verify which findings the
validators treat as errors).

#### 3. Worked Example
Follow `neo_Distab_T1ms_Proc`, a measurement process. It sits in the `TaskEndHook` of
`NeoTask_C1_Q1_1ms` in the schedule file. The converter writes it into that task's call
list. The extension then does two things: it describes it as a runnable
`RE_neo_Distab_T1ms_Proc` in the generated component description, and — because it is
an end-hook entry — it writes the C function `NeoTask_C1_Q1_1ms_TaskEndHook()` into its
`_Cfg.c`, calling the process followed by the raster-counter process of the task. The
RTE generator's task body `NeoTask_C1_Q1_1ms.c` simply calls that hook as its last step
before `TerminateTask()` (note 10). Body entries take the other path: they appear as
calls inside the RTE task body itself.

#### 4. Elsewhere
| Step | Reference package | Plain AUTOSAR tooling |
|------|-------------------|-----------------------|
| Order source | text file | RTE editor, ARXML mapping |
| Legacy code | generated components | hand-written wrapper runnables |
| OS input | export with added periods | OS values as edited |
| Consistency | validator actions | RTE generator contract phase |

**Related**
- [08 Schedule specification file](08_schedule_specification_file.md) · [10 Generated task bodies](10_generated_task_bodies.md) · [03 Generated kernel and headers](03_generated_kernel_and_headers.md)
- [Configuration process](../../03_Configuration-Process/README.md)
- General: [ECU configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
