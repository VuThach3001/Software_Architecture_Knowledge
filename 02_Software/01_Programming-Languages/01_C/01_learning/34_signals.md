---
id: c-n-34-signals
title: Signals
kind: concept
packages: [NeoBswLib, NeoConf]
sources:
  ref:
    - { title: "POSIX.1-2017", section: "2.4 Signal Concepts; sigaction, sigsuspend, sigprocmask", url: "https://pubs.opengroup.org/onlinepubs/9699919799/functions/V2_chap02.html" }
    - { title: "ISO C11 (draft N1570)", section: "7.14", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "MISRA C:2012", section: "Rule 21.5" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsIsr] }
status: reviewed
---

# Cornell Notes

## Topic: Signals

### Cue Column
- Where does a signal come from, and what are the three possible reactions?
- Which two signals can no program catch or ignore?
- Why is `printf` in a signal handler a bug, even if it seems to work?
- Why is the flag `volatile sig_atomic_t`, and what may you do with it?
- Why is `sigaction` better than `signal`?
- How do you wait for a signal without missing it?
- What do signal handlers and interrupt routines have in common?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Source<br/>Ctrl-C, kill(), alarm(),<br/>CPU fault"] --> P["Pending"]
    P -->|"blocked by the mask"| P
    P -->|"delivered"| D{"Reaction"}
    D --> A["Default:<br/>mostly terminate"]
    D --> I["Ignore: SIG_IGN"]
    D --> H["Own handler,<br/>then continue"]
```
*A signal is a number that the kernel delivers to a process. While it is blocked it waits, and several of the same kind melt into one.*

**A signal is a software interrupt for a process.** The kernel stops the normal flow, runs the handler and then continues where
it stopped. It carries almost no data, only its number.

| Signal | Cause | Default |
|---|---|---|
| `SIGINT`, `SIGTERM` | Ctrl-C; polite request to end | Terminate |
| `SIGKILL`, `SIGSTOP` | Forced end; forced pause | Cannot be changed |
| `SIGSEGV`, `SIGFPE`, `SIGILL` | Bad memory access; arithmetic error; bad instruction | Terminate with core dump |
| `SIGABRT` | `abort()`, a failed `assert` | Terminate with core dump |
| `SIGALRM` | Timer of `alarm()` has expired | Terminate |
| `SIGPIPE` | Write to a pipe or socket nobody reads | Terminate |
| `SIGCHLD` | A child has ended | Ignore |

Use the names, never the numbers: several numbers differ between systems. `SIGFPE` in spite of its name mostly means an *integer*
division by zero. `raise(sig)` sends to yourself, `kill(pid, sig)` to another process. Neither means "end": if a
handler is installed, the program continues after it. Only `SIGKILL` and `SIGSTOP` cannot be caught or ignored. `SIGABRT` *can* be
caught, but `abort()` still ends the program when the handler returns.

**The handler runs at any point,** also in the middle of `malloc` or `printf`. If the handler then calls the same function,
it meets half-changed internal data: deadlock or corruption. Therefore only *async-signal-safe* functions are allowed. POSIX
lists them (2.4.3):

| Allowed | Not allowed |
|---|---|
| `write`, `read`, `close`, `_exit`, `kill`, `sem_post`, `waitpid` | `printf`, `malloc`, `free`, `exit`, `syslog`, `pthread_mutex_lock` |

If a handler calls something that may change `errno`, it saves `errno` first and restores it at the end.

![Ctrl-C interrupts the loop. The handler sets stop to 1 and returns, the loop sees the flag and ends cleanly.](assets/34_signals-flag.svg)
*The handler does one thing: it sets the flag. All the real work happens in the main loop.*

**The safe pattern: set a flag, return.** The type is `volatile sig_atomic_t`. `sig_atomic_t` is read and written in one piece;
`volatile` makes the main loop read it again each time. The guarantee covers a plain read and a plain write, not
`flag++`. The range may be as small as −127 to 127. It is for a handler and the code it interrupts, *not* for two threads.

**Install with `sigaction`.** The behaviour of the older `signal()` differs between systems: on some, the reaction falls
back to the default after the first signal. `sigaction` says exactly what happens:

- `sa_handler`: the function, `SIG_IGN` or `SIG_DFL`.
- `sa_mask`: a *set* (`sigset_t`) of more signals to hold back while the handler runs. The signal itself is held back anyway.
- `sa_flags`: `SA_RESTART` restarts many interrupted system calls; without it they fail with `EINTR`, and your code must expect that.

**Signals are not counted.** If three `SIGUSR1` arrive while it is blocked, the handler normally runs once. So a `SIGCHLD`
handler must collect children in a loop: `while (waitpid(-1, NULL, WNOHANG) > 0) {}`.

**Common mistakes**
- `while (!flag) pause();` loses a signal that arrives between test and `pause`, and sleeps for ever. Part 3 shows the cure.
- Returning from a `SIGSEGV` handler after a real fault: undefined; at best the same fault comes again.
- `signal()` or `sigprocmask` in a program with threads. Use `pthread_sigmask`, block the signals everywhere and let one thread wait with
  `sigwait`; that thread may then call any function.

#### 2. In the Reference Package
Not used: signals belong to processes, and the target has none. The nearest relatives are interrupts and traps, and the
rule about handlers returns in stricter form:

- A category 1 interrupt routine may call only the six OS services that lock and unlock interrupts
  ([Tasks, ISRs and resources](../../../04_Operating-Systems/03_RTOS/11_RTAOS/01_learning/04_tasks_isrs_resources.md)).
- A processor fault does not end one program; it leads to a reset. Before that, `neo_TrapLog_Handler` saves registers and call
  stack, the most important data first
  ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)).

#### 3. Worked Example
**Stop cleanly on Ctrl-C.** Full program: [clean_stop.c](../02_example/34_signals/clean_stop.c). Not compiled yet: needs Linux.

```c
static volatile sig_atomic_t stop_signal = 0;
static void on_stop(int sig) { stop_signal = sig; }

/* in main, after sigaction() and sigprocmask(SIG_BLOCK, &blocked, &previous) */
while (stop_signal == 0) {
    (void)sigsuspend(&previous);     /* unblock and wait in one step */
}
printf("signal %d: closing files, bye\n", (int)stop_signal);
```

| Moment of Ctrl-C | With `pause()` | With block and `sigsuspend()` |
|---|---|---|
| Before the test | Flag seen, loop ends | Pending, delivered in `sigsuspend`, loop ends |
| Between test and wait | Handler runs, then `pause` sleeps: **lost** | Pending, `sigsuspend` returns at once |
| While waiting | Loop ends | Loop ends |

`printf` is correct here because it runs in `main`, not in the handler.

#### 4. Elsewhere

| Environment | Same idea |
|---|---|
| Microcontroller | Interrupt; mask register instead of signal mask; set a flag, let a task do the work |
| Linux | `signalfd`: read signals like a file, together with sockets in `poll` |
| Windows | Only the few signals of ISO C; `SetConsoleCtrlHandler` for Ctrl-C |
| Python | The handler runs later, between two instructions of the interpreter |

ISO C itself has only `signal`, `raise` and six signals (7.14). MISRA C:2012 Rule 21.5 forbids `<signal.h>`.

**Related**
- [02 volatile, const and the other qualifiers](02_volatile_const_and_qualifiers.md) · [17 Jumps, goto and setjmp](17_jumps_goto_and_setjmp.md) · [33 Processes and IPC](33_processes_and_ipc.md) · [35 Threads](35_threads.md)

### Summary Section
(I write this part myself, from memory, after practising.)
