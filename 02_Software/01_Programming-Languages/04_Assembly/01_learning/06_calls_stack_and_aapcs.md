---
id: assembly-n-06-calls-stack-and-aapcs
title: Calls, stack and AAPCS
kind: concept
packages: [NeoOs, generated_intermediates]
sources:
  ref:
    - { title: "Procedure Call Standard for the Arm Architecture (AAPCS32, 2026Q3)", section: "Core registers; The Stack; Subroutine Calls; Result Return; Parameter Passing; VFP and SIMD vector Register Arguments", url: "https://github.com/ARM-software/abi-aa/blob/main/aapcs32/aapcs32.rst" }
    - { title: "ARMv7-M Architecture Reference Manual (Arm DDI 0403D)", section: "A7.7.98 POP; A7.7.99 PUSH; B1.4.1 The SP registers", url: "https://developer.arm.com/documentation/ddi0403/latest" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_MultiStackTrace.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Calls, stack and AAPCS

### Cue Column
- In which registers do arguments and results travel?
- Which registers may a function destroy, and which must it give back?
- Where is the fifth argument?
- Why is one register skipped before a 64-bit argument?
- Why must SP be a multiple of 8 at a call?
- What does `pop {r4, pc}` do?
- How do you find the caller by hand on a stack?

### Notes Section

#### 1. Essence
The hardware only knows `bl` (put the return address into LR, jump). Everything else is an agreement, the **AAPCS32**. It lets C, assembly and libraries of different compilers call each other.
It is the same for the M and the R profile.

| Register | Role | After a call |
|---|---|---|
| r0–r3 | Arguments 1 to 4; result in r0 (64 bits: r0 and r1) | destroyed |
| r4–r8, r10, r11 | Local variables | unchanged |
| r9 | Platform decides, often a local variable | platform rule |
| r12 (IP) | Scratch; the linker may use it between caller and function | destroyed |
| SP | Stack pointer | unchanged |
| LR | Return address | destroyed |
| Flags N, Z, C, V | – | undefined |
| s0–s15 | Float arguments and scratch (hard-float variant) | destroyed |
| s16–s31 | Float locals | unchanged |

So a function that uses r4 must save it first. A function that calls another one must save LR first. A **leaf function** calls nobody and often needs no stack at all.

**Arguments**
1. Fill r0 to r3 from left to right.
2. A 64-bit value (`uint64_t`, `double`) takes an even register and the next one: r0:r1 or r2:r3. A register before it can stay empty.
3. What does not fit goes onto the stack. The first of these lies at the address in SP.
4. A structure larger than 4 bytes is returned in memory. The caller passes the address of the place as a hidden first argument in r0.

`f(uint32_t a, uint64_t b)` therefore uses r0 and r2:r3. With the 64-bit value first, `f(b, a)` uses r0:r1 and r2 and leaves r3 for one more argument.

**The stack** is *full descending*: it grows to lower addresses, and SP points to the last stored word.

![Animated figure: push, filler, call and pop in the function sum_with, with the stack pointer moving](assets/06_calls_stack_and_aapcs-stack-frame.svg)
*High addresses at the top. Orange belongs to the caller, blue to the function. The addresses are from the example below.*

`push {r4-r7, lr}` stores five words; r4 lands at the lowest address. `pop {r4-r7, pc}` restores four registers and loads the saved LR directly into PC: restore and return in one instruction.

**Alignment.** SP must always be a multiple of 4, and a multiple of 8 at every call between separately compiled functions. An odd number of pushed registers therefore needs 4 bytes of filler, by `sub sp, #4` or one register more.

> [!WARNING]
> Code with a wrong SP alignment seems to work. It fails where the called function relies on it, for example with `va_arg` for a `double`, which looks for it at a multiple of 8.

**A pattern for your own function**

```asm
        .global work
        .type   work, %function
work:   push    {r4, lr}                @ two registers: 8 bytes, aligned
        mov     r4, r0                  @ keep the argument over the call
        bl      helper
        adds    r0, r0, r4
        pop     {r4, pc}
        .size   work, . - work
```

**Finding the caller by hand.** Read the disassembly of the function that stopped. Count the bytes of its `push` and `sub sp`. Add them to SP: the word just below the result is the saved LR if LR was pushed
last in the list. Subtract 1, look it up ([note 02](02_reading_disassembly_and_map.md)) and repeat for that function. Debuggers do the same with the unwind information.

#### 2. In the Reference Package
- A compiler option keeps the stack of non-leaf functions on 8-byte boundaries, as the AAPCS asks
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
- `neo_OsMeasmt_MultiStackTrace.c` measures how deep the stacks grow: it writes a known word at fixed places and looks later which ones were overwritten
  ([Runtime and stack measurement](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md)). Every `push` of this note adds to that depth.
- The trap log keeps SP, LR and a call stack, the raw material for the search above
  ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)).

#### 3. Worked Example
[calls.s](../02_example/06_calls_stack_and_aapcs/calls.s) is called from C in [main.c](../02_example/06_calls_stack_and_aapcs/main.c).

**Six arguments.** The compiler prepares `sum6(1, 2, 3, 4, 5, 6)`:

```text
10a:  movs  r3, #5
10c:  movs  r2, #6
10e:  strd  r3, r2, [sp]       ; arguments 5 and 6 to SP and SP + 4
114:  movs  r3, #4             ; then r3 to r0
116:  movs  r2, #3
11a:  movs  r0, #1
11c:  movs  r1, #2
11e:  bl    17c <sum6>
```

`sum6` is a leaf function without a `push`, so it finds them at `[sp]` and `[sp, #4]`. After a `push {r4, lr}` they would be at `[sp, #8]` and `[sp, #12]`.

**A 64-bit argument.** `add_scaled(3, 0x1FFFFFFFF)`: r0 = 3, r1 unused, r2 = `0xFFFFFFFF` (low), r3 = 1 (high).
Low half: `3000 + 0xFFFFFFFF = 0xBB7` with a carry. High half: `0 + 1 + carry = 2`. Result `0x2_00000BB7` in r1:r0.

**A call back into C.** `sum_with` keeps pointer, counter and sum in r4 to r7, because `square` may destroy r0 to r3:
- `push {r4-r7, lr}` is 20 bytes; `sub sp, #4` makes 24, a multiple of 8.
- `blx r4` calls the function pointer. Its value is `0xE1`: address `0xE0` with the Thumb bit.
- `square` checks SP: `aligned` stays 1. Without the `sub sp, #4` it would become 0, and the sum would still be right (`1 + 4 + 9 + 16 = 30`).

#### 4. Elsewhere

| Convention | Arguments | Kept by the called function |
|---|---|---|
| AAPCS32, soft-float | `float` in r0–r3 | r4–r11, SP |
| AAPCS32, hard-float | `float` in s0–s15 | also s16–s31 |
| AAPCS64 | x0–x7 | x19–x28, SP (to verify) |
| RISC-V | a0–a7 | s0–s11, sp (to verify) |

Soft-float and hard-float objects cannot be linked together; the linker compares the build attributes.

**Related**
- [05 Branches, conditions and loops](05_branches_conditions_and_loops.md) · [07 Inline assembly and intrinsics](07_inline_assembly_and_intrinsics.md) · [08 Exceptions, barriers and atomics](08_exceptions_barriers_and_atomics.md)
- [C: stack, heap and lifetime](../../01_C/01_learning/11_stack_heap_and_lifetime.md) · [C: function pointers and callbacks](../../01_C/01_learning/26_function_pointers_and_callbacks.md)

### Summary Section
(I write this part myself, from memory, after practising.)
