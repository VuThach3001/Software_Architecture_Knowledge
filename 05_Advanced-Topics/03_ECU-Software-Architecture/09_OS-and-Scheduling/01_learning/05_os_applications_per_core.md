---
id: ecu-os-and-scheduling-n-05-os-applications-per-core
title: "OS-Applications per core"
kind: concept
packages: [NeoOs, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6, 7.7.1, 7.7.3, 7.7.5, 7.9, 7.10" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "3.3.2" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsApplication, EcucPartition, EcucCoreDefinition] }
status: reviewed
---

# Cornell Notes

## Topic: OS-Applications per core

### Cue Column
- How many OS-Applications run on each core, and what separates the two?
- Which configuration parameters decide what an OS-Application may do?
- Where are the counters and the three schedule tables owned?
- What does the list of "accessing applications" of a task control?
- What does a trusted function do, and what does the IOC do?
- How do OS-Applications on different cores exchange data?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    CFG["Os_EcucValues.arxml<br/>12 OS-Applications"]
    CFG --> C0["Core 0: two OS-Applications<br/>39 tasks, 12 ISRs"]
    CFG --> C1["Core 1: two OS-Applications<br/>14 tasks, 6 ISRs"]
    CFG --> C2["Core 2: two OS-Applications<br/>17 tasks, 12 ISRs"]
    CFG --> C3["Core 3: two OS-Applications<br/>6 tasks, 24 ISRs"]
    CFG --> C4["Core 4: two OS-Applications<br/>6 tasks, 17 ISRs"]
    CFG --> C5["Core 5: two OS-Applications<br/>15 tasks, 9 ISRs"]
    classDef os fill:#e0e0e0,stroke:#333
    class CFG,C0,C1,C2,C3,C4,C5 os
```
*Every core has two OS-Applications, which share its tasks and ISRs. Cores 3 and 4 mostly serve interrupts.*

An OS-Application is a set of tasks, ISRs, counters, alarms and schedule tables that
the OS treats as one protection domain (SWS_OS 7.6). It is *trusted* (runs privileged)
or *non-trusted*; with memory protection the OS restricts which memory a domain may
write (SWS_OS 7.7.1). Trusted functions are the controlled door between domains
(SWS_OS 7.7.5). On a multicore ECU every OS-Application lives on exactly one core
(SWS_OS 7.9), and data between OS-Applications goes through the IOC (SWS_OS 7.10).
The general concepts are in the RTA-OS topic, note
[OS-Applications and protection](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/01_learning/06_os_applications_and_protection.md).

#### 2. In the Reference Package

##### Twelve OS-Applications, two per core
`NeoConf/NeoOs/Os/Os_EcucValues.arxml` declares `NeoApp_<core>_<partition>_1` for cores 0–5,
each with a reference `OsApplicationCoreRef` to `EcucCoreDefinition_<n>` and a
reference `OsAppEcucPartitionRef` to its own `EcucPartition`. The partition letter in the
name (note 04) tells the two OS-Applications of a core apart.

| Core | Tasks | ISRs | Counters and schedule tables on this core |
|------|------:|-----:|-------------------------------------------|
| 0 | 39 | 12 | `Rte_TickCounter`, `Rte_TOutCounter`, `AlarmTimer` |
| 1 | 14 | 6 | `SystemTimer`, all three schedule tables (in `NeoApp_1_Q_1`) |
| 2 | 17 | 12 | — |
| 3 | 6 | 24 | — |
| 4 | 6 | 17 | — |
| 5 | 15 | 9 | — |
| **Sum** | **97** | **80** | 4 counters, 3 schedule tables |

The scheduling extension's OS export adds two RTE time-out counters and two alarms,
all owned by `NeoApp_2_Q_1` (note 09).

The table shows the work split: core 0 carries application rasters and engine-synchronous
tasks; core 1 runs the fast rasters and owns the system timer
with the schedule tables; core 2 hosts communication (FlexRay and CAN interrupts, the
10 ms task that triggers the slow rasters); cores 3 and 4 serve the timer, DMA, ADC,
SENT and crank/cam interrupts; core 5 runs the second group of application rasters.

##### Parameters that decide the rights
The configuration container of an OS-Application and of its partition holds the switches
for protection. AUTOSAR defines them, and a project sets each one from its safety concept:

| Parameter | Question it answers | Source |
|-----------|---------------------|--------|
| `OsTrusted` | Does the code run in privileged mode? | SWS_OS 7.6 |
| `OsTrustedApplicationWithProtection` | Are the writes of a *trusted* application limited as well? | SWS_OS 7.7.1.2 |
| `OsTaskAccessingApplication` and its counterparts for other objects | Which OS-Applications may use this object in OS calls? | SWS_OS 7.7.3 |
| `PartitionCanBeRestarted` | Is the software of the partition able to handle a restart? | TPS_ECUConfiguration 3.3.2 |

> [!NOTE]
> "Trusted" and "protected" are two different switches. A trusted application *with*
> protection keeps privileged mode, but its writes are limited like those of a non-trusted one.

How the reference package sets these parameters belongs to its safety concept and is left
out here on purpose.

##### Who may use which object
OS-Applications do not only share data, they also share OS objects. The schedule table on
core 1 activates tasks on all cores, and chain tasks hand over from one core to the next
(note 13). Each of these calls needs the permission of the target object. A task without
the caller in its list is out of reach, and the OS answers the call with an error.

The lists are a trade-off:
- **Long lists** make cross-core scheduling easy. A wrong call from a foreign partition is
  then less likely to be rejected.
- **Short lists** document the intended callers and let the OS reject all others. They must
  be maintained with every change of the schedule.

##### Trusted functions and IOC
AUTOSAR has two standard ways across the border between OS-Applications. They carry
different things:
- A **trusted function** carries a *call*. A trusted OS-Application offers a service, and
  others call it with `CallTrustedFunction`, an index and a pointer to the parameters
  (SWS_OS 7.7.5).
- The **IOC** carries *data* (SWS_OS 7.10). In the reference package its functions are in
  `Ioc.h`. They are generated from channels that the RTE defines, so the project values
  hold no `OsIoc` container.

#### 3. Worked Example
Where can `NeoIsr_neo_OsShell_SystemTimer` run, and who may touch the schedule tables?
The ISR belongs to `NeoApp_1_Q_1`, so it runs on core 1. The schedule tables are owned by
the same application and driven by `SystemTimer`, also owned there. When the table
activates `NeoTask_C5_Q1_10ms`, the activation crosses from core 1 to core 5. The
configuration has to permit it, and the kernel's cross-core mechanism carries it out
(SWS_OS 7.9.11).

#### 4. Elsewhere
The reference package has two OS-Applications per core. Other designs are possible:

| Choice | One option | Another option |
|--------|------------|----------------|
| Partitions per core | one (no mixed criticality) | three, for example QM, B and D |
| Trust | trusted: fast access to peripherals and OS | non-trusted: user mode, stronger separation, slower calls |
| Restart | the whole ECU restarts | one partition restarts (needs restart tasks and clean-up) |

**Related**
- [04 Task naming](04_task_naming_core_partition_raster.md) · [06 Target port layer](06_target_port_layer.md) · [13 Init, shutdown and special tasks](13_init_shutdown_and_special_tasks.md)
- [Multicore and variants](../../14_Multicore-and-Variants/README.md) — partitions and trust levels
- General: [AUTOSAR timing and multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
