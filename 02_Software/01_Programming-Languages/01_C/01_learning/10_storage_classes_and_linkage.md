---
id: c-n-10-storage-classes-and-linkage
title: Storage classes and linkage
kind: concept
packages: [generated_intermediates, NeoAirMod]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.1, 6.2.2, 6.2.4, 6.5.3.2, 6.7.1, 6.7.9, 6.9, 6.9.2", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Options for Code Generation Conventions", url: "https://gcc.gnu.org/onlinedocs/gcc/Code-Gen-Options.html" }
    - { title: "MISRA C:2012", section: "Rules 8.4, 8.5, 8.7, 8.8, 8.9, 5.3" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
status: reviewed
---

# Cornell Notes

## Topic: Storage classes and linkage

### Cue Column
- What are scope, linkage and storage duration, and which question does each answer?
- What two different things does `static` do?
- When is a line with `extern` a declaration, and when a definition?
- What is a tentative definition, and what did GCC 10 change?
- How often is the initialiser of a `static` local variable executed?
- Why do `auto` and `register` hardly matter today?

### Notes Section

#### 1. Essence

Three properties of a variable are often mixed up:

| Property | Question | Possible answers |
|---|---|---|
| Scope (6.2.1) | Where in the source text can I use the name? | Block, file (from the declaration to the end) |
| Linkage (6.2.2) | Does the same name in another place mean the same object? | External: whole program · internal: this file · none |
| Storage duration (6.2.4) | How long does the object live? | Static: whole run · automatic: its block · allocated: `malloc` to `free` · thread |

The keyword and the *place* of the declaration decide together:

| Declaration | Scope | Linkage | Lifetime |
|---|---|---|---|
| `int a;` outside functions | File | External | Whole run |
| `static int b;` outside functions | File | Internal | Whole run |
| `static int c;` inside a function | Block | None | Whole run |
| `int d;` inside a function | Block | None | Until the block ends |

*Read the table by row: only the first variable can be reached from another file, only the last one disappears.*

**`static` has two jobs.** At file level it changes the *linkage*: the name stays private. Inside a function it changes the
*lifetime*: the value survives from call to call, while the name remains local. For functions it means "private to the file", see
[note 07](07_inline_and_static_functions.md).

**A `static` local is initialised once**, before the program starts, not at each call. The initialiser must
therefore be a constant (6.7.9). Without one, every object with static storage duration starts at zero. An automatic variable starts with
an *indeterminate* value, and with an initialiser it is set again each time the declaration is reached.

![Three calls of a function: the static counter reaches 3, the automatic variable is 1 each time.](assets/10_storage_classes_and_linkage-static-local.svg)
*The static counter keeps its value between the calls. The automatic variable starts again each time.*

Static objects are placed in `.data` or `.bss`, fixed by the linker. They are not on the heap, although some courses say so.
A function with a static local is *not reentrant*: two tasks or a task and an interrupt that call it share one variable.

**`extern` says "defined elsewhere".**

```c
/* speed.h */  extern uint16_t speed_kmh;     /* declaration: type and name   */
/* speed.c */  uint16_t speed_kmh = 0u;       /* definition: reserves memory  */
```

Any number of declarations, exactly one definition (6.9). The declaration belongs in the header, and `speed.c` includes this header too, so
that the compiler compares both. For function prototypes `extern` is the default and changes nothing.

A trap: `extern int x = 3;` at file level *is* a definition, because it has an initialiser. In a header it causes "multiple definition"
errors.

**Tentative definitions.** `int count;` at file level without an initialiser is a tentative definition (6.9.2). If the file has no other
definition, it acts like `int count = 0;`. If two files contain it, the standard gives no guarantee. Older Unix compilers merged them
silently (`-fcommon`): two modules that both used `count` shared one variable without knowing it. GCC 10 made
`-fno-common` the default, and the linker now reports the clash.

**Shadowing.** A name in an inner block hides the same name outside. This is legal and usually a mistake; `-Wshadow` reports it.

**The two quiet keywords**

- `auto` is what a local variable is anyway. In C++ it means something else (deduce the type), and C23 adopts a similar meaning. Do not write it.
- `register` once asked for a CPU register. Modern compilers decide on their own; what remains is one rule: you may not take the
  address with `&` (6.5.3.2).

**Use the smallest scope that works.** Prefer a local variable, then a `static` local or file-level `static`, and an external variable only if a
function interface costs too much. A global can be changed by every file, which makes errors hard to find, and it needs protection
when interrupts or tasks share it.

#### 2. In the Reference Package
- Much of the application data has external linkage. The generated data headers have
  plain `extern` lines for variables and `extern const` lines for constants; the definitions are all in one generated file
  ([Calibration and measurement data code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/06_calibration_and_measurement_data_code.md)).
- Private state of a legacy component, such as `NeoEGRClgLP_Mon`, is `static` and stands in its `_priv.h` header
  ([Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md)).
- The compiler runs with `--no_commons`, so each tentative definition gets its own storage, and with `-Wshadow`. The options `-globalcheck` and `-argcheck` let the
  linker compare declarations across files, which plain C does not require
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).

#### 3. Worked Example
[main.c](../02_example/10_storage_classes_and_linkage/main.c) and
[trip.c](../02_example/10_storage_classes_and_linkage/trip.c) contain all four kinds. `trip.c` has:

```c
uint32_t trip_total_m = 0u;          /* external linkage            */
static uint32_t turn_length_m = 2u;  /* internal linkage            */
/* in Trip_AddWheelTurn(): */
static uint32_t turns;               /* no linkage, whole lifetime  */
```

`nm trip.o` shows what the linker sees (GCC 13, no optimisation):

| Symbol | Letter | Meaning |
|---|---|---|
| `Trip_AddWheelTurn` | `T` | Code, visible |
| `trip_total_m` | `B` | `.bss`, visible: a zero initialiser needs no flash |
| `turn_length_m` | `d` | `.data`, private (lower case) |
| `turns.0` | `b` | `.bss`, private; the compiler adds a number to keep the name unique |

- `main.c` has its own `static uint32_t turns`. There is no conflict: after 12 turns, the program prints a total of 20 m and an own
  counter of 12.
- `nm main.o` lists `trip_total_m` with `U`, undefined: the linker fills in the address.
- Compiled for a Cortex-M4 with `-Os`, `turn_length_m` vanishes. The compiler sees every use of a `static` variable, notices that nobody
  writes it, and puts the 2 into the code. With external linkage it could not do that.

#### 4. Elsewhere

| Language | Private to the file or module | Lives through calls |
|---|---|---|
| C++ | `static` or unnamed `namespace` | `static` local, initialised at the first call |
| Rust | Default; `pub` makes it visible | `static`, `unsafe` or atomic to change it |
| Python | Convention `_name` | Module variable |
| C11 threads | — | `_Thread_local`: one object per thread |

MISRA C:2012: a compatible declaration must be visible at an external definition (8.4), in one file only (8.5), no external linkage for what one
file uses (8.7, advisory), `static` on every internal declaration (8.8), block scope if one function uses an object (8.9, advisory), no
shadowing (5.3).

**Related**
- [07 Inline and static functions](07_inline_and_static_functions.md) · [09 Multi-file programs and make](09_multi_file_programs_and_make.md) · [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md)
- [Linker and linker scripts](../../../05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md)

### Summary Section
(I write this part myself, from memory, after practising.)
