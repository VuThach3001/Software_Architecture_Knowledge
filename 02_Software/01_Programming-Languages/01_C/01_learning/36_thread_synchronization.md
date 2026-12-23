---
id: c-n-36-thread-synchronization
title: Thread synchronisation
kind: concept
packages: [NeoConf, NeoBswLib, Rte]
sources:
  ref:
    - { title: "POSIX.1-2017", section: "pthread_mutex_lock, pthread_cond_wait, pthread_mutexattr_setprotocol", url: "https://pubs.opengroup.org/onlinepubs/9699919799/" }
    - { title: "ISO C11 (draft N1570)", section: "5.1.2.4, 7.17", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsResource] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h" }
    - { package: Rte, path: "NeoConf/Rte/Rte/Rte_UserCfg.h" }
status: draft
---

# Cornell Notes

## Topic: Thread synchronisation

### Cue Column
- How can two correct `counter++` lines lose a count?
- Why does `volatile` not repair it?
- What exactly does a mutex protect: code or data?
- Why does `pthread_cond_wait` need a mutex and a `while` loop?
- Which rule prevents a deadlock with two locks?
- When is an atomic variable enough?
- What takes the place of mutex and condition variable on an ECU?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant A as Thread A
    participant M as counter in memory
    participant B as Thread B
    M-->>A: read 41
    M-->>B: read 41
    A->>M: write 42
    B->>M: write 42
    Note over M: two increments, one counted
```
*A lost update. `counter++` is three steps, and the second thread reads before the first has written.*

**Race condition and data race.** A *race condition* means that the result depends on timing. A *data race* is a precise term of the standard
(5.1.2.4): two threads access the same object, at least one writes, at least one access is not atomic, and nothing orders them. That is
undefined behaviour, not only a wrong number. Races are rare and depend on load, so a passed test proves little.

**`volatile` does not help.** It makes each read and write happen, but the three steps stay three steps, and it puts no
order on other data. Part 3 shows the loss in numbers.

| Tool | Use it for | Cost |
|---|---|---|
| Mutex | Several values that must fit together | Cheap when free, waiting when taken |
| Condition variable | Waiting until something is true | A sleep and a wake-up |
| Atomic variable | One counter or flag | Very small |
| Nothing shared | Best of all: each thread owns its data | None |

**Mutex.** Only one thread at a time holds it. It protects *data*, by agreement: if one place forgets the lock, the protection is gone
everywhere, also when that place only reads. Write next to each mutex which data belongs to it. Keep the locked section
short, make no slow call inside, and unlock on every path out, also in case of an error. Only the thread that locked may unlock.

**Condition variable.** It lets a thread sleep until another thread has changed the data. The pattern is always the same:

```c
pthread_mutex_lock(&lock);
while (count == 0u) {                    /* while, not if */
    pthread_cond_wait(&not_empty, &lock);
}
/* take one element, count-- */
pthread_mutex_unlock(&lock);
```

- `pthread_cond_wait` releases the mutex and falls asleep in one step, and holds the mutex again when it returns. Without this single step, a signal
  between test and sleep would be lost.
- The `while` is needed because a wake-up is only a hint: another thread may have been faster, and POSIX allows wake-ups without any signal.
- A condition variable remembers nothing. A signal without a waiting thread disappears; the truth is in the data.
- The other side changes the data *under the mutex*, then calls `pthread_cond_signal` (one waiter) or
  `pthread_cond_broadcast` (all). The call itself may come after the unlock.

**Deadlock.** Thread A holds lock 1 and wants lock 2, thread B holds 2 and wants 1: both wait for ever. The rule is one fixed order of locks for
the whole program. If that is impossible, use `pthread_mutex_trylock`, release everything when it fails, and start again. A normal
mutex that its owner locks a second time blocks too.

**Atomics.** `atomic_fetch_add(&n, 1)` is one indivisible step, and the default ordering also makes earlier writes visible
to a thread that reads the new value. Two atomics together are not atomic: a minimum and a maximum that must fit need a mutex.

**Priority inversion.** A low-priority thread holds the mutex, a high one waits for it, and a medium one keeps the low one from
running. POSIX offers `PTHREAD_PRIO_INHERIT` and `PTHREAD_PRIO_PROTECT` against it; `trylock` is no cure
([Priority inversion and ceiling](../../../04_Operating-Systems/01_OS-Fundamentals/01_learning/02_priority_inversion_and_ceiling.md)).

#### 2. In the Reference Package
The problem is the same, the tools differ:

| POSIX | AUTOSAR OS | Use there |
|---|---|---|
| Mutex, same core | Resource with priority ceiling | Standard resources, for tasks of one core |
| Mutex, between cores | Spinlock | The lock library `neo_BswSrv` offers locks that work across cores |
| Condition variable | Event of an extended task | None: no task waits, tasks are activated instead |
| – | Lock interrupts of this core | The usual protection inside the RTE, for short sections |

With the ceiling protocol a task never finds a resource taken, so two resources on one core cannot deadlock. Between cores the danger
is back, and the order rule applies again. The integrator header of a BSW module decides what its exclusive
area does: take a lock of the library or suspend the interrupts of its own core. Details:
[BSW distribution on multicore](../../../19_AUTOSAR/18_Timing-and-Multicore/01_learning/03_bsw_distribution_on_multicore.md),
[Multicore and the IOC](../../../04_Operating-Systems/03_RTOS/11_RTAOS/01_learning/07_multicore_and_ioc.md).

#### 3. Worked Example
**Two threads, one million increments each.** The program
[counter_race.c](../02_example/36_thread_synchronization/counter_race.c) counts in three ways at once. Five runs on a PC:

| Counter | Expected | Measured |
|---|---|---|
| `volatile long` | 2,000,000 | 1,997,164 to 1,999,647 |
| `long` under a mutex | 2,000,000 | 2,000,000 each time |
| `atomic_long` | 2,000,000 | 2,000,000 each time |

The volatile counter lost between 353 and 2,836 counts, less than 0.15 %. That is why such errors reach the field: the value looks right.

**Queue with waiting.** [blocking_queue.c](../02_example/36_thread_synchronization/blocking_queue.c) passes the numbers 1 to 100 through
4 slots, with one mutex and two condition variables, `not_empty` and `not_full`. The sum on the other side is 5,050 =
100 × 101 / 2, so nothing was lost or doubled.

To find races, build with `-fsanitize=thread` (GCC or Clang on Linux). It reports the two accesses even if the result was right.

#### 4. Elsewhere

| Environment | Mutual exclusion | Waiting |
|---|---|---|
| C11 `<threads.h>` | `mtx_lock` | `cnd_wait` |
| C++ | `std::lock_guard` unlocks by itself | `std::condition_variable` with a predicate |
| Java | `synchronized` | `wait`, `notify` |
| FreeRTOS | Mutex with priority inheritance | Queue, task notification |
| Rust | `Mutex<T>`: the data is inside the lock | `Condvar` |

MISRA C:2012 was written for C without threads; its Amendment 4 adds rules for them (to verify in the edition you use).

**Related**
- [35 Threads](35_threads.md) · [31 Stacks and queues](31_stacks_and_queues.md): a queue without a lock · [02 volatile, const and the other qualifiers](02_volatile_const_and_qualifiers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
