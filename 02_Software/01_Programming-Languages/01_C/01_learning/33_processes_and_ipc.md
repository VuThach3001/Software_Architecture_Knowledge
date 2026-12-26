---
id: c-n-33-processes-and-ipc
title: Processes and interprocess communication
kind: concept
packages: [NeoConf, generated_intermediates]
sources:
  ref:
    - { title: "POSIX.1-2017", section: "fork, exec, waitpid, pipe, mkfifo, mmap, shm_open, mq_open", url: "https://pubs.opengroup.org/onlinepubs/9699919799/" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsApplication] }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/iocNeeds.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Processes and interprocess communication

### Cue Column
- What does a process own that a thread does not?
- Why does `fork` return twice, and how does the code know which copy it is?
- Which three steps does a shell use to run a program?
- What is a zombie, and how do you avoid it?
- Why must unused pipe ends be closed?
- Pipe, message queue, shared memory or socket: how do you choose?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant P as Parent
    participant K as Kernel
    participant C as Child
    P->>K: pipe(fd), then fork()
    K-->>P: returns the child's PID
    K-->>C: returns 0
    P->>K: write(fd[1])
    K-->>C: read(fd[0]) gets the bytes
    P->>K: close(fd[1])
    K-->>C: read() returns 0: end of data
    C->>K: _exit(0)
    P->>K: waitpid()
    K-->>P: exit status of the child
```
*One `fork`, two running copies. The pipe existed before the `fork`, so both sides have its descriptors.*

**A process is a program being executed, plus its resources:** its own virtual address space, open files, a process id
(PID) and at least one thread. A wild pointer in one process cannot damage another; the MMU stops it. The price is
that sharing data needs help from the kernel. That help is *interprocess communication* (IPC).

**`fork` copies the caller.** Afterwards two processes continue behind the same call. Only the return value differs: 0 in the
child, the child's PID in the parent, −1 on error. The memory contents are equal but independent; a variable changed in one
stays unchanged in the other. The kernel copies a page only when somebody writes to it (*copy-on-write*), so `fork` is cheaper
than it sounds.

![After fork parent and child each have their own x. The child changes its copy to 9, the parent still prints 5.](assets/33_processes_and_ipc-fork.svg)
*One call, two returns. After `fork` each process has its own `x`, and `waitpid` collects the ended child (the PID is an example).*

**`exec` replaces the program.** `execvp("ls", argv)` loads another program into the *same* process. It returns only
if it fails. A shell uses all three steps: `fork`, then `exec` in the child, `waitpid` in the parent.

**`waitpid` collects the result.** A finished child stays in the process table as a *zombie* until its parent has
read its status. Test `WIFEXITED(status)` first, then use `WEXITSTATUS(status)`; only the lowest 8 bits of the exit code
arrive, so `exit(256)` looks like success. If the parent ends first, another process, usually PID 1, takes over the child.

**Ways to exchange data**

| Mechanism | Shape | Between | Good for |
|---|---|---|---|
| Pipe | Byte stream, one direction | Relatives (inherited descriptors) | Filter chains, `a \| b` |
| FIFO (named pipe) | The same, with a file name | Any processes on one machine | Simple connection by path |
| Message queue (`mq_open`) | Whole messages with priority | Any on one machine | Commands |
| Shared memory (`shm_open`, `mmap`) | Plain memory, no order | Any on one machine | Large data, lowest cost |
| Socket | Stream or messages, both directions | Also across machines | Services |
| Signal | Only a number | Any, with permission | Events ([note 34](34_signals.md)) |

A FIFO is often called bidirectional; portable code treats it, like a pipe, as one direction and uses two for a dialogue.
Older code has the System V versions (`msgget`, `shmget` with `ftok` keys); prefer the POSIX ones in new code.

**Pipe rules that prevent hanging programs**

- Close the ends you do not use. `read` returns 0 only when *every* write end is closed, also the copy in the reader itself.
- `read` may return fewer bytes than requested. A pipe has no message limits.
- Writes up to `PIPE_BUF` bytes (at least 512) are not mixed with those of other writers; larger ones may be.
- Writing without any reader raises `SIGPIPE`, which ends the program by default.

**Shared memory needs a lock.** It is fast because the kernel is not involved in each access, and that is why nobody
orders the accesses. Add a process-shared mutex or a semaphore. Never store pointers in it: the other process may
map the block at another address. Store offsets.

**Common mistakes**
- Text still in the `stdio` buffer at `fork` is printed twice. Call `fflush` before, and leave the child with `_exit`.
- `fork` in a program with several threads: only the calling thread exists in the child, and locks of the others stay locked.
  Call `exec` at once.
- `system()` with text from outside: the shell also executes what an attacker adds.

#### 2. In the Reference Package
Not used. The target has an operating system of the OSEK family: tasks instead of processes, all linked into one image
([Tasks, scheduling and preemption](../../../04_Operating-Systems/01_OS-Fundamentals/01_learning/01_tasks_scheduling_and_preemption.md)).
No program is loaded or copied at run time, so there is nothing to `fork`.

Two ideas have a counterpart. *OS-Applications* form the protection domains, each bound to one core
([OS-Applications per core](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)).
Data crosses their borders through the IOC of the OS, with generated functions for each channel
([Cross-core communication](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)).
Take care with the word: a *process* in that package is a C function called from a task, not an address space.

#### 3. Worked Example
**A parent sends four bytes to its child.** Full program: [pipe_child.c](../02_example/33_processes_and_ipc/pipe_child.c).
Not compiled yet: needs Linux.

```c
if (pid == 0) {
    (void)close(fd[1]);          /* or read() would never return 0 */
    _exit(child_main(fd[0]));
}
(void)close(fd[0]);
(void)write(fd[1], data, sizeof data);     /* 10, 20, 30, 40 */
(void)close(fd[1]);              /* end of data for the child */
```

1. After `fork` there are four descriptors: two in each process. Each side closes one.
2. The child adds up 10 + 20 + 30 + 40 = 100 and calls `read` again. It waits.
3. The parent closes its write end. That was the last one, so `read` returns 0 and the loop ends.
4. Without the child's `close(fd[1])`, one write end would stay open in the child itself: it would wait for its own data for ever,
   and the parent would wait for the child.

**Counting processes.** Three calls `fork(); fork(); fork();` in a row give $2^3 = 8$ processes, because each copy executes the
remaining calls too.

#### 4. Elsewhere

| System | New process | IPC |
|---|---|---|
| Windows | `CreateProcess`: no copy, starts a program directly | Pipes, file mappings, sockets |
| Python | `subprocess`, `multiprocessing` | `Queue`, `Pipe`, `shared_memory` |
| QNX | `posix_spawn`, `fork` | Message passing in the kernel |
| FreeRTOS, AUTOSAR Classic | None, only tasks | Queues; RTE and IOC |

`posix_spawn` joins `fork` and `exec` in one call and suits small systems without an MMU. C itself knows only `system()`,
which MISRA C:2012 forbids (Rule 21.8; since Amendment 2 Rule 21.21).

**Related**
- [34 Signals](34_signals.md) · [35 Threads](35_threads.md) · [37 Sockets](37_sockets.md)
- [Embedded Linux: IPC](../../../04_Operating-Systems/02_Embedded-Linux/06_IPC/README.md)

### Summary Section
(I write this part myself, from memory, after practising.)
