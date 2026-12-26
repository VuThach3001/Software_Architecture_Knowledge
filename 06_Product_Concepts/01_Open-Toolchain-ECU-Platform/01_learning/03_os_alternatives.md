---
id: open-toolchain-ecu-platform-n-03-os-alternatives
title: OS alternatives
kind: concept
packages: [NeoOs, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1.1, 7.9.22, 7.11, 10.2" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6" }
  code:
    - { package: NeoOs, path: "NeoOs/Os" }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
    - { package: NeoOs, path: "NeoOs/neo_OsShell" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/corepost" }
status: reviewed
---

# Cornell Notes

## Topic: OS alternatives

### Cue Column
- What does "static OS" mean, and which open kernel works that way?
- Which services does an RTE expect from the kernel below it?
- Why can a copied priority number turn the order of the tasks around?
- What must be written again for the timer, whichever kernel you take?
- When is a kernel without the AUTOSAR API the better choice?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  Q1{"Does code or an RTE<br/>call the AUTOSAR OS API?"}
  Q1 -->|"yes"| Q2{"Certificate or<br/>vendor support needed?"}
  Q1 -->|"no"| Q3{"Drivers and network<br/>stacks wanted too?"}
  Q2 -->|"yes"| C["Commercial AUTOSAR OS"]
  Q2 -->|"no"| T["Trampoline"]
  Q3 -->|"yes"| Z["Zephyr"]
  Q3 -->|"no"| F["FreeRTOS"]
  classDef os fill:#e0e0e0,color:#222222
  class C,T,Z,F os
```
*Two questions decide more than a list of features: who calls the kernel, and what else you expect to get with it.*

The AUTOSAR OS is based on OSEK OS (SWS_OS 7.1.1). It is **static**: tasks, interrupts, resources and
alarms are configured, and a generator turns them into constant tables. FreeRTOS and Zephyr come from
another world. Their tasks can be created by function calls at run time, and the kernel is a library with
a configuration header. Zephyr can also define threads at compile time.

| | AUTOSAR OS | Trampoline | FreeRTOS kernel | Zephyr |
|---|---|---|---|---|
| Configuration | ARXML | OIL or ARXML, compiled by `goil` | `FreeRTOSConfig.h` and calls | Kconfig, devicetree, macros or calls |
| API | `ActivateTask`, `SetEvent`, … | The same, aligned with OSEK and AUTOSAR OS 4.2 | `xTaskCreate`, … | `k_thread_create`, … |
| Higher priority is | the larger number | the larger number | the larger number | the **smaller** number |
| Short exclusive access | Resource with priority ceiling (7.9.22) | the same | Mutex with priority inheritance | Mutex with priority inheritance |
| Licence | commercial product | GPL-2.0 | MIT | Apache-2.0 |

Trampoline is the closest relative. Its repository names a port for **one** Cortex-R52 core and a POSIX
port, tested on Linux and OS X by its authors. Read the GPL-2.0 licence before you link it into a product.

#### 2. In the Reference Package

The kernel is ETAS RTA-OS. The build generates it from `NeoConf/NeoOs/Os/Os_EcucValues.arxml` into 102 C
files and 7 assembler files. Its tasks are of the *basic* kind that never waits, and they run on six cores.

##### How large is the job?

Count before you choose. The OS part of the ARXML has one container per object (SWS_OS 10.2). A text search or a short
script gives the numbers for your own project. The invented skeleton of [note 07](07_minimal_skeleton.md) is the small end of the scale:

| Count | Where to look | Skeleton |
|---|---|---|
| Tasks, basic and extended | `OsTask`. An extended task refers to events with `OsTaskEventRef` | 3, all basic |
| Interrupts, and which of them call the OS | `OsIsr`. `OsIsrCategory` is 1 or 2, and only category 2 may call most OS services | 0 |
| Schedule tables | `OsScheduleTable` with its expiry points | 0. A table with 3 rows does the job |
| Cores in use | `OsApplicationCoreRef` of each `OsApplication` | 1 |

Extended tasks, many offsets and more than one core each remove candidates from the list.

##### What a new kernel must offer

| Used here | Trampoline | FreeRTOS or Zephyr |
|---|---|---|
| Basic tasks, activated by a table | Direct match | One thread per task that waits for its next start |
| Schedule tables with offsets | Part of the AUTOSAR API. Check the version you take | Own table in a timer callback |
| Six cores with fixed task-to-core binding | The R52 port names one core | Depends on the port |
| OS-Applications and protection | Check each function against the scalability class you need (SWS_OS 7.11) | Other concepts, other API |
| RTE that calls the OS API | Fits | Needs an adapter layer |

The last row usually decides. RTE generators write task bodies and expect OS objects such as tasks, events
and alarms (SWS_RTE 4.2.2.6). An adapter that offers `ActivateTask` on top of FreeRTOS is easy to begin and
hard to finish: activation counting, the ceiling rule and the error codes must behave as the standard says.

##### What you write yourself in any case

A kernel needs time. The package keeps this part outside the kernel, in its own OS shell: for each hardware
counter, four callbacks set the next match, read the time, report the state and cancel. A system with two counters
needs **8** small functions. They know the timer hardware, so a new kernel can reuse the knowledge, but not
the function names ([Target port layer](../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).

The order of work for a small ECU:

1. Write down the task list: period, offset, core, priority, stack.
2. Run it on the PC port of the kernel, with empty task bodies that count.
3. Bring up the timer and one task on the target.
4. Add interrupts, then a second core, then protection. One step at a time.

#### 3. Worked Example

**Three tasks move to three kernels.** All numbers are invented.

| Task | Period, offset | AUTOSAR OS | FreeRTOS | Zephyr |
|---|---|---|---|---|
| `Task_10ms` | 10 ms, 0 ms | 30 | 3 | 0 |
| `Task_20ms` | 20 ms, 5 ms | 20 | 2 | 1 |
| `Task_100ms` | 100 ms, 7 ms | 10 | 1 | 2 |

AUTOSAR numbers only give an order: zero is lowest and larger is higher (SWS_OS 10.2.31). FreeRTOS runs its
idle task at priority 0, so the column starts at 1. Someone who copies `3, 2, 1` into Zephyr makes the 100 ms
task the most urgent one. The program still runs, so only a timing measurement shows the mistake.

**How many timer interrupts per second?**

- A kernel with a periodic 1 ms tick: **1,000**, whether a task is due or not.
- A hardware counter that is set to the next due time: 1000/10 + 1000/20 + 1000/100 = 100 + 50 + 10 =
  **160**. The offsets 0, 5 and 7 keep the three from falling on the same instant, so none can be shared.

With an assumed cost of 2 µs per interrupt, the tick needs 1,000 × 2 µs = 2 ms per second, or 0.2 % of one
core. The counter needs 160 × 2 µs = 0.32 ms, or 0.032 %. For a small ECU the tick is fine. The counter
pays off with fine offsets: a table with steps of 0.1 ms would need 10,000 ticks per second, but the number
of due times stays the same.

#### 4. Elsewhere

For products with a safety goal the vendor's statement counts, not the API. WITTENSTEIN sells SAFERTOS, a
separate product after the FreeRTOS model, and Elektrobit sells a Safety OS for AUTOSAR. Both state a
certification up to ASIL D for the product they sell. That says nothing about the free FreeRTOS kernel.
Zephyr's documentation describes a certification as a goal with a limited scope.

ERIKA was a well-known open OSEK kernel. The address of its repository (`evidence/erika3` on GitHub) answered with
"not found" on 2026-12-22, so it is not a candidate here. Sources:
[03_resources/links.md](../03_resources/links.md).

**Related**
- [04 · RTE alternatives](04_rte_alternatives.md)
- [07 · Minimal skeleton](07_minimal_skeleton.md)
- [OSEK and AUTOSAR OS standard](../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/01_learning/01_osek_and_autosar_os_standard.md)
- [Counters, alarms, schedule tables](../../../02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/01_learning/05_counters_alarms_schedule_tables.md)
- [OS package tour](../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/01_os_package_tour.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
