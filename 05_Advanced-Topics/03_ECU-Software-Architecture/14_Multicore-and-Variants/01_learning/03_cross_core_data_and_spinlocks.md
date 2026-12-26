---
id: ecu-multicore-and-variants-n-03-cross-core-data-and-spinlocks
title: Cross-core data and spinlocks
kind: concept
packages: [generated_intermediates, NeoBswLib, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.22, 7.9.29, 7.9.30, 7.10.3" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.6.1" }
    - { release: R19-11, document: EXP_BSWDistributionGuide, section: "2.2.4" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h" }
    - { package: logs, path: "_neolog/neobuild/module/data/neomsgcp_crossref.txt" }
    - { package: logs, path: "_neolog/neobuild/module/data/coherency_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Cross-core data and spinlocks

### Cue Column
- Why is an interrupt lock not enough on two cores?
- Which data need no lock at all?
- What is a coherency group?
- Why does a generated copy not repair a shared counter?
- How long can a core wait for a spinlock?

### Notes Section

#### 1. Essence

![Two cores increment the same counter. Both read 100, both calculate 101, both write 101. One count is lost.](assets/03_cross_core_data_and_spinlocks-lost-update.svg)

*Animated: the four steps light up in time order. As a still picture: read from left to right. The counter ends at
101 although two events were counted.*

An increment is three steps: read, add, write. If another writer acts between the read and the write,
its update is lost (SWS_RTE 4.2.6.1). On one core this needs a preemption. On two cores it can happen at any
moment, because both really run at the same time.

A core that suspends its interrupts stops only itself. The OS resource does not help either: its
priority ceiling works inside one core (SWS_OS 7.9.22). Across cores you need a **spinlock**: a flag that one
core takes with an atomic instruction, while the other core waits actively (7.9.29).

Two different problems hide behind the word "race":

| Problem | Example | Cure |
|---|---|---|
| Lost update | Two writers modify one counter | One writer only, atomic operation, or lock around read-modify-write |
| Torn group | Reader sees the new status with the old value | Copy the group as a unit |

#### 2. In the Reference Package

##### Three ways to exchange a value

| Way | Who creates it | What it gives |
|---|---|---|
| Message copy | Data stage, in `neomsgcp_copy.c` | A stable value for one run of a task |
| RTE and IOC | RTE and OS generators | Exchange between partitions, atomic per call (SWS_OS 7.10.3) |
| Lock service | Developer, with `NeoBswLib` | Protection of own code, also read-modify-write |

The first two have own notes:
[Message-based data exchange](../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md) and
[Cross-core communication](../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md).

##### Copies: which ones take a lock
The generated copy file has a receive routine and a send routine per task. A script sorted what happens inside:

| Data | How it is copied | Protection |
|---|---|---|
| Single value, at most 32 bits | One assignment | The access itself is indivisible, so it needs no lock |
| Array | Element by element in a loop | Lock |
| Coherency group | All members one after the other | Lock |

A single aligned value of up to 32 bits is read or written in one access. The reader gets the old or
the new value, never a mixture.

The file contains 284 locked regions. 254 protect one array each and 30 protect a group: 20 on the receive side and
10 on the send side. For every array, sender and receiver use the same lock.

A value therefore travels in two steps. The send routine of the writing task copies it from a private copy to the global variable. The
receive routine of the reading task copies it from there to another private copy.

A **coherency group** is a list of messages that belong together. A developer has to define it, because
no tool can guess that a status belongs to a value. The data stage may merge groups. `coherency_report.txt` lists them
before and after this step.

##### Copied or direct
The cross-reference marks some accesses as *direct*. They use the original variable and get no copy.

- **Copied:** the value stays the same during one run of the task, but it can be one cycle old.
- **Direct:** always the newest value, but two reads in one run can give two results.

##### The lock service
A header in `neo_BswSrv` offers locks for own critical sections. One service only suspends the interrupts of the own core. The common lock,
the lock per object and the domain lock also work across cores. How they work inside is described in
[Libraries](../../11_Basic-Software/16_Libraries/README.md). Two ideas are worth copying:

1. For the common and the object lock, the *get* macro opens a brace and the *release* macro closes it. A forgotten release does not compile.
2. The owner also suspends the interrupts of its core. Otherwise an interrupt could stop the owner, and the other core would wait
   for the whole interrupt. AUTOSAR offers `OsSpinlockLockMethod` for the same purpose (SWS_OS 7.9.29).

When the configuration says that only one core is used, *get* compiles to an interrupt suspension without a
spinlock. A test on one core therefore says nothing about races between cores.

##### Which protection do I need?

```mermaid
flowchart TB
    A{"Writers on<br/>two cores?"} -->|yes| B{"Can one of them<br/>give up writing?"}
    B -->|yes| C["One counter per writer,<br/>reader adds them"]
    B -->|no| D["Lock or atomic operation"]
    A -->|no| E{"Several values that<br/>belong together?"}
    E -->|yes| F["Coherency group"]
    E -->|no| G{"Fits in one access?"}
    G -->|yes| H["Plain copy, no lock"]
    G -->|no| I["Copy under a lock"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef os fill:#e0e0e0,color:#222222
    class C,F,H app
    class D,I os
```
*Ask first who writes. A change of the design is often cheaper than a lock.*

#### 3. Worked Example
Invented numbers. `Demo_Filt` now runs on core 5. It shares two things with core 1.

**A. The counter.** `Demo_Acq` (every 2 ms, core 1) and `Demo_Filt` (every 10 ms, core 5) both count rejected samples in
`Demo_ctRej`. The old code of `Demo_Filt` suspends the interrupts around `Demo_ctRej++`. On core 1 this was correct, because it
stopped the preemption by the 2 ms task.

| Time | Core 1 | Core 5 | Counter in memory |
|---:|---|---|---:|
| 0 ns | reads 100 | | 100 |
| 10 ns | adds 1 | reads 100 | 100 |
| 20 ns | writes 101 | adds 1 | 101 |
| 30 ns | | writes 101 | 101 |

Expected 102, found **101**. How often? Assume that both count in every run and that their phases are independent. On each core, 20 ns
lie between the read and the write. The sequences collide if they start less than 20 ns apart, in either order. So the window is 2 × 20 = 40 ns.

- Runs per second: 500 on core 1 and 100 on core 5.
- Collisions: 500 × 100 × 40 × 10⁻⁹ s = 0.002 per second.
- Per hour: 0.002 × 3,600 = **7.2**.

Too rare for a short test. Best cure here: `Demo_ctRejAcq` and `Demo_ctRejFilt`, each with
one writer (compare EXP_BSWDistributionGuide 2.2.4). The reader adds them, without a lock.

**B. The pair.** `Demo_Filt` writes `Demo_uFilt` and `Demo_stFilt`. At start they are 0 mV and "not valid". The first result is
840 mV and "valid". Without a group, the send routine writes the status first:

1. Core 5 writes status = valid.
2. Core 1 receives both: 0 mV, valid.
3. Core 5 writes 840 mV.

Core 1 works with a "valid" 0 mV for one cycle. A coherency group gives it both old or both new values.

**C. The waiting time.** Three cores use one lock, each holds it for at most 2 µs. If the lock serves the cores in
the order of their requests, a core waits at most (3 − 1) × 2 = **4 µs**.
A simple lock without this order has no such limit. AUTOSAR does not prescribe the algorithm (7.9.29).

#### 4. Elsewhere

| Technique | Good for | Price |
|---|---|---|
| Spinlock | Short sections on several cores | Waiting burns time, deadlock possible with nesting |
| Atomic add or compare-and-swap | One counter or flag | Only one word |
| One writer per value | Status and statistics | A redesign |
| Mutex that sleeps (Linux) | Long sections in tasks | Not usable in interrupts |

For nested spinlocks, AUTOSAR demands one fixed order and release in the reverse order. The generator checks that the configured order has no cycle (7.9.30).

**Related**
- [01 · Core allocation](01_core_allocation.md)
- [02 · Partitions and trust levels](02_partitions_and_trust_levels.md)
- [Timing and Multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
