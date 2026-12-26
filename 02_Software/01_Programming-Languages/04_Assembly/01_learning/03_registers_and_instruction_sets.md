---
id: assembly-n-03-registers-and-instruction-sets
title: Registers and instruction sets
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ARMv7-M Architecture Reference Manual (Arm DDI 0403D)", section: "A2.3 Registers and execution state; A4.1 About the instruction set; A4.2 Unified Assembler Language; B1.4 Registers", url: "https://developer.arm.com/documentation/ddi0403/latest" }
    - { title: "ARM Cortex-R Series (Armv7-R) Programmer's Guide (DEN0042)", section: "4.1 Registers; 5.5 Interworking; 5.6 Identifying assembly code; 6.1.2 Conditional execution", url: "https://documentation-service.arm.com/static/684be32a3f793d5d7b223563" }
    - { title: "Arm Cortex-R52 Processor Technical Reference Manual (r1p2)", section: "2.2.5 Instruction set state; 2.2.6 AArch32 execution modes; 2.2.9 General purpose registers; 2.2.10 Program status registers", url: "https://developer.arm.com/documentation/100026/latest" }
    - { title: "Using as (GNU Binutils)", section: "9.4.2 Syntax (ARM); 9.4.4 ARM Machine Directives", url: "https://sourceware.org/binutils/docs/as/" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Registers and instruction sets

### Cue Column
- Which 16 registers does every instruction see, and which three have a fixed job?
- What do the flags N, Z, C and V say?
- Why is C set after `5 - 5` and clear after `3 - 5`?
- What are A32, T32 and Thumb-2, and which core knows which?
- What does the `s` in `adds` change? What do `.n` and `.w` mean?
- Which registers exist twice on a Cortex-M, and which on a Cortex-R?
- How far ahead does PC read in T32 and in A32?

### Notes Section

#### 1. Essence
![Animated figure: four calculations and the flags N, Z, C and V after each](assets/03_registers_and_instruction_sets-flags.svg)
*The same four flags after four calculations. Orange means 1.*

| Register | Name | Job |
|---|---|---|
| R0–R12 | | Free for data and addresses; the calling convention gives them roles ([note 06](06_calls_stack_and_aapcs.md)) |
| R13 | SP | Stack pointer |
| R14 | LR | Return address after `bl`; special value after an exception on Cortex-M |
| R15 | PC | Address of the instruction; writing it is a jump |

All are 32 bits wide. An Arm core calculates only in registers: load from memory, calculate, store. There is no "add to memory".

**PC reads ahead.** An instruction that reads PC gets its own address plus 4 in T32 and plus 8 in A32. Loads relative to PC round this value down to a multiple of 4.

**Flags.** Four bits describe the last result that was asked to set them:

| Flag | Is 1 when |
|---|---|
| N | bit 31 of the result is 1: negative, if you read it as signed |
| Z | the result is 0 |
| C | an addition gave a carry; a subtraction needed **no** borrow |
| V | the *signed* result does not fit into 32 bits |

A subtraction `a - b` is done as `a + NOT b + 1`. So C = 1 means `a >= b`, unsigned. This is the opposite of some other processors.
A fifth flag, Q, stays set after a saturation until software clears it.

**Two instruction sets**

| | A32 ("Arm") | T32 ("Thumb", with Thumb-2) |
|---|---|---|
| Length | always 32 bits | 16 or 32 bits, mixed freely |
| Alignment of code | 4 bytes | 2 bytes |
| Condition | in nearly every instruction | in branches, or with `it` |
| Cortex-M | no | yes, only this |
| Cortex-R52 | yes | yes |

T32 is the usual choice for firmware: smaller code, almost the same functions. Most 16-bit forms reach only the *low registers* R0 to R7; this is why compilers prefer them.
On a core with both sets, bit 0 of a jump address chooses: 1 = T32, 0 = A32. `bx`, `blx` and loads into PC obey the bit. On a Cortex-M the bit must always be 1.

**One syntax for both.** Start each file with `.syntax unified` (UAL). Without it `as` uses the older divided syntax.

```asm
        .syntax unified
        .cpu    cortex-m4
        .thumb                          @ or .arm
        .text
        .global add3
        .type   add3, %function
add3:                                   @ label: the address of the next instruction
        adds    r0, r0, r1              @ operation  target, source, source
        add.w   r0, r0, r2              @ .w: force the 32-bit form, .n: the 16-bit form
        bx      lr
        .size   add3, . - add3
```

- `@` begins a comment. `#` before a number is optional in UAL.
- `s` at the end means "set the flags". `add` leaves them alone, `adds` updates them. Compare instructions always set them.
- Without `.n` or `.w` the assembler takes the shorter form if there is one.

**Two profiles, two kinds of extra registers**

| | Cortex-M | Cortex-R (AArch32) |
|---|---|---|
| Second stack pointer | MSP and PSP: main and process stack | One SP per mode: `SP_irq`, `SP_abt`, `SP_svc`, `SP_und`, `SP_fiq` |
| LR | one | one per exception mode |
| R8–R12 | one set | FIQ mode has its own |
| Status | xPSR = APSR + IPSR + EPSR | CPSR, and a saved copy SPSR per exception mode |
| Modes | Thread, Handler | User, System, FIQ, IRQ, Supervisor, Abort, Undefined; Hyp at EL2 |
| Interrupt mask | `PRIMASK`, `BASEPRI`, `FAULTMASK` | bits I and F in the CPSR |
| Access | `mrs`, `msr` with the register name | `mrs`, `msr`, `cps`; system registers with `mrc`, `mcr` |

The name SP in an instruction is always the one of the current mode. This is called *banking*.

#### 2. In the Reference Package
The compiler options name the Cortex-R52 and select Thumb, so the application is T32 code for a core that also knows A32
([Compiler suite and target options](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/01_compiler_suite_and_target_options.md)).
Banked stack pointers are the reason for one stack per processor mode at start-up
([Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).

#### 3. Worked Example
[flags.s](../02_example/03_registers_and_instruction_sets/flags.s) adds or compares two numbers and returns the flags as one digit, N = 8, Z = 4, C = 2, V = 1:

| Calculation | Result | NZCV | Digit |
|---|---|---|---|
| `0xFFFFFFFF + 1` | `0x00000000` | 0 1 1 0 | 6 |
| `0x7FFFFFFF + 1` | `0x80000000` | 1 0 0 1 | 9 |
| `5 - 5` | `0` | 0 1 1 0 | 6 |
| `3 - 5` | `0xFFFFFFFE` | 1 0 0 0 | 8 |
| `0x80000000 - 1` | `0x7FFFFFFF` | 0 0 1 1 | 3 |

- *Line 1:* unsigned overflow gives C. Signed it is `-1 + 1 = 0`, so V stays 0.
- *Line 2:* unsigned it fits. Signed, two positive numbers gave a negative one: V.
- *Line 4:* 3 is smaller, so a borrow was needed: C = 0.

[abs_diff.s](../02_example/03_registers_and_instruction_sets/abs_diff.s) is one text for both sets. Assembled for a Cortex-R52:

```text
T32, 8 bytes:   subs r0,r0,r1 · it cc · negcc r0,r0 · bx lr
A32, 12 bytes:  subs r0,r0,r1 · rsbcc r0,r0,#0 · bx lr
```

In T32 `it` is an instruction of its own; in A32 it disappears, because each instruction carries its condition.

#### 4. Elsewhere

| Architecture | Difference that matters when reading code |
|---|---|
| AArch64 | 31 registers of 64 bits, one instruction length, no `it`; the Cortex-R52 does not have it |
| RISC-V | No flags: compare and branch are one instruction |
| x86 | Can calculate directly in memory; instructions of 1 to 15 bytes |

**Related**
- [04 Data processing and memory access](04_data_processing_and_memory_access.md) · [05 Branches, conditions and loops](05_branches_conditions_and_loops.md) · [08 Exceptions, barriers and atomics](08_exceptions_barriers_and_atomics.md)

### Summary Section
(I write this part myself, from memory, after practising.)
