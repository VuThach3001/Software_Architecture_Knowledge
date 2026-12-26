---
id: ecu-multicore-and-variants-n-02-partitions-and-trust-levels
title: Partitions and trust levels
kind: concept
packages: [NeoConf, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6.1, 7.6.2, 7.7.1, 7.7.5, 10.2.9" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "3.3.2" }
    - { release: R19-11, document: SWS_RTE, section: "4.3.4" }
    - { release: R19-11, document: EXP_BSWDistributionGuide, section: "2.1.3.4, 3.2.3, 3.2.9" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [EcucPartition, OsApplication, OsAppEcucPartitionRef] }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_EcucConfigExport_EcucValues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_EcucPartition_EcucValues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Partitions and trust levels

### Cue Column
- What is the difference between a partition and an OS-Application?
- What may a trusted OS-Application do that a non-trusted one may not?
- Which files describe a partition?
- Which three ways lead across a partition border, and when can each one be used?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph C["One core"]
        subgraph P1["Partition A = OS-Application A"]
            T1["Tasks, interrupts"] --> D1["Private data<br/>and stacks"]
        end
        subgraph P2["Partition B = OS-Application B"]
            T2["Tasks, interrupts"] --> D2["Private data<br/>and stacks"]
        end
    end
    T1 -.-> D2
    classDef os fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,color:#152f43
    class T1,T2 os
    class D1,D2 app
```
*A partition is a border around data, and one core can have several. Dotted: a write from A into B. With active memory protection it is trapped if A is non-trusted.*

The two words describe the same border from two sides. A **partition** (`EcucPartition`) is a term of the ECU
configuration: it says which software belongs together. The OS implements it with an **OS-Application**
(TPS_ECUConfiguration 3.3.2).

**Trust** is an attribute of the OS-Application (SWS_OS 7.6.1, 10.2.9):

| | Trusted | Non-trusted |
|---|---|---|
| Processor mode | May be privileged | Not privileged |
| Memory of others | May run without protection | Write access can be prevented (7.7.1) |
| OS services | Full set | Restricted |
| An error inside it | Can reach everything | Stays inside, if protection is active |

"Trusted" means that others must rely on it. It is not a sign of quality and gives no safety level.
A further attribute allows memory protection for trusted OS-Applications too. The default for
`OsTrusted` is *false*.

More on the concept: [Timing and Multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md).

#### 2. In the Reference Package

This note shows only how a partition is written down. The settings of the real partitions are not part
of these notes.

##### One place, two containers
Both containers are in `Os_EcucValues.arxml`:

| Container | Field | Meaning |
|---|---|---|
| `EcucPartition` | `EcucPartitionBswModuleExecution` | BSW modules may run here (guide 2.1.3.4) |
| | `PartitionCanBeRestarted` | A restart of this partition alone is foreseen |
| | `EcucPartitionSoftwareComponentInstanceRef` | A component instance belongs here |
| `OsApplication` | `OsAppEcucPartitionRef` | Connects the two views |
| | `OsApplicationCoreRef` | The core, see [note 01](01_core_allocation.md) |
| | `OsAppTaskRef`, `OsAppIsrRef` | Members |
| | `OsAppCounterRef`, `OsAppAlarmRef`, `OsAppScheduleTableRef` | More members |
| | `OsTrusted` and two related fields | Trust and protection behaviour |

The references connect each partition with exactly one OS-Application. Resources
and spinlocks are absent from the list on purpose: they belong to no OS-Application (SWS_OS 7.6.1).
Access to them is granted one by one.

##### The way of the list to the RTE

```mermaid
flowchart LR
    V["Os_EcucValues<br/>direct assignments"] --> X["Scheduling extension<br/>exports the same list"]
    S["Schedule<br/>process to task"] --> G["RTE configuration<br/>generator"]
    X --> G
    G --> R["Partition list<br/>for the RTE"]
    classDef os fill:#e0e0e0,color:#222222
    classDef rte fill:#ffe4b3,color:#4a3410
    class V,X,S os
    class G,R rte
```
*A small part is assigned directly. The rest follows from the schedule.*

The RTE generator must know the partition of each component, because it builds the communication between
partitions (SWS_RTE 4.3.4). Most components here are old processes wrapped as components. For them
nobody maintains an assignment. The generator takes it from the task that calls the process.

In a design with ports, the direction is the opposite one: the partition of a component limits the tasks to which its
functions can be mapped (TPS_ECUConfiguration 3.3.2).

For the integrator this means: **moving a line in the schedule file can also change the partition**. Nobody
edits a partition file, but the generated list changes. Compare this list before and after a move.

##### The name travels on
The OS-Application name is part of the memory section names. The linker
groups data by this name, so that a protection region can cover it. See
[Section naming](../../06_Compiler-and-Linker/01_learning/08_section_naming_core_partition_init_class.md).

##### Three ways across the border
A function call does not change the partition. The called code still works with the rights of the
caller. The guide (3.2.3) names three solutions:

| Way | Time behaviour | Suitable when |
|---|---|---|
| Activate a task or set an event in the other partition | Asynchronous | The result may come later, or none is needed |
| `CallTrustedFunction` | Synchronous | The callee must write its own data, and its OS-Application is trusted (SWS_OS 7.7.5) |
| Direct call | Synchronous | The callee writes no data of its own, and calls nothing that does |

The guide also recommends few partitions, since each border costs copies or service calls (3.2.9).

> [!NOTE]
> The package `NeoPartnMgr` sounds like a manager for these partitions. Read what it really does in
> [Mode Management](../../11_Basic-Software/01_Mode-Management/README.md).

#### 3. Worked Example
Invented: `Demo_Filt` moves from partition P1 (core 1) to partition P5 (core 5). Four records must agree afterwards.

| Record | Before | After | Who changes it |
|---|---|---|---|
| Schedule: task of `Demo_Filt_Proc` | `Demo_C1_10ms` | `Demo_C5_10ms` | Integrator |
| OS-Application of the calling task | App 1 | App 5 | Nobody, both tasks were already there |
| Partition list for the RTE | P1 | P5 | Generator |
| Section name of `Demo_uFilt` | `…_APP_1_…` | `…_APP_5_…` | Developer or section configuration |

Suppose the last row is forgotten and memory protection is active for both partitions, both non-trusted:

1. The code of `Demo_Filt` runs in P5.
2. It writes `Demo_uFilt`, which still lies in the region of P1.
3. The hardware reports a violation and the OS starts its protection reaction.

The build gave no error, because the C code and the linker are both correct. Only a comparison of the four
records finds this before the first start.

Now `Demo_Filt` also calls two functions of P1. `Demo_GetLim()` only returns a constant: a direct call works.
`Demo_SetReq()` stores a request in P1, so a direct call is not possible. `CallTrustedFunction` is not possible either, because
P1 is non-trusted. The first way is left: `Demo_Filt` activates a task of P1, and this task stores the request.

#### 4. Elsewhere

| Technique | Border | Typical use |
|---|---|---|
| OS-Application | Memory and OS services, same OS | Classic AUTOSAR ECU |
| Process with virtual memory (POSIX) | Own address space | Linux, Adaptive AUTOSAR |
| Virtual machine under a hypervisor | A complete OS | Several ECUs merged into one device |
| Separate cores without protection | None | Small systems, only the timing is separated |

The last row is a common misunderstanding: another core alone protects nothing.

**Related**
- [OS applications per core](../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)
- [Processes wrapped as runnables](../../10_RTE-and-Legacy-Processes/01_learning/09_processes_wrapped_as_runnables.md)
- [Cross-core communication](../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)
- [03 · Cross-core data and spinlocks](03_cross_core_data_and_spinlocks.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
