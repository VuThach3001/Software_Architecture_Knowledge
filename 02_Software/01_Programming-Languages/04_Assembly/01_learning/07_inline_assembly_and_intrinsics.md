---
id: assembly-n-07-inline-assembly-and-intrinsics
title: Inline assembly and intrinsics
kind: tool
packages: [generated_intermediates, NeoBswLib]
sources:
  ref:
    - { title: "Using the GNU Compiler Collection (GCC 10.3)", section: "6.47.1 Basic Asm; 6.47.2 Extended Asm; 6.47.2.3 Output Operands; 6.47.2.6 Clobbers and Scratch Registers; 6.60.7 ARM C Language Extensions", url: "https://gcc.gnu.org/onlinedocs/gcc-10.3.0/gcc/Using-Assembly-Language-with-C.html" }
    - { title: "Arm C Language Extensions (ACLE)", section: "Memory barriers; Saturating intrinsics; Miscellaneous data-processing intrinsics; Special register intrinsics", url: "https://github.com/ARM-software/acle/blob/main/main/acle.md" }
    - { title: "CMSIS-Core (Cortex-M)", section: "Intrinsic Functions for CPU Instructions; Core Register Access", url: "https://arm-software.github.io/CMSIS_6/latest/Core/group__intrinsic__CPU__gr.html" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Inline assembly and intrinsics

### Cue Column
- When is inline assembly the right tool, and what do you try first?
- What are the four parts of an extended `asm` statement?
- What do `"=r"`, `"+r"`, `"r"` and `"=&r"` mean?
- When do you need `"cc"` and `"memory"`?
- What does `volatile` at an `asm` do, and what does it not do?
- How can a missing `&` give a wrong result without a warning?
- What is the difference between ACLE and CMSIS intrinsics?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["I need a special instruction"] --> B{"Can plain C<br/>produce it?"}
  B -->|"yes"| C["Write C, check<br/>the disassembly"]
  B -->|"no"| D{"Is there an<br/>intrinsic?"}
  D -->|"yes"| E["Use the intrinsic"]
  D -->|"no"| F{"One to three<br/>instructions?"}
  F -->|"yes"| G["Inline assembly<br/>in one small function"]
  F -->|"no"| H["Separate .s file"]
  classDef q fill:#fff3b0,stroke:#a89120
  classDef r fill:#d9f2d9,stroke:#4a8a4a
  class B,D,F q
  class C,E,G,H r
```
*Go from left to right only as far as you must. Each step gives the compiler less to check.*

An **intrinsic** looks like a function, but the compiler replaces it by one instruction. The compiler knows its types and effects, and it chooses the registers.

| Source | Examples | Header |
|---|---|---|
| ACLE, for Arm compilers | `__ssat`, `__dmb(15)`, `__clz`, `__arm_rsr("primask")` | `arm_acle.h` |
| CMSIS-Core, for Cortex-M | `__DMB()`, `__disable_irq()`, `__get_PRIMASK()`, `__LDREXW()` | device header |
| GCC built-ins | `__builtin_clz`, `__builtin_bswap32` | none |

ACLE describes what a compiler *may* offer. GCC 10.3 has `__ssat` but neither `__clz` nor `__rev`; look into the header of your compiler.

**Extended asm** has four parts, separated by colons:

```c
uint32_t low, high;
__asm__ ("umull %[lo], %[hi], %[a], %[b]"      /* template */
         : [lo] "=r" (low), [hi] "=r" (high)   /* outputs  */
         : [a] "r" (a), [b] "r" (b)            /* inputs   */
         : );                                  /* clobbers */
```

The compiler does not read the template. It only replaces the names by registers. All it knows about the effect is what you write in the lists.

| Constraint | Meaning |
|---|---|
| `"r"` | input, in a register that you must not change |
| `"=r"` | output; the old value is lost |
| `"+r"` | input and output |
| `"=&r"` | output written *before* all inputs are read: no shared register |
| `"i"` | constant known at compile time |
| clobber `"cc"` | the flags change |
| clobber `"memory"` | other memory is read or written: keep no variable in a register across it |

**`volatile`.** Without it, GCC may remove an `asm` whose outputs are not used, or move it out of a loop. An `asm` without outputs is always volatile. `volatile` does not stop the compiler from
moving *other* code around the statement. For this you need `"memory"`:

- `__asm__ volatile ("" ::: "memory")` is a barrier for the compiler and produces no instruction.
- `__asm__ volatile ("dmb" ::: "memory")` is a barrier for compiler and processor.

**Basic asm** has no colons: `__asm__ ("nop")`. It cannot use C variables. It is allowed outside a function and is the only safe form in a function with the attribute `naked`, where the compiler
writes no `push` and `pop`.

> [!WARNING]
> Never split a sequence that depends on flags, a register or a lock over two `asm` statements. The compiler may put its own instructions between them. Also never change SP in an `asm`.

#### 2. In the Reference Package
Its compiler is not GCC, but options make it accept GNU-style inline assembly, with `asm` as another name for `__asm__`, because strict C99 has no `asm`
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
Processor-specific steps are hidden behind names in headers for the core architecture.
One of them is `NEO_MAIN_STACK_INIT`, and the start-up barrier `neo_Main_SyncAllCores` uses memory barriers
([Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).
How each of them is written, as inline assembly or as an intrinsic, is to verify.

#### 3. Worked Example
![Animated figure: the same three instructions with and without early clobber; without it the input a is overwritten](assets/07_inline_assembly_and_intrinsics-early-clobber.svg)
*Left without `&`, right with it: the same text, another register, another result.*

**A missing `&`.** The task is `10 + a + b`:

```c
uint32_t r;
__asm__ ("mov %[r], #10\n\t"
         "add %[r], %[r], %[a]\n\t"
         "add %[r], %[r], %[b]"
         : [r] "=r" (r)                 /* wrong: must be "=&r" */
         : [a] "r" (a), [b] "r" (b));
```

GCC 10.3 with `-Os` gives, side by side:

| `"=r"` | `"=&r"` |
|---|---|
| `mov.w r0, #10` | `mov.w r3, #10` |
| `add r0, r0` | `add r3, r0` |
| `add r0, r1` | `add r3, r1` |
| result for (7, 3): **23** | result: **20** |

1. The compiler assumes that all inputs are read before an output is written.
2. So it may give `r` and `a` the same register, r0.
3. The first instruction overwrites `a` with 10. The second one adds 10 to itself.
4. There is no warning. In another function, with other registers, the same line can work.

**Plain C is often enough.** [inline.c](../02_example/07_inline_assembly_and_intrinsics/inline.c) has the upper half of a product twice. `high_asm` uses `umull`; `high_c` is
`(uint32_t)(((uint64_t)a * b) >> 32)`. Both become:

```text
umull  r1, r0, r0, r1
bx     lr
```

The C version is also correct on every other processor, and the compiler can calculate it in advance for constants.
Further results of the example: `__ssat(40000, 16)` = 32767, `__builtin_clz(0x00010000)` = 15, `__builtin_bswap32(0x12345678)` = `0x78563412`.

`__builtin_clz(0)` is undefined in C, although the instruction `clz` returns 32. An intrinsic has its own rules; read them.

#### 4. Elsewhere

| Compiler or language | Way |
|---|---|
| Clang | Same extended syntax, own assembler: it checks the template while compiling |
| Arm Compiler 5 | Own syntax `__asm { … }` (to verify) |
| C++ | `asm("…")` is part of the language; operands are an extension |
| Rust | `core::arch::asm!` with named operands |
| Linux kernel | Small inline functions per architecture, used through common names |

**Related**
- [05 Branches, conditions and loops](05_branches_conditions_and_loops.md) · [06 Calls, stack and AAPCS](06_calls_stack_and_aapcs.md) · [08 Exceptions, barriers and atomics](08_exceptions_barriers_and_atomics.md)
- [C: macro layers and compiler abstraction](../../01_C/01_learning/04_macro_layers_and_compiler_abstraction.md) · [C: volatile, const and qualifiers](../../01_C/01_learning/02_volatile_const_and_qualifiers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
