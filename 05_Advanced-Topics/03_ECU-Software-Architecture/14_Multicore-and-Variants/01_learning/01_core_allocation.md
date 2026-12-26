---
id: ecu-multicore-and-variants-n-01-core-allocation
title: Core allocation
kind: concept
packages: [NeoConf, NeoOs, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.3, 7.9.30" }
    - { release: R19-11, document: EXP_BSWDistributionGuide, section: "2.1.2, 2.1.3.3" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsAppTaskRef, OsApplicationCoreRef, EcucCoreId] }
    - { package: logs, path: "_neolog/neobuild/module/data/neomsgcp_crossref.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Core allocation

### Cue Column
- Which file entry decides the core of a function?
- Why does a schedule file without core numbers still fix the core?
- What changes for the data when a process moves?
- How do I find the readers of a value on other cores?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    P["Process or runnable"] -->|"schedule"| T["Task"]
    T -->|"OsAppTaskRef"| A["OS-Application"]
    A -->|"OsApplicationCoreRef"| C["Core definition"]
    C -->|"EcucCoreId"| N["Core number"]
    I["Interrupt"] -->|"OsAppIsrRef"| A
    classDef app fill:#cfe8ff,color:#152f43
    classDef os fill:#e0e0e0,color:#222222
    class P app
    class T,A,C,N,I os
```
*A function has no core of its own. It inherits the core through its task and the OS-Application of that task.*

AUTOSAR OS binds an **OS-Application**, a named group of OS objects, to one core. All its tasks and
interrupts run there and never migrate at run time (SWS_OS 7.9.3). So the question "on which core
does my function run?" is really "in which task is it called?".

One rule is easy to forget: a plain C call has no core setting. The called function runs on the core
of its caller. If two cores call it at the same time, it runs twice in parallel (EXP_BSWDistributionGuide
2.1.3.3). The basics are in [Timing and Multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md).

#### 2. In the Reference Package

##### The chain in two files

| Step | Where it is written | What it contains |
|---|---|---|
| Process → task | Schedule text file in `NeoConf/NeoOsShell` | Tasks and the ordered list of their processes |
| Task → OS-Application → core | `Os_EcucValues.arxml` in `NeoConf/NeoOs/Os` | References between containers |

The schedule file contains no core, no priority and no period. A task name follows the pattern
`NeoTask_<Core>_<Partition>_<Period>` and shows a core number, but this is a naming rule for people. The reference
`OsApplicationCoreRef` decides.

Each task and each interrupt is referenced by exactly one OS-Application, and each OS-Application by one core.
So every task and every interrupt has exactly one core. A short script can check this in the values file: count the
references and look for a target that appears twice. AUTOSAR adds a check: the OS generator
must reject an OS-Application on a core that does not exist (SWS_OS 7.9.30).

##### Two sizes of a move

| Move | What you edit | What follows |
|---|---|---|
| One process | Its line in the schedule file goes to a task of the other core | Other neighbours, another order. The data stage creates new message copies |
| A whole task | `OsAppTaskRef` goes to another OS-Application | All its processes move together |

The first move is the usual one. The unit is the **process**, not the component: a component can
have its start process on one core and its cyclic process on another. This gives freedom,
but a component whose functions share private data then has a multicore problem inside itself.

##### How to choose a core
Work through these questions in this order:

1. **Hardware.** Which core serves the interrupt or the device? The guide recommends to keep users close to the hardware they use (2.1.2).
2. **Partners.** Who writes the inputs and who reads the outputs? Keep a chain of functions on one core, so that few values cross.
3. **Shared data.** Does the function modify data that another core also modifies? If yes, prefer the core of the other writer.
4. **Load.** Only now compare the load of the cores. A free core is no reason alone.
5. **Partition.** The new core means another OS-Application and with it other access rights, see [note 02](02_partitions_and_trust_levels.md).

##### The report that shows the partners
The data stage writes a cross-reference, `neomsgcp_crossref.txt`. For each message (a global variable
that processes exchange) it lists every accessing process with its priority, the direction and the
core. Another part lists the chain of tasks and processes.

A script can turn this report into one number for the whole project: the share of messages that cross a core
border. Leave out the accesses at start-up and the messages without a writer or a reader. An **invented** result:

| Accesses of one message | Messages |
|---|---:|
| All on one core | 800 |
| On two or more cores | 200 |

Here 200 of 1,000 messages, or 20 %, cross a core border. Compare the share before and after a move.

> [!TIP]
> Search the cross-reference before you move a process, and again after the build. The difference is the list of values that need a new check.

##### What does not move by itself

- **Memory.** The core of the code and the place of the data are separate decisions. Section names and
  the linker file place a variable, see
  [Section naming](../../06_Compiler-and-Linker/01_learning/08_section_naming_core_partition_init_class.md).
  After a move, a variable may still lie in the local memory of the old core, and each access costs more time.
- **Protection.** Code that was safe on one core can now race. This is the subject of [note 03](03_cross_core_data_and_spinlocks.md).

#### 3. Worked Example
This example runs through all notes of the topic. All names and numbers are invented.

`Demo_Acq` samples a voltage every 2 ms on core 1. `Demo_Filt` filters it every 10 ms, also on
core 1, in a task with a lower priority. Core 1 is busy, so `Demo_Filt` moves to core 5. In the schedule file this is one line:

```text
Task Demo_C1_10ms { Process Demo_Other_Proc
                    /* Demo_Filt_Proc was here */ }
Task Demo_C5_10ms { Process Demo_Filt_Proc }
```

**Load.** `Demo_Filt` needs 0.30 ms every 10 ms, which is 3.0 %.

| | Core 1 | Core 5 |
|---|---:|---:|
| Before | 62.0 % | 40.0 % |
| After | 59.0 % | 43.0 % |

**Age of the input.** `Demo_Acq` samples at the start of its run and publishes 0.4 ms later. Look at the
10 ms cycle that begins at t = 10.0 ms.

| | Before, same core | After, core 5 |
|---|---|---|
| Filter reads its input at | 10.4 ms, after the 2 ms task has finished | 10.1 ms, its own core is free |
| Newest published sample | Taken at 10.0 ms | Taken at 8.0 ms, published at 8.4 ms |
| Age of the sample | 10.4 − 10.0 = **0.4 ms** | 10.1 − 8.0 = **2.1 ms** |

The filter starts earlier but works with an older value. On one core the priority guaranteed the
order "acquire, then filter". On two cores nobody guarantees it. If the control loop needs a fresh
value, the move needs an activation from core 1, or the designer accepts
an older value. The worst case is a read just before a publication: 2.0 + 0.4 = **2.4 ms**.

#### 4. Elsewhere

| Approach | Who picks the core | Strong point | Weak point |
|---|---|---|---|
| Fixed, as in AUTOSAR OS | Integrator at build time | Behaviour can be analysed before it runs | A free core cannot help a busy one |
| Symmetric scheduling with free migration (Linux default) | Scheduler at run time | Balances the load alone | Execution time and order are hard to predict |
| Migration limited by an affinity mask | Both | A middle way | Needs measurement to be trusted |

On a new ECU, look for the same three links: function to task, task to group, group to core.

**Related**
- [Processes and rasters](../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
- [Schedule specification file](../../09_OS-and-Scheduling/01_learning/08_schedule_specification_file.md)
- [OS applications per core](../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)
- [02 · Partitions and trust levels](02_partitions_and_trust_levels.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
