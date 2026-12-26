---
id: c-n-35-threads
title: Threads
kind: concept
packages: [NeoConf]
sources:
  ref:
    - { title: "POSIX.1-2017", section: "2.9 Threads; pthread_create, pthread_join, pthread_detach", url: "https://pubs.opengroup.org/onlinepubs/9699919799/functions/V2_chap02.html" }
    - { title: "ISO C11 (draft N1570)", section: "5.1.2.4, 7.26", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTask, OsTaskPriority, OsTaskActivation] }
status: reviewed
---

# Cornell Notes

## Topic: Threads

### Cue Column
- What do the threads of a process share, and what does each have for itself?
- How do you pass several arguments to a thread, and how long must they live?
- What does `pthread_join` give you besides the result?
- What happens to the other threads when `main` returns?
- When do you detach a thread?
- How many times faster can four cores make a program?
- How does an AUTOSAR task differ from a thread?

### Notes Section

#### 1. Essence

| | Shared by all threads of a process | Own copy per thread |
|---|---|---|
| Memory | Globals, `static` data, heap, code | Stack, registers, `_Thread_local` variables |
| System | Open files, current directory, signal handlers | Thread id, signal mask, `errno`, priority |

**A thread is a second flow of control in the same program.** Starting one is cheaper than starting a process, and data
needs no copying: a pointer is valid in every thread. The same fact is the danger. A wild pointer in one thread damages
all of them, and two threads that use the same variable need rules ([note 36](36_thread_synchronization.md)).

![A second thread sums one half of an array while the main thread sums the other half. Join waits and the results are added: 21.](assets/35_threads-shared-and-own.svg)
*Both threads read the same array, but each has its own stack. `pthread_join` is the point where the results are safe to use.*

**What threads are good for**
- *Waiting without stopping:* one thread waits for the network while another serves the user.
- *Using several cores:* split a calculation into independent parts.

They do not make a program faster by themselves. If a share $p$ of the work can run in parallel on $n$ cores, the gain is at most

$$S = \frac{1}{(1 - p) + p / n}$$

With $p = 0.9$ and four cores that is 3.1, and never more than 10 with any number of cores (Amdahl's law). Creating a
thread costs time too, so programs with many small jobs keep a *pool* of threads and give them work through a queue.

**Life of a thread**

```mermaid
stateDiagram-v2
    [*] --> Running: pthread_create
    Running --> Ended: return or pthread_exit
    Ended --> [*]: pthread_join reads the result
    Running --> Detached: pthread_detach
    Detached --> [*]: resources freed at the end
```
*Every thread needs exactly one of the two: a join or a detach. Otherwise its stack and result stay allocated.*

```c
int pthread_create(pthread_t *id, const pthread_attr_t *attr,
                   void *(*start)(void *), void *arg);
int pthread_join(pthread_t id, void **result);
```

- **Start.** The new thread runs `start(arg)`. Which thread runs first is open; it may finish before `pthread_create`
  returns.
- **Arguments.** There is one `void *`. For more values pass the address of a structure. It must stay valid and unchanged as long as the
  thread reads it: use one structure per thread.
- **Result.** `return` hands back a `void *`. Never return the address of a local variable; its stack is gone. Writing the result into the
  argument structure is simpler.
- **Join** waits for the end *and* orders memory: everything the thread wrote is visible afterwards, without a lock.
- **Errors.** The functions *return* the error number. They do not set `errno`, so `perror` prints nonsense; use `strerror(err)`.
- **Detach** a thread whose end interests nobody. It can never be joined afterwards.

**The end of `main` ends everything.** Returning from `main` is like calling `exit`: the process ends, and all threads stop wherever they
are. They are *not* joined automatically. If `main` should go away while others continue, it calls `pthread_exit`.

**Stack size.** Each thread has a stack of fixed size; the default differs between systems (8 MiB is usual on desktop
Linux, much less elsewhere). Large local arrays or deep recursion overflow it. Set it with
`pthread_attr_setstacksize` if you know the need.

**Thread-safe functions.** A function is thread-safe if several threads may call it at the same time. Functions with a hidden
`static` buffer are not: `strtok`, `localtime`, `asctime`. POSIX has versions with an extra argument, `strtok_r` and
`localtime_r`. `pthread_once` runs an initialisation exactly once, whoever comes first.

> [!NOTE]
> `pthread_t` is an opaque type, a number on Linux and possibly a structure elsewhere. Compare two ids with
> `pthread_equal`, and do not print them with `%d`.

#### 2. In the Reference Package
No threads, but *tasks* of the AUTOSAR OS. They are fixed in the configuration, not created at run time:

| | POSIX thread | Task there |
|---|---|---|
| Created | At run time, any number | In the configuration, all known at build time |
| Life | Often a loop that blocks | Starts, runs to the end, is activated again; none ever waits for an event |
| Stop until something happens | Condition variable, `read` | Not possible inside a task: the next activation does it |
| Core | Any, the kernel moves it | Fixed |
| Order | Mostly fair sharing | Highest priority runs |

Sources and details:
[Tasks, scheduling and preemption](../../../04_Operating-Systems/01_OS-Fundamentals/01_learning/01_tasks_scheduling_and_preemption.md) and
[OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md).

#### 3. Worked Example
**Adding 1 to 1,000 with four threads.** Each thread gets its own range and its own place for the result, so no lock is needed. From
[parallel_sum.c](../02_example/35_threads/parallel_sum.c):

```text
thread 0:    1.. 250 -> 31375
thread 1:  251.. 500 -> 93875
thread 2:  501.. 750 -> 156375
thread 3:  751..1000 -> 218875
total 500500
```

Check by formula: 1,000 × 1,001 / 2 = 500,500. For such a small sum the threads cost more than they save; the point is the pattern.

**The classic mistake** is to pass the address of the loop counter:

```c
for (int i = 0; i < 4; i++) {
    pthread_create(&t[i], NULL, print_number, &i);   /* WRONG */
}
```

All threads get the *same* address, and `main` changes the value meanwhile. In four test runs the threads printed `4 4 4 4` each time instead
of 0 to 3. After the loop `i` does not even exist any more, so the behaviour is undefined. Cure: an array with one
argument per thread.

#### 4. Elsewhere

| Environment | Start and wait |
|---|---|
| C11 `<threads.h>` | `thrd_create`, `thrd_join`; optional, and missing in some libraries (`__STDC_NO_THREADS__`) |
| C++11 | `std::thread`, `join()`; `std::jthread` joins by itself (C++20) |
| Windows | `CreateThread`, `WaitForSingleObject` |
| FreeRTOS | `xTaskCreate`; a task must never return |
| Python | `threading`; in the standard build only one thread runs Python code at a time |

With GCC, build and link with `-pthread`.

**Related**
- [36 Thread synchronisation](36_thread_synchronization.md) · [33 Processes and IPC](33_processes_and_ipc.md) · [25 Double and void pointers](25_double_and_void_pointers.md) · [26 Function pointers and callbacks](26_function_pointers_and_callbacks.md)
- [Embedded Linux: threading](../../../04_Operating-Systems/02_Embedded-Linux/05_Threading-Parallelism/README.md)

### Summary Section
(I write this part myself, from memory, after practising.)
