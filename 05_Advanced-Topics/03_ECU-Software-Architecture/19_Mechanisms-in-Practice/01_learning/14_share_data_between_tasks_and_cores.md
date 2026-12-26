---
id: ecu-mechanisms-in-practice-n-14-share-data-between-tasks-and-cores
title: Share data between tasks and cores
kind: concept
packages: [NeoBswLib, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.10, 7.9.22, 7.9.29" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.6.1, 4.3.1.5.1" }
    - { release: R19-11, document: SWS_BSWMulticoreLibrary, section: "1" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c" }
  ref:
    - { title: "ISO/IEC 9899:2011 (C11)" }
    - { title: "Arm Architecture Reference Manual Supplement, Armv8-R AArch32 architecture profile" }
status: reviewed
---

# Cornell Notes

## Topic: Share data between tasks and cores

### Cue Column
- Which three things can go wrong with shared data?
- Which question do you ask first: who reads, or who writes?
- When is an interrupt lock enough, and when not?
- What does `volatile` not do?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A{"More than one<br/>writer?"} -->|"no"| B{"One aligned word,<br/>up to 32 bits?"}
  B -->|"yes"| C["Copy at<br/>task start"]
  B -->|"no, a group"| D["Atomic group, or<br/>retry with counter"]
  A -->|"yes"| E{"One counter per<br/>writer possible?"}
  E -->|"yes"| F["Counter pair"]
  E -->|"no"| G{"All users on<br/>the same core?"}
  G -->|"yes"| H["Interrupt lock"]
  G -->|"no"| I["Spinlock, or one<br/>atomic operation"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  class C,D,F app
  class H,I os
```
*Ask first who writes. With one writer for each value, no update can get lost.*

A task can be interrupted between any two instructions. On two cores, two tasks really run at the same time. Three things can go wrong:

- **Lost update.** Two writers read the same old value, change it and write it back. The second write deletes the first
  change (SWS RTE 4.2.6.1).
- **Torn group.** Two values belong together, but the reader gets one new and one old value.
- **Old copy.** The value is complete, but it is from an earlier moment.

The first two are errors. The third is normal: you must only know the maximum age.

One read or one write of an **aligned** value of 8, 16 or 32 bits is indivisible on a 32-bit Arm core such as the Cortex-R52. The reader gets the old or
the new value, never a mixture. This is true for one access only. `x++` and `x |= 1` are a read **and** a write.

#### 2. In the Reference Package

##### The tools and their conditions

Always read both columns.

| Tool | Use it for | Conditions |
|---|---|---|
| Copy at task start | One value | One writer. Aligned, up to 32 bits. One real read (generated copy or `volatile`), then use only the copy |
| Atomic group | Values that belong together | Sender and receiver copy the **whole** group under the **same** lock |
| Interrupt lock | Short read-change-write | **All** users run on the same core. The lock stops every interrupt that uses the data |
| Spinlock | The same on several cores | All users take the same lock. Interrupts of the own core are locked first. Short work only |
| Atomic operation | One counter or flag word, several writers | One aligned word. **Every** writer uses atomic operations for it |
| Counter pair | Open orders, events | Each counter has exactly one writer. Unsigned, aligned |
| Retry with counter | A group that is read without waiting | One writer. Begin and end are marked. The reader uses the data only after the check |

Two conditions apply to all tools:

- Both cores must see the same memory. Shared data belongs in RAM that both can reach. It must not stay in a data cache that the hardware does not keep equal for
  all cores.
- A 64-bit value counts as a group, unless the processor manual promises one indivisible access and the compiler really uses it.

##### Where the package helps you

| Tool | Where it comes from |
|---|---|
| Copy at task start | Generated for messages in `neomsgcp_copy.c`. You declare the message in the component description |
| Atomic group | You declare the group in the component description. The generated copy then uses a lock |
| Locks, barriers, atomic operations | `neo_BswSrv` in `NeoBswLib` |
| Lock of a BSW module | `SchM_Enter` and `SchM_Exit`. A header maps them to a lock |
| Counter pair, retry | A pattern in your own code |

The topic [Multicore and Variants](../../14_Multicore-and-Variants/README.md) explains the generated copies and the lock service.

##### Why the spinlock needs the interrupt lock

A task holds the spinlock. An interrupt of the **same** core comes and wants it too. It waits for the task, and the task waits for the end of the
interrupt. Nobody continues. (An AUTOSAR OS can return an error instead.) So lock the interrupts of the own core first, then take the spinlock. Release in the reverse order. If code needs
two spinlocks, all users must take them in the same order (SWS OS 7.9.29).

An OS resource works only on one core (7.9.22), and `SuspendOSInterrupts` stops only the own core (7.9.10).

##### `volatile` and the barrier

| | `volatile` | Memory barrier (`DMB` on Arm) |
|---|---|---|
| Who obeys | The compiler | The processor. The barrier function must stop the compiler too |
| Effect | Each access in the C code really happens, in the order of the `volatile` accesses | Accesses before it are visible to the other cores before the accesses after it |
| Does not give | An order for other cores, a complete group, a safe `x++` | A complete group, a safe `x++` |

- **Two tasks, or a task and an interrupt, on one core:** make the shared words `volatile`. No `DMB` is needed for normal RAM, because a core sees its own accesses in program order.
- **Two cores, data plus a "ready" flag:** the writer writes the data, then a barrier, then the flag. The reader reads the flag, then a barrier,
  then the data. Both sides need the barrier.
- **Data only used under a lock:** a correct lock contains the barriers. You need neither your own barrier nor `volatile`.

C11 has all this in `<stdatomic.h>`. In C99, use aligned `volatile` words and the barrier of your platform.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| A counter is wrong by one after hours | All writers of the counter | Lost update |
| Value and quality do not fit for one run | How is the group copied? | Torn group |
| Error only on two cores | Kind of lock | An interrupt lock does not stop the other core |
| Error only with optimisation | `volatile`, atomic type | The compiler keeps the value in a register |
| One core waits long | Length of the locked code, order of nested locks | Lock held too long, or a deadlock |
| Debugger and calculation show different values | Copy or original variable? | The task works with its copy |

#### 3. Worked Example

All names and numbers are invented.

**A. Lost update.** `FanDemo_nMove` counts the flap movements that are still open. The 20 ms task orders a movement. The 10 ms task on the same core has
the higher priority and reports a finished one.

| Step | 20 ms task | 10 ms task | Memory |
|---|---|---|---:|
| 1 | reads 4 | | 4 |
| 2 | | reads 4, writes 4 − 1 = 3 | 3 |
| 3 | writes 4 + 1 = 5 | | 5 |

One was added and one finished, so 4 is right. The number stays wrong until the next start.

**The cure: a counter pair.** Only the 20 ms task writes `FanDemo_ctOrder`. Only the 10 ms task writes `FanDemo_ctDone`. The open movements are the difference:
41 − 38 = 3. If the 10 ms task comes in the middle, the 20 ms task still calculates with 38, although 39 is right. It sees 3 instead of 2:
too high for a moment, never too low. A third reader must read `FanDemo_ctDone` **first**. In the other order, "done" can already be larger than the
old "order", and the unsigned difference becomes a huge number.

The difference also survives the overflow of the counters: 3 − 4,294,967,294 = **5** in unsigned 32-bit arithmetic. Never set one of the counters to 0 while the other side runs.

**B. Torn group.** Core X changes `FanDemo_rReq` from 300 (substitute value 30 %) to 800 (80 %) and the quality from "replacement" to "OK". It writes the quality first. Core Y
reads between the two writes: 300 with "OK". It believes that somebody requested 30 %.

**C. Retry with counter.** The writer makes the counter odd before the change and even after it. `d_r`, `d_q` and `seq` are `_Atomic uint32_t`.

```c
void Demo_Write(uint32_t r, uint32_t q)    /* exactly one writer */
{
    uint32_t s = atomic_load_explicit(&seq, memory_order_relaxed);
    atomic_store_explicit(&seq, s + 1u, memory_order_relaxed);  /* odd */
    atomic_thread_fence(memory_order_release);
    atomic_store_explicit(&d_r, r, memory_order_relaxed);
    atomic_store_explicit(&d_q, q, memory_order_relaxed);
    atomic_store_explicit(&seq, s + 2u, memory_order_release);  /* even */
}
```

```c
bool Demo_Read(uint32_t *r, uint32_t *q)   /* true: group is complete */
{
    uint32_t a = atomic_load_explicit(&seq, memory_order_acquire);
    *r = atomic_load_explicit(&d_r, memory_order_relaxed);
    *q = atomic_load_explicit(&d_q, memory_order_relaxed);
    atomic_thread_fence(memory_order_acquire);
    uint32_t b = atomic_load_explicit(&seq, memory_order_relaxed);
    return (a == b) && ((a & 1u) == 0u);
}
```

| Reader | Writer | Result |
|---|---|---|
| a = 20, reads 300 | | |
| | seq = 21, writes 800 and "OK", seq = 22 | |
| reads "OK", b = 22 | | 20 ≠ 22: try again |
| a = 22, reads 800 and "OK", b = 22 | | Equal and even: accept |

Limit the number of tries, for example to three, and then keep the last good group. A reader that interrupts the writer on the same core sees an odd counter at each try,
and waiting does not help.

**D. Old copy.** Core X publishes exactly every 10 ms. The task on core Y copies at its start and runs for 8 ms. The value was published at most 10 ms before the copy, so
at the end of the task it is at most 18 ms old.

**Which tool for FanDemo?**

| Data | Tool |
|---|---|
| `FanDemo_rReq` alone | Copy at task start |
| `FanDemo_rReq` with its quality, cores X and Y | Atomic group |
| Open flap movements, two tasks | Counter pair |
| Sum changed by tasks on both cores | Atomic operation, or spinlock with interrupt lock |

#### 4. Elsewhere

- **AUTOSAR:** implicit communication of the RTE gives a runnable a copy that does not change while it runs (SWS RTE 4.3.1.5.1). The `Bmc` library offers atomic
  operations and a thread fence.
- **Pack the group.** Two values of 16 bits fit into one 32-bit word. Request 800 and invented quality 9: 800 + 9 × 65,536 = 590,624. One write, one read, no lock. It needs one writer.
- **Linux** calls the retry pattern *seqlock*.

**Related**
- [03 · Signal quality and substitute values](03_signal_quality_and_substitute_values.md)
- [RTE and Legacy Processes](../../10_RTE-and-Legacy-Processes/README.md) · [Libraries](../../11_Basic-Software/16_Libraries/README.md)
- General: [Timing and Multicore](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
