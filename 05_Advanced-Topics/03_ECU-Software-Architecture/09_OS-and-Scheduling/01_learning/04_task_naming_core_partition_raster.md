---
id: ecu-os-and-scheduling-n-04-task-naming-core-partition-raster
title: "Task naming: core, partition, raster"
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6, 7.9" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTask, OsIsr, OsApplication] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_EcucValues.arxml", symbols: [neo_OsArSchedExtn_OsTaskMapping] }
status: reviewed
---

# Cornell Notes

## Topic: Task naming: core, partition, raster

### Cue Column
- What do the parts `C1` and `Q1` in `NeoTask_C1_Q1_2ms` mean?
- Which partition letters exist, and how many tasks carry each?
- Which tasks break the pattern, and why do they have no core prefix?
- How are ISRs, OS-Applications, partitions and RTE resources named?
- What is a "virtual task" in the scheduling extension, and how does a real task point to one?
- How can a name alone tell you priority, core and OS-Application?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    N["NeoTask_C1_Q1_2ms"] --> P1["NeoTask_ : object kind"]
    N --> C["C1 : core id 1"]
    N --> Q["Q : partition, QM"]
    N --> I["1 : instance number"]
    N --> R["2ms : raster or role"]
    C --> APP["NeoApp_1_Q_1"]
    Q --> APP
    I --> APP
    classDef os fill:#e0e0e0,stroke:#333
    class N,P1,C,Q,I,R,APP os
