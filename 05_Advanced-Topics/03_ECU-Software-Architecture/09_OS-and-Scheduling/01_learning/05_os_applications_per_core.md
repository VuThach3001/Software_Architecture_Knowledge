---
id: ecu-os-and-scheduling-n-05-os-applications-per-core
title: "OS-Applications per core"
kind: concept
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6, 7.7.1, 7.7.5, 7.9, 7.10" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsApplication, EcucPartition, EcucCoreDefinition] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: OS-Applications per core

### Cue Column
- How many OS-Applications run on each core, and what separates the two?
- Which OS-Applications are "trusted with protection", and what does that flag change?
- Where are the counters, the alarm and the three schedule tables owned?
- Why does every task list all twelve OS-Applications as "accessing applications"?
- What are the thirteen trusted functions?
- How do OS-Applications on different cores exchange data?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph C0["Core 0"]
        A0Q["NeoApp_0_Q_1: 29 tasks, 10 ISRs"]
        A0C["NeoApp_0_C_1: 10 tasks, 2 ISRs"]
    end
    subgraph C1["Core 1"]
        A1Q["NeoApp_1_Q_1: 11 tasks, 6 ISRs"]
        A1C["NeoApp_1_C_1: 3 tasks"]
    end
    subgraph C2["Core 2"]
        A2Q["NeoApp_2_Q_1: 15 tasks, 12 ISRs"]
        A2C["NeoApp_2_C_1: 2 tasks"]
    end
    subgraph C3["Core 3"]
        A3Q["NeoApp_3_Q_1: 4 tasks, 24 ISRs"]
        A3C["NeoApp_3_C_1: 2 tasks"]
    end
    subgraph C4["Core 4"]
        A4Q["NeoApp_4_Q_1: 4 tasks, 17 ISRs"]
        A4A["NeoApp_4_A_1: 2 tasks"]
    end
    subgraph C5["Core 5"]
        A5Q["NeoApp_5_Q_1: 13 tasks, 9 ISRs"]
        A5A["NeoApp_5_A_1: 2 tasks"]
    end
    classDef qm fill:#e0e0e0,stroke:#333
    classDef safe fill:#ffd6d6,stroke:#333
    class A0Q,A1Q,A2Q,A3Q,A4Q,A5Q qm
    class A0C,A1C,A2C,A3C,A4A,A5A safe
