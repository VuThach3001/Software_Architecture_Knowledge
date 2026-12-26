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
- What do the parts `CX` and `Q1` in `NeoTask_CX_Q1_2ms` mean?
- Which partition letters exist, and what does a partition group?
- Which tasks break the pattern, and why do they have no core prefix?
- How are ISRs, OS-Applications, partitions and RTE resources named?
- What is a "virtual task" in the scheduling extension, and how does a real task point to one?
- How can a name alone tell you priority, core and OS-Application?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    N["NeoTask_CX_Q1_2ms"] --> P1["NeoTask_ : object kind"]
    N --> C["CX : core X"]
    N --> Q["Q : partition"]
    N --> I["1 : instance number"]
    N --> R["2ms : raster or role"]
    C --> APP["NeoApp_X_Q_1"]
    Q --> APP
    I --> APP
    classDef os fill:#e0e0e0,stroke:#333
    class N,P1,C,Q,I,R,APP os
```
*The parts `CX` and `Q1` are the owning OS-Application in short form: core, partition, instance. The examples use the cores X, Y and Z of the invented training project; a real name has the core number there.*

AUTOSAR does not prescribe names. It only requires that every task and ISR belongs to
exactly one OS-Application (SWS_OS 7.6) and that every OS-Application is bound to one
core (SWS_OS 7.9). With many tasks and ISRs on six cores, a naming convention that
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
- **partition**: one letter, `Q`, `C` or `A`. It names the group of software that shares one
  OS-Application. In general, a project forms these groups so that software with different
  requirements can be kept apart, for example different safety levels, suppliers or restart needs.
- **instance**: `1` in all examples here; it leaves room for a second OS-Application of
  the same kind on one core.
- **raster or role**: a period (`1ms`, `2ms`, `2x5ms` for 2.5 ms, `5ms`, `10ms`, `20ms`,
  `50ms`, `100ms`, `200ms`, `1000ms`) or a role (`Ini`, `IniEnd`, `ReIni`, `IniDrv`,
  `Bg`, `Shutdown`, `Infra_10ms`, `CalWup_<raster>`, `OI`).

Because the names are regular, a script can count tasks per core or per partition. In the invented
training project of [note 02](02_os_configuration_values.md), 19 of the 21 tasks follow the pattern. The two
engine-synchronous tasks do not, so you must look up their owner. Counted by owner, core X
has 7 tasks, core Y has 10 and core Z has 4. Core Y has the most, because in this example it runs the slow rasters
and the engine-synchronous tasks.

##### Companion names
| Object | Pattern | Example |
|--------|---------|---------|
| OS-Application | `NeoApp_<core>_<partition>_<instance>` | `NeoApp_Z_A_1` |
| ECU partition | `EcucPartition_<OsApplication>` | `EcucPartition_NeoApp_Z_A_1` |
| RTE resource | `RTE_RESOURCE_OS_APP_<OsApplication>` | `RTE_RESOURCE_OS_APP_NeoApp_Y_C_1` |
| ISR | `NeoIsr_C<core>_<partition>1_<source>` | `NeoIsr_CZ_Q1_Can0` (invented: CAN, core Z) |
| Trap handler (category 1) | `b_<kind>_handler<core>` or `b_T1_<kind>Handler_<core>` | `b_svc_handler<core>` |
| Raster counter | `neo_OsArSchedExtn_Cntr<task or ISR>` | `neo_OsArSchedExtn_CntrNeoTask_CX_Q1_1ms` |
| Task body file | `<task>.c` in `rtegen` | `NeoTask_CX_Q1_1ms.c` |

Two groups of ISRs do not follow the ISR pattern: the per-core trap handlers, and a few older names
without a core prefix (`NeoIsr_NeoESC_SyncPreSwActv`, `NeoIsr_neo_OsShell_SystemTimer`,
`NeoIsr_neo_OsShell_AlarmTimer`).

##### Tasks outside the pattern
Some tasks have functional names only: the engine-synchronous family
(`NeoTask_SyncFirst`, `NeoTask_SyncIni`, `NeoTask_SyncPre`, `NeoTask_SyncS0`,
`NeoTask_SyncS1`, `NeoTask_NeoEpmNoSync`), diagnostic-event tasks (`NeoTask_DSM_Clear`,
`NeoTask_DSM_Reini`), FlexRay synchronisation jobs (`NeoTask_FrSyncnJob1` …),
the mode-manager re-init task `NeoTask_ReIniModeM` and an
event task for RTE mode switches, `NeoTask_Event_ModeSwitch`. They all exist once in the system, so a core prefix
would add nothing — but you must look up their owner in the OS values.

> [!TIP]
> The name does **not** contain the priority. A project usually gives each raster one priority, as in the
> training project: 1 ms → 10, 2 ms → 9, 5 ms → 7, 10 ms → 6 … 1000 ms → 1. But the same raster may have
> different priorities on two cores, so check the OS values.

##### Virtual tasks: the name behind the name
The scheduling extension's own values (`NeoConf/NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_EcucValues.arxml`)
map each real task to a **virtual task** with a core-free name:
`NeoTask_CX_Q1_1ms` → `NeoTask_1ms`, every `…_Infra_10ms` task → `NeoTask_10ms`, the background
tasks → `NeoTask_Bg`, the per-core shutdown tasks → `NeoTask_Shutdown`. Virtual task settings then give the generic properties once —
event type, cycle and the measurement raster used for calibration-tool display. The
generic ones (for example `NeoTask_10ms`) ship with the extension in
`NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_Prot_EcucValues.arxml`; the project file adds
or overrides some (for example `NeoTask_2x5ms` with a cycle of 2.5 and event type `T` for
timing event). The project file also holds the mappings and the chain definitions. This is how one rule ("10 ms tasks are timing-event
tasks with a 10 ms measurement raster") covers all 10 ms tasks on all cores.

#### 3. Worked Example
Decode `NeoTask_CY_C1_CalWup_100ms`:

| Part | Meaning |
|------|---------|
| `Y` | Core Y |
| `C` | Partition `C` |
| `1` | First instance → owner `NeoApp_Y_C_1` |
| `CalWup_100ms` | 100 ms raster of the calibration wake-up mode (note 13) |

Cross-check: the task has the priority of the 100 ms raster; its virtual task is
`NeoTask_100ms`; its body is `rtegen/NeoTask_CY_C1_CalWup_100ms.c`; the OS measurement
report lists it on core Y.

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