```
*The parts `C1` and `Q1` are the owning OS-Application in short form: core, partition, instance.*

AUTOSAR does not prescribe names. It only requires that every task and ISR belongs to
exactly one OS-Application (SWS_OS 7.6) and that every OS-Application is bound to one
core (SWS_OS 7.9). With 97 tasks and 80 ISRs on six cores, a naming convention that
encodes this binding is the cheapest documentation there is: a trace, a map file or a
crash log shows the name, and the reader knows the core and the protection domain at
once. Naming is part of the general multicore partitioning topic
([AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)).

#### 2. In the Reference Package

##### The pattern
`NeoTask_C<core>_<partition><instance>_<raster or role>`

The names here are this knowledge base's neutral Neo names; the structure they carry (core,
partition, instance, raster or role) is the one the reference package's task names encode.

- **core**: 0 to 5, the AUTOSAR core id (`EcucCoreId`).
- **partition**: `Q` (QM, no safety integrity), `C` and `A` (safety partitions). `C` is
  ASIL C: a comment in the memory-mapping rules
  (`NeoConf/NeoOSPCust/customerarmemmappragmaconfig_ghs.xpt`) pairs "ASIL C" with
  `NeoApp_x_C_1`. `A` partitions also get the safety memory sections, but no file states
  their level (`A` = ASIL A is likely, to verify).
- **instance**: always `1` in this project; it leaves room for a second OS-Application of
  the same kind on one core.
- **raster or role**: a period (`1ms`, `2ms`, `2x5ms` for 2.5 ms, `5ms`, `10ms`, `20ms`,
  `50ms`, `100ms`, `200ms`, `1000ms`) or a role (`Ini`, `IniEnd`, `ReIni`, `IniDrv`,
  `Bg`, `Shutdown`, `Infra_10ms`, `CalWup_<raster>`, `NeoMo` for monitoring, `OI`).

83 of the 97 tasks follow the pattern. By partition: 62 `Q`, 17 `C`, 4 `A`. By core:
30 on core 0, 13 on core 1, 14 each on cores 2 and 5, 6 each on cores 3 and 4. Counting
all 97 tasks by the core of their owner gives 39, 14, 17, 6, 6 and 15. Core 0 is
crowded because it hosts the slow application rasters, the engine-synchronous tasks
and the safety monitoring.

##### Companion names
| Object | Pattern | Example |
|--------|---------|---------|
| OS-Application | `NeoApp_<core>_<partition>_<instance>` | `NeoApp_4_A_1` |
| ECU partition | `EcucPartition_<OsApplication>` | `EcucPartition_NeoApp_4_A_1` |
| RTE resource | `RTE_RESOURCE_OS_APP_<OsApplication>` | `RTE_RESOURCE_OS_APP_NeoApp_0_C_1` |
| ISR | `NeoIsr_C<core>_<partition>1_<source>` | `NeoIsr_C2_Q1_Flxr0` (FlexRay, core 2) |
| Trap handler (category 1) | `b_<kind>_handler<core>` or `b_T1_<kind>Handler_<core>` | `b_svc_handler3` |
| Raster counter | `neo_OsArSchedExtn_Cntr<task or ISR>` | `neo_OsArSchedExtn_CntrNeoTask_C1_Q1_1ms` |
| Task body file | `<task>.c` in `rtegen` | `NeoTask_C1_Q1_1ms.c` |

53 of the 80 ISRs follow the `NeoIsr_C<core>_<partition>1_` pattern; 24 are the per-core trap
handlers and three are older names without a core prefix
(`NeoIsr_NeoESC_SyncPreSwActv`, `NeoIsr_neo_OsShell_SystemTimer`,
`NeoIsr_neo_OsShell_AlarmTimer`).

##### Tasks outside the pattern
Fourteen tasks have functional names only: the engine-synchronous family
(`NeoTask_SyncFirst`, `NeoTask_SyncIni`, `NeoTask_SyncPre`, `NeoTask_SyncS0`,
`NeoTask_SyncS1`, `NeoTask_NeoEpmNoSync`), diagnostic-event tasks (`NeoTask_DSM_Clear`,
`NeoTask_DSM_Reini`), three FlexRay synchronisation jobs (`NeoTask_FrSyncnJob1` …), the
rail-pressure ADC sync task, the mode-manager re-init task `NeoTask_ReIniModeM` and an
event task `NeoTask_Event_SFD`. They all exist once in the system, so a core prefix
would add nothing — but you must look up their owner (most are in `NeoApp_0_Q_1`; the
FlexRay jobs in `NeoApp_2_Q_1`, `NeoTask_ReIniModeM` in `NeoApp_1_Q_1`,
`NeoTask_Event_SFD` in `NeoApp_5_Q_1`).

> [!TIP]
> The name does **not** contain the priority. Each raster has a fixed priority, with two
> exceptions: 1 ms → 13 (core 1) or 14 (`NeoTask_C0_C1_1ms`, `NeoTask_C5_Q1_1ms`),
> 2 ms → 10 or 12 (`NeoTask_C0_C1_2ms`); 5 ms → 9, 10 ms → 8, 20 ms → 5, 50 ms → 4,
> 100 ms → 3, 200 ms → 2, 1000 ms → 1, background and init → 0, shutdown → 20 to 22.

##### Virtual tasks: the name behind the name
The scheduling extension's own values (`NeoConf/NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_EcucValues.arxml`)
map each of the 97 real tasks to a **virtual task** with a core-free name:
`NeoTask_C1_Q1_1ms` → `NeoTask_1ms`, every `…_Infra_10ms_Task` → `NeoTask_10ms`, six of
the seven background tasks → `NeoTask_Bg` (core 5's → `NeoTask_Bg_NeoSIA`), the six per-core
shutdown tasks and `NeoTask_C0_Q1_Shutdown_Seq` → `NeoTask_Shutdown` (the shutdown 10 ms
task → `NeoTask_10ms`). Virtual task settings then give the generic properties once —
event type, cycle and the measurement raster used for calibration-tool display. The
generic ones (33, for example `NeoTask_10ms`) ship with the extension in
`NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_Prot_EcucValues.arxml`; the project file adds
or overrides 20 (for example `NeoTask_2x5ms` with a cycle of 2.5 and event type `T` for
timing event). The project file also holds the 97 mappings and 22 chain definitions. This is how one rule ("10 ms tasks are timing-event
tasks with a 10 ms measurement raster") covers 20-odd real tasks on six cores.

#### 3. Worked Example
Decode `NeoTask_C0_C1_CalWup_100ms`:

| Part | Meaning |
|------|---------|
| `0` | Core 0 |
| `C` | Safety partition C |
| `1` | First instance → owner `NeoApp_0_C_1` |
| `CalWup_100ms` | 100 ms raster of the calibration wake-up mode (note 13) |

Cross-check: the task has priority 3, the 100 ms priority; its virtual task is
`NeoTask_100ms`; its body is `rtegen/NeoTask_C0_C1_CalWup_100ms.c`; the OS measurement
report lists it on core 0.

#### 4. Elsewhere
| Convention | Encodes | Trade-off |
|------------|---------|-----------|
| Reference package | core, partition, instance, raster | Long names, but self-describing in traces |
| Plain AUTOSAR examples (`Task_10ms`) | raster only | Ambiguous on multicore |
| Numeric ids (`T17`) | nothing | Needs a lookup table for every debug session |

An open platform can keep the same pattern and generate it, so the owner and core are
never typed by hand.

**Related**
- [05 OS applications per core](05_os_applications_per_core.md) · [07 Processes and rasters](07_processes_and_rasters.md) · [13 Init, shutdown and special tasks](13_init_shutdown_and_special_tasks.md)
- [Multicore and variants](../../14_Multicore-and-Variants/README.md) — core allocation and partitions
- General: [AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