```
*Two OS-Applications per core: a large QM one (grey) and a small safety one (red); cores 3 and 4 mostly serve interrupts.*

An OS-Application is a set of tasks, ISRs, counters, alarms and schedule tables that
the OS treats as one protection domain (SWS_OS 7.6). It is *trusted* (runs privileged)
or *non-trusted*; with memory protection the OS restricts which memory a domain may
write (SWS_OS 7.7.1). Trusted functions are the controlled door between domains
(SWS_OS 7.7.5). On a multicore ECU every OS-Application lives on exactly one core
(SWS_OS 7.9), and data between OS-Applications goes through the IOC (SWS_OS 7.10).
The general concepts are planned in the RTA-OS topic, note *OS applications and
protection* ([11_RTAOS](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/README.md)).

#### 2. In the Reference Package

##### Twelve OS-Applications, two per core
`NeoConf/NeoOs/Os/Os_EcucValues.arxml` declares `NeoApp_<core>_<partition>_1` for cores 0–5,
each with a reference `OsApplicationCoreRef` to `EcucCoreDefinition_<n>` and a
reference `OsAppEcucPartitionRef` to its own `EcucPartition`. On every core one
OS-Application is the QM partition (`Q`) and one is a safety partition (`C` on cores
0–3, `A` on cores 4 and 5).

| OS-Application | Tasks | ISRs | Also owns |
|----------------|-------|------|-----------|
| `NeoApp_0_Q_1` | 29 | 10 | `Rte_TickCounter`, `Rte_TOutCounter` |
| `NeoApp_0_C_1` | 10 | 2 | `AlarmTimer`, `NeoAlarm_NeoMo` |
| `NeoApp_1_Q_1` | 11 | 6 | `SystemTimer`, all three schedule tables |
| `NeoApp_1_C_1` | 3 | 0 | — |
| `NeoApp_2_Q_1` | 15 | 12 | — |
| `NeoApp_2_C_1` | 2 | 0 | — |
| `NeoApp_3_Q_1` | 4 | 24 | — |
| `NeoApp_3_C_1` | 2 | 0 | — |
| `NeoApp_4_Q_1` | 4 | 17 | — |
| `NeoApp_4_A_1` | 2 | 0 | — |
| `NeoApp_5_Q_1` | 13 | 9 | — |
| `NeoApp_5_A_1` | 2 | 0 | — |

The scheduling extension's OS export adds two RTE time-out counters and two alarms,
all owned by `NeoApp_2_Q_1` (note 09).

The table shows the work split: core 0 carries application rasters, engine-synchronous
tasks and safety monitoring; core 1 runs the fast rasters and owns the system timer
with the schedule tables; core 2 hosts communication (FlexRay and CAN interrupts, the
10 ms task that triggers the slow rasters); cores 3 and 4 serve the timer, DMA, ADC,
SENT and crank/cam interrupts; core 5 runs the second group of application rasters.
The safety partitions are deliberately small: a 10 ms task and a calibration-wake-up
10 ms task on cores 1–5 (core 1 adds one background task), and on core 0 a full set of
1, 2, 10 and 100 ms rasters, init tasks and the alarm-driven monitoring task.

##### Trust and protection
All twelve OS-Applications are **trusted**. They differ in
`OsTrustedApplicationWithProtection`: it is `true` for the six QM applications and
`false` for the six safety ones. A trusted application *with* protection still runs
privileged but under memory-protection limits, so QM code cannot overwrite safety
data; the safety applications run without those limits (to verify which regions the
MPU set-up grants). The scalability class SC3 provides exactly this — memory
protection without timing protection (note 02).

> [!NOTE]
> "Trusted" and "protected" are two different switches. A protected trusted
> application keeps privileged mode (for fast OS calls and peripheral access) but has
> its writes fenced.

##### Partitions behind the applications
Each `EcucPartition` has `PartitionCanBeRestarted = false`: there is no
restart of a single partition, any fatal error escalates to the whole ECU. Only the
partition of `NeoApp_0_Q_1` has `EcucPartitionBswModuleExecution = true`, i.e. is
declared as the one that runs basic-software modules (to verify how the BSW of other
cores is accounted for).

##### Access lists
Each task lists all twelve OS-Applications as `OsTaskAccessingApplication`, and so do
the three schedule tables and `AlarmTimer`; `SystemTimer` and the two RTE counters of
the OS values are open to the six QM applications only. This allows any core to activate
any task — for example chain tasks across cores (note 13) — at the cost of weaker
service protection. Per-application hooks: start-up and shutdown hooks are on for all
twelve (`StartupHook_NeoApp_<…>` and `ShutdownHook_NeoApp_<…>` in
`NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c`), error hooks are off.

##### Trusted functions and IOC
The kernel has 13 trusted functions: one MPU-context wrapper per OS-Application from
the hardware-safety package, plus one IOC receiver callback generated for the RTE.
Cross-application data uses the IOC functions in `Ioc.h`, generated from channels that
the RTE defines (no `OsIoc` container exists in the project values). The generator log
even notes channels whose sender and receiver turn out to be in the same
OS-Application.

#### 3. Worked Example
Where can `NeoIsr_neo_OsShell_SystemTimer` run, and who may touch the schedule tables?
The ISR belongs to `NeoApp_1_Q_1`, so it runs on core 1. The schedule tables are owned by
the same application and driven by `SystemTimer`, also owned there. When the table
activates `NeoTask_C5_Q1_10ms`, the activation crosses from core 1 to core 5 — allowed
because every task accepts all twelve applications, and carried out by the kernel's
cross-core mechanism (SWS_OS 7.9.11).

#### 4. Elsewhere
| Choice | Reference package | Alternative |
|--------|-------------------|-------------|
| Partitions per core | 2 (QM + one safety level) | 1 per core (no mixed criticality) or 3 (QM, B, D) |
| Trust | all trusted, QM fenced | non-trusted QM applications in user mode (stronger, slower) |
| Restart | none | restartable QM partition (needs restart tasks and clean-up) |

**Related**
- [04 Task naming](04_task_naming_core_partition_raster.md) · [06 Target port layer](06_target_port_layer.md) · [13 Init, shutdown and special tasks](13_init_shutdown_and_special_tasks.md)
- [Multicore and variants](../../14_Multicore-and-Variants/README.md) — partitions and trust levels
- General: [AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
