---
id: c-n-23-debugging-with-gcc-and-gdb
title: Debugging with GCC and GDB
kind: tool
packages: [binaries, generated_intermediates, NeoBswLib]
sources:
  ref:
    - { title: "GDB manual", section: "Stopping and Continuing; Examining the Stack; Examining Data; Remote Debugging", url: "https://sourceware.org/gdb/current/onlinedocs/gdb/" }
    - { title: "GCC manual", section: "Options for Debugging Your Program", url: "https://gcc.gnu.org/onlinedocs/gcc/Debugging-Options.html" }
  code:
    - { package: binaries, path: "_bin/neobuild" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler] }
status: reviewed
---

# Cornell Notes

## Topic: Debugging with GCC and GDB

### Cue Column
- What does `-g` add, and does it change the program?
- Why do variables show `<optimized out>` and functions vanish from the backtrace?
- Which four commands do you type first after a crash?
- How do you find out who overwrites a variable?
- What is a core dump, and what do you need besides it?
- Which bugs do sanitizers and Valgrind find that a debugger does not?
- How does the same GDB debug a microcontroller?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    B{"What do you see?"}
    B -->|"crash"| C["run in gdb: bt, frame, print<br/>or open the core dump"]
    B -->|"wrong value"| W["breakpoint with a condition,<br/>or watch the variable"]
    B -->|"hangs"| H["interrupt with Ctrl+C, then bt"]
    B -->|"changes from run to run"| S["sanitizers, Valgrind"]
```
*Choose the tool by the symptom. In every case, first make the error repeatable, and make the input as small as
possible.*

**Build for debugging.** `-g` stores debug information in the object file: which address belongs to which source line,
the types, and where each variable lives. It does not change the machine code; the executable is larger on disk only.
So ship a stripped program, but **keep the unstripped file of every release**. Without it, an address from the field
says nothing.

| Options | Use |
|---|---|
| `-g -O0` | Every variable visible, each line executed in order; slow, large |
| `-g -Og` | Light optimisation that respects debugging |
| `-g -O2` | The real product; lines jump, values are missing |
| `-g3` | Also macros, for `print SOME_MACRO` |

With optimisation, a variable can live in a register for a few instructions only, hence `<optimized out>`. Inlined
functions have no frame of their own. If a bug disappears at `-O0`, suspect undefined behaviour or timing, not the
compiler.

![A program crashes on a null pointer. gdb shows the call stack and the pointer, the cause is a missing check.](assets/23_debugging_with_gcc_and_gdb-backtrace.svg)
*Three commands lead from the crash to the cause: `run`, `bt` and `print`.*

**The commands you need every day**

| Command | Effect |
|---|---|
| `break file.c:42`, `break f if n > 9` | Stop at a line or function, also with a condition |
| `run args`, `continue` | Start, go on |
| `next`, `step`, `finish` | One line; one line into a call; until the function returns |
| `bt`, `frame 2`, `up` | Show the call stack; choose a frame |
| `print x`, `print *p`, `print arr` | Show a value in the chosen frame |
| `info locals`, `info registers`, `x/16xb p` | Locals; CPU registers; 16 bytes of memory in hex |
| `watch x` | Stop when `x` *changes*, wherever that happens |
| `set var x = 0` | Change a value and try a repair without a new build |

**After a crash** work in this order: `bt` (where?), `frame N` for the first frame of *your* code, `info locals` (with
which values?), then ask where the bad value came from. The crash line is often only the victim.

**Batch mode.** `gdb -batch -ex run -ex bt ./prog` runs commands without a dialogue: good for CI and for a bug report.

**Core dumps (Linux, Unix).** When a signal such as `SIGSEGV` ends a process, the kernel can save its memory and
registers. Enable it with `ulimit -c unlimited`; the name and place depend on `/proc/sys/kernel/core_pattern`, and
many distributions hand the dump to `systemd-coredump` (`coredumpctl gdb`). Open it with `gdb ./prog core` and use
`bt` and `print` as usual. You can look, but not continue. The program file must be from exactly the same build.

**Tools that find the cause, not the symptom.** A write past an array often crashes much later, or never.
`-fsanitize=address,undefined` adds checks to the program and reports the *first* bad access at the place where it
happens; the program runs about two times slower. Valgrind's Memcheck needs no rebuild and also reports uninitialised
values, but is far slower. Both are at home on Linux; the MinGW GCC used here ships without the sanitizer libraries.

**Printing.** Trace output behind a switch ([note 22](22_conditional_compilation_and_checks.md)) stays useful where
stopping is not allowed: motors, communication, real time. But it changes the timing, so it can hide the bug.

**On a microcontroller** GDB talks to a *GDB server* (OpenOCD, J-Link, pyOCD) that drives the debug probe: `target
extended-remote :3333`, then `load`, `break`, `continue`. Two differences matter. Code in flash needs *hardware*
breakpoints, and a core has only a few of them. And a stopped core does not stop the world: a watchdog or a bus
partner may time out.

#### 2. In the Reference Package
- The deliverable ELF contains the debug information, and two Green Hills debugger files (`.dla`, `.dnm`) lie
  next to it ([From sources to a flashable image](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)).
- The compiler gets `-g -dwarf2` *together with* full optimisation, so debugging is done on the real, optimised code.
  Other flags make the source paths in the debug data relative ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
- The counterpart of a core dump is the trap log: registers and call stack are saved across the reset, and the map
  file turns the addresses into names ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)).

#### 3. Worked Example
[lookup_crash.c](../02_example/23_debugging_with_gcc_and_gdb/lookup_crash.c) prints two limits and dies. Built with
`-g -O0`, GDB 13.2, output shortened:

```text
$ gdb -batch -ex run -ex bt -ex "print e" -ex "print id" ./lookup_crash
id 1: limit 100
id 2: limit 250
Thread 1 received signal SIGSEGV, Segmentation fault.
0x00007ff683861520 in limit_of (id=3) at lookup_crash.c:32
#0  0x00007ff683861520 in limit_of (id=3) at lookup_crash.c:32
#1  0x00007ff683861549 in main () at lookup_crash.c:38
$1 = (const Entry *) 0x0
$2 = 3
```

`e` is a null pointer, and `id` is 3. The table has 1, 2 and 4: the lookup found nothing, and `limit_of` did not
check. The same crash at `-O2` shows only `main () at lookup_crash.c:38`, because both functions were inlined.

**Who changed my variable?** A struct holds `int samples[4]` and then `int state`, which should stay 1 but becomes 40.
After a stop in `main`:

```text
(gdb) watch dev.state
(gdb) continue
Old value = 1
New value = 40
0x00007ff62d1714dd in fill (n=5) at watch.c:5
(gdb) print i
$1 = 4
```

The loop in `fill` writes `samples[4]`, one element too far. Without the watchpoint you would search every use of
`state`, and not one of them is wrong.

#### 4. Elsewhere

| Environment | Debugger |
|---|---|
| Clang, macOS | LLDB: same ideas, `bt` and `print` work too |
| Windows, MSVC | Visual Studio, WinDbg with `.pdb` files and minidumps |
| Automotive targets | Commercial debuggers with trace hardware, for example Lauterbach TRACE32 |
| Record and replay | `rr` on Linux: run backwards from the crash |

**Related**
- [24 Profiling and static analysis](24_profiling_and_static_analysis.md) · [34 Signals](34_signals.md) · [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md)
- [Object files, ELF, map and hex](../../../05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md)

### Summary Section
(I write this part myself, from memory, after practising.)
