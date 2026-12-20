---
id: ecu-os-and-scheduling-n-04-task-naming-core-partition-raster
title: "Task naming: core, partition, raster"
kind: concept
packages: [EbOs, Conf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6, 7.9" }
  code:
    - { package: Conf, path: "Conf/EbOs/Os/Os_EcucValues.arxml", symbols: [OsTask, OsIsr, OsApplication] }
    - { package: Conf, path: "Conf/EbOs/rba_OsArSchedExtn/rba_OsArSchedExtn_EcucValues.arxml", symbols: [rba_OsArSchedExtn_OsTaskMapping] }
status: reviewed
---

# Cornell Notes

## Topic: Task naming: core, partition, raster

### Cue Column
- What do the three characters after `OS_` in `OS_1Q1_2ms_Task` mean?
- Which partition letters exist, and how many tasks carry each?
- Which tasks break the pattern, and why do they have no core prefix?
- How are ISRs, OS-Applications, partitions and RTE resources named?
- What is a "virtual task" in the scheduling extension, and how does a real task point to one?
- How can a name alone tell you priority, core and OS-Application?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    N["OS_1Q1_2ms_Task"] --> P1["OS_ : OS object prefix"]
    N --> C["1 : core id"]
    N --> Q["Q : partition, QM"]
    N --> I["1 : instance number"]
    N --> R["2ms : raster or role"]
    N --> S["_Task : object kind"]
    C --> APP["OsApp_1_Q_1"]
    Q --> APP
    I --> APP
    classDef os fill:#e0e0e0,stroke:#333
    class N,P1,C,Q,I,R,S,APP os
```
*The middle three characters are the owning OS-Application in short form: core, partition, instance.*

AUTOSAR does not prescribe names. It only requires that every task and ISR belongs to
exactly one OS-Application (SWS_OS 7.6) and that every OS-Application is bound to one
core (SWS_OS 7.9). With 97 tasks and 80 ISRs on six cores, a naming convention that
encodes this binding is the cheapest documentation there is: a trace, a map file or a
crash log shows the name, and the reader knows the core and the protection domain at
once. Naming is part of the general multicore partitioning topic
([AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)).

#### 2. In the Reference Package

##### The pattern
`OS_<core><partition><instance>_<raster or role>_Task`

- **core**: 0 to 5, the AUTOSAR core id (`EcucCoreId`).
- **partition**: `Q` (QM, no safety integrity), `C` and `A` (safety partitions). `C` is
  ASIL C: a comment in the memory-mapping rules
  (`Conf/OSPCust/customerarmemmappragmaconfig_ghs.xpt`) pairs "ASIL C" with
  `OsApp_x_C_1`. `A` partitions also get the safety memory sections, but no file states
  their level (`A` = ASIL A is likely, to verify).
- **instance**: always `1` in this project; it leaves room for a second OS-Application of
  the same kind on one core.
- **raster or role**: a period (`1ms`, `2ms`, `2x5ms` for 2.5 ms, `5ms`, `10ms`, `20ms`,
  `50ms`, `100ms`, `200ms`, `1000ms`) or a role (`Ini`, `IniEnd`, `ReIni`, `IniDrv`,
  `Bg`, `Shutdown`, `Infra_10ms`, `CalWup_<raster>`, `Mo` for monitoring, `OI`).

83 of the 97 tasks follow the pattern. By partition: 62 `Q`, 17 `C`, 4 `A`. By core:
30 on core 0, 13 on core 1, 14 each on cores 2 and 5, 6 each on cores 3 and 4. Counting
all 97 tasks by the core of their owner gives 39, 14, 17, 6, 6 and 15. Core 0 is
crowded because it hosts the slow application rasters, the engine-synchronous tasks
and the safety monitoring.

##### Companion names
| Object | Pattern | Example |
|--------|---------|---------|
| OS-Application | `OsApp_<core>_<partition>_<instance>` | `OsApp_4_A_1` |
| ECU partition | `EcucPartition_<OsApplication>` | `EcucPartition_OsApp_4_A_1` |
| RTE resource | `RTE_RESOURCE_OS_APP_<OsApplication>` | `RTE_RESOURCE_OS_APP_OsApp_0_C_1` |
| ISR | `OS_<core><partition>1_<source>_ISR` | `OS_2Q1_Flxr0_ISR` (FlexRay, core 2) |
| Trap handler (category 1) | `b_<kind>_handler<core>` or `b_T1_<kind>Handler_<core>` | `b_svc_handler3` |
| Raster counter | `rba_OsArSchedExtn_Cntr<task or ISR>` | `rba_OsArSchedExtn_CntrOS_1Q1_1ms_Task` |
| Task body file | `<task>.c` in `rtegen` | `OS_1Q1_1ms_Task.c` |

53 of the 80 ISRs follow the `OS_<core><partition>1_` pattern; 24 are the per-core trap
handlers and three are older names without a core prefix
(`OS_ESC_SyncPreSwActv_Task_ISR`, `OS_rba_OsShell_SystemTimer_ISR`,
`OS_rba_OsShell_AlarmTimer_ISR`).

##### Tasks outside the pattern
Fourteen tasks have functional names only: the engine-synchronous family
(`OS_SyncFirst_Task`, `OS_SyncIni_Task`, `OS_SyncPre_Task`, `OS_SyncS0_Task`,
`OS_SyncS1_Task`, `OS_EpmNoSync_Task`), diagnostic-event tasks (`OS_DSM_Clear_Task`,
`OS_DSM_Reini_Task`), three FlexRay synchronisation jobs (`OS_FrSyncnJob1_Task` …), the
rail-pressure ADC sync task, the mode-manager re-init task `OS_ReIniModeM_Task` and an
event task `OS_Event_Task_SFD`. They all exist once in the system, so a core prefix
would add nothing — but you must look up their owner (most are in `OsApp_0_Q_1`; the
FlexRay jobs in `OsApp_2_Q_1`, `OS_ReIniModeM_Task` in `OsApp_1_Q_1`,
`OS_Event_Task_SFD` in `OsApp_5_Q_1`).

> [!TIP]
> The name does **not** contain the priority. Each raster has a fixed priority, with two
> exceptions: 1 ms → 13 (core 1) or 14 (`OS_0C1_1ms_Task`, `OS_5Q1_1ms_Task`),
> 2 ms → 10 or 12 (`OS_0C1_2ms_Task`); 5 ms → 9, 10 ms → 8, 20 ms → 5, 50 ms → 4,
> 100 ms → 3, 200 ms → 2, 1000 ms → 1, background and init → 0, shutdown → 20 to 22.

##### Virtual tasks: the name behind the name
The scheduling extension's own values (`Conf/EbOs/rba_OsArSchedExtn/rba_OsArSchedExtn_EcucValues.arxml`)
map each of the 97 real tasks to a **virtual task** with a core-free name:
`OS_1Q1_1ms_Task` → `OS_1ms_Task`, every `…_Infra_10ms_Task` → `OS_10ms_Task`, six of
the seven background tasks → `OS_Bg_Task` (core 5's → `OS_Bg_Task_SIA`), the six per-core
shutdown tasks and `OS_0Q1_Shutdown_Seq_Task` → `OS_Shutdown_Task` (the shutdown 10 ms
task → `OS_10ms_Task`). Virtual task settings then give the generic properties once —
event type, cycle and the measurement raster used for calibration-tool display. The
generic ones (33, for example `OS_10ms_Task`) ship with the extension in
`EbOs/rba_OsArSchedExtn/rba_OsArSchedExtn_Prot_EcucValues.arxml`; the project file adds
or overrides 20 (for example `OS_2x5ms_Task` with a cycle of 2.5 and event type `T` for
timing event). The project file also holds the 97 mappings and 22 chain definitions. This is how one rule ("10 ms tasks are timing-event
tasks with a 10 ms measurement raster") covers 20-odd real tasks on six cores.

#### 3. Worked Example
Decode `OS_0C1_CalWup_100ms_Task`:

| Part | Meaning |
|------|---------|
| `0` | Core 0 |
| `C` | Safety partition C |
| `1` | First instance → owner `OsApp_0_C_1` |
| `CalWup_100ms` | 100 ms raster of the calibration wake-up mode (note 13) |

Cross-check: the task has priority 3, the 100 ms priority; its virtual task is
`OS_100ms_Task`; its body is `rtegen/OS_0C1_CalWup_100ms_Task.c`; the OS measurement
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
