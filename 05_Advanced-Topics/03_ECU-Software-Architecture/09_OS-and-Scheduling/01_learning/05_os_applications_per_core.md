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
- How is an OS-Application bound to a core, and what separates two OS-Applications of one core?
- Which configuration parameters decide what an OS-Application may do?
- Who owns the counters and the schedule tables?
- What does the list of "accessing applications" of a task control?
- What does a trusted function do, and what does the IOC do?
- How do OS-Applications on different cores exchange data?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    CFG["Os_EcucValues.arxml<br/>4 OS-Applications"]
    CFG --> CX["Core X: one OS-Application<br/>7 tasks, 3 ISRs"]
    CFG --> CY["Core Y: two OS-Applications<br/>10 tasks, 3 ISRs"]
    CFG --> CZ["Core Z: one OS-Application<br/>4 tasks, 9 ISRs"]
    classDef os fill:#e0e0e0,stroke:#333
    class CFG,CX,CY,CZ os
```
*The invented training project of note 02: a core has one or more OS-Applications, which own its tasks and ISRs. Core Z mostly serves interrupts.*

An OS-Application is a set of tasks, ISRs, counters, alarms and schedule tables that
the OS treats as one protection domain (SWS_OS 7.6). It is *trusted* (runs privileged)
or *non-trusted*; with memory protection the OS restricts which memory a domain may
write (SWS_OS 7.7.1). Trusted functions are the controlled door between domains
(SWS_OS 7.7.5). On a multicore ECU every OS-Application lives on exactly one core
(SWS_OS 7.9), and data between OS-Applications goes through the IOC (SWS_OS 7.10).
The general concepts are in the RTA-OS topic, note
[OS-Applications and protection](../../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/01_learning/06_os_applications_and_protection.md).

#### 2. In the Reference Package

##### OS-Applications and their cores
`NeoConf/NeoOs/Os/Os_EcucValues.arxml` declares OS-Applications named `NeoApp_<core>_<partition>_1`,
each with a reference `OsApplicationCoreRef` to `EcucCoreDefinition_<n>` and a
reference `OsAppEcucPartitionRef` to its own `EcucPartition`. The partition letter in the
name (note 04) tells the OS-Applications of one core apart. The invented training project of
[note 02](02_os_configuration_values.md) has four of them:

| Core | OS-Applications | Tasks | ISRs | Counters and schedule tables on this core |
|------|-----------------|------:|-----:|-------------------------------------------|
| X | `NeoApp_X_Q_1` | 7 | 3 | `SystemTimer`, both schedule tables |
| Y | `NeoApp_Y_Q_1`, `NeoApp_Y_C_1` | 10 | 3 | `Rte_TickCounter`, `AlarmTimer` |
| Z | `NeoApp_Z_Q_1` | 4 | 9 | — |
| **Sum** | **4** | **21** | **15** | 3 counters, 2 schedule tables |

The scheduling extension's OS export adds the counters and alarms for RTE time-outs. They also
get an owner (note 09).

Such a table shows the work split. In the training project core X runs the fast rasters and owns the
system timer with the schedule tables. Core Y carries the slow rasters and the engine-synchronous tasks. Core Z has few tasks but most ISRs, so it mainly serves peripherals.
You can make the same table for any project: count the references in each OS-Application and add them
up per core.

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
OS-Applications do not only share data, they also share OS objects. A schedule table on
one core activates tasks on other cores too, and chain tasks hand over from one core to the next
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
In the training project: where can `NeoIsr_neo_OsShell_SystemTimer` run, and who may touch the schedule tables?
The ISR belongs to `NeoApp_X_Q_1`, so it runs on core X. The schedule tables are owned by
the same application and driven by `SystemTimer`, also owned there. When the table
activates `NeoTask_CZ_Q1_10ms`, the activation crosses from core X to core Z. The
configuration has to permit it, and the kernel's cross-core mechanism carries it out
(SWS_OS 7.9.11).

#### 4. Elsewhere
A project chooses how it cuts its software into OS-Applications:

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
