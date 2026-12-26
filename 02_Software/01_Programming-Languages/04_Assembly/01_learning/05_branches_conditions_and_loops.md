---
id: assembly-n-05-branches-conditions-and-loops
title: Branches, conditions and loops
kind: concept
packages: [NeoOs]
sources:
  ref:
    - { title: "ARMv7-M Architecture Reference Manual (Arm DDI 0403D)", section: "A4.1.2 Conditional execution; A4.3 Branch instructions; A7.3 Conditional execution (Table A7-1); A7.7.12 B; A7.7.21 CBNZ, CBZ; A7.7.37 IT; A7.7.182 TBB, TBH", url: "https://developer.arm.com/documentation/ddi0403/latest" }
    - { title: "ARM Cortex-R Series (Armv7-R) Programmer's Guide (DEN0042)", section: "6.1.2 Conditional execution; 15.4.1 Loop termination", url: "https://documentation-service.arm.com/static/684be32a3f793d5d7b223563" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_PostProcess.pl" }
status: reviewed
---

# Cornell Notes

## Topic: Branches, conditions and loops

### Cue Column
- Which condition codes belong to signed numbers, which to unsigned ones?
- What is the difference between `b`, `bl`, `bx` and `blx`?
- What does `ite hi` say about the next two instructions?
- How do `if`, `while`, `for` and `switch` look in a disassembly?
- How is the target of `tbb` calculated?
- Why does a loop that counts down to zero save an instruction?
- What happens to a negative number in an unsigned range check?

### Notes Section

#### 1. Essence

![Animated figure: the loop of gcd(48, 36), where one comparison selects one of two subtractions](assets/05_branches_conditions_and_loops-gcd.svg)
*The greatest common divisor of 48 and 36: `cmp` sets the flags, `ite` and `bne` read them.*

A decision has two halves: one instruction sets the flags, a later one reads them. `cmp a, b` subtracts and keeps only the flags. `tst a, b` does the same with AND: it asks "is one of these bits set?".

**Condition codes after `cmp a, b`**

| Question | Unsigned | Signed |
|---|---|---|
| a > b | `hi` | `gt` |
| a ≥ b | `hs` (= `cs`) | `ge` |
| a < b | `lo` (= `cc`) | `lt` |
| a ≤ b | `ls` | `le` |
| a = b, a ≠ b | `eq`, `ne` | `eq`, `ne` |

Two more read a single flag: `mi` / `pl` (negative or not) and `vs` / `vc` (signed overflow or not).
The type in C chooses the column. If you see `bhi` where you expected `bgt`, a signed value was converted to unsigned somewhere.

**Branches of the M profile**

| Instruction | Does | Reach |
|---|---|---|
| `b label` | jump | ±1 MB with a condition, ±16 MB without |
| `b<cond>` in 16 bits | conditional jump | −256 to +254 bytes |
| `cbz`, `cbnz` | compare a low register with 0 and jump forward; flags unchanged | up to 126 bytes |
| `bl label` | call: LR = return address | ±16 MB |
| `bx reg` | jump to an address in a register; `bx lr` returns | all |
| `blx reg` | call through a function pointer | all |

**IT blocks.** T32 data instructions have no condition field. `it` (if-then) gives one to the next 1 to 4 instructions. Each letter after `i` stands for one instruction: `t` = condition true, `e` = else.

```asm
        cmp     r0, r1
        ite     hi                      @ then, else
        subhi   r0, r0, r1              @ runs if r0 > r1, unsigned
        subls   r1, r1, r0              @ runs otherwise
```

The suffix must be written at the instructions too, and the assembler checks that both agree. 16-bit calculations inside the block do not set flags, so one comparison serves the whole block.
You must not jump into a block. The block avoids a jump over one or two instructions.

**What C becomes**

| C | Typical T32 code |
|---|---|
| `if (a < b) a = b;` | `cmp` · `it lt` · `movlt` |
| `if (x) { long part }` | `cbz` or `cmp` + `beq` over the part: the condition is *inverted* |
| `while`, `for` | test, body, jump back |
| `do … while` | body, test, conditional jump back: one jump less |
| `x >= 10 && x <= 20`, unsigned | `subs r0, #10` · `cmp r0, #10`: one comparison |
| `switch`, few cases | row of `cmp` + `beq` |
| `switch`, dense cases | table branch `tbb`, or a table of results |

**Loops.** A loop that counts down needs no `cmp`: `subs` sets Z when the counter reaches 0, and `bne` reads it.

```asm
1:      ldr     r3, [r0], #4
        adds    r2, r2, r3
        subs    r1, r1, #1              @ sets the flags last
        bne     1b
```

Nothing between `subs` and `bne` may change the flags. The loop runs once even for `r1 = 0`, and then 2³² times; test for zero before it.

**Table branch.** `tbb [pc, r0]` reads the byte number `r0` of the table behind it and jumps forward by *two times* this byte, counted from the start of the table. `tbh` does the same with 16-bit entries.

> [!WARNING]
> `tbb` does not check the index. Without a `cmp` and a branch before it, a wrong value reads a byte behind the table and jumps to a random place.

#### 2. In the Reference Package
Loops and jump tables are written by the compiler; the notes on the package name no hand-written example. One place where branch shape matters is time division: the body of a task holds
the calls of several rasters, and a counter decides which of them run this time
([Rate division inside a task](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/11_rate_division_inside_a_task.md)).
In the disassembly this is a comparison, a conditional branch over the calls and a row of `bl`. (The exact instructions are to verify.)

On the Cortex-R52 the code is T32 as well, so everything here applies. Only A32 code can put a condition at nearly every instruction without `it`.
`cbz`, `tbb` and `it` belong to T32.

#### 3. Worked Example
[flow.s](../02_example/05_branches_conditions_and_loops/flow.s) has four small functions.

**`gcd(48, 36)`**: subtract the smaller number from the larger until both are equal.

| Round | r0 | r1 | `cmp` | Executed |
|---|---|---|---|---|
| 1 | 48 | 36 | higher | `subhi`: r0 = 12 |
| 2 | 12 | 36 | lower | `subls`: r1 = 24 |
| 3 | 12 | 24 | lower | `subls`: r1 = 12 |
| end | 12 | 12 | equal | `bne` not taken, result 12 |

**`gear_ratio(2)`**: a `switch` with a table.

```text
17e:  cmp    r0, #3
180:  bhi.n  19a
182:  tbb    [pc, r0]
186:  02 04 06 08          ; the table, 4 bytes
18a:  movs   r0, #0        ; case 0
18e:  movs   r0, #36       ; case 1
192:  movs   r0, #21       ; case 2
```

1. `r0 = 2` is not higher than 3: no jump.
2. PC reads as `0x182 + 4 = 0x186`, the start of the table. Entry 2 is `06`.
3. Target: `0x186 + 2 · 6 = 0x192`. The result is 21 (`0x15`).

`gear_ratio(9)` leaves through `bhi` with 0. The same happens for −1: read as unsigned it is `0xFFFFFFFF`, larger than 3. One unsigned comparison checks both ends of the range.

`objdump` prints the table as `.short 0x0402` and `.short 0x0806`: the same bytes, read as little-endian halfwords.

#### 4. Elsewhere

| Where | Difference |
|---|---|
| Cortex-M0, M0+ | No `it`, no `cbz`, no `tbb`: always short branches |
| Armv8-M Mainline and newer | Additional loop instructions in Armv8.1-M (`wls`, `dls`, `le`) (to verify) |
| AArch64 | No `it`; `csel` chooses between two registers |
| RISC-V | `blt`, `bltu`: signed and unsigned are different branches, without flags |

**Related**
- [03 Registers and instruction sets](03_registers_and_instruction_sets.md) · [06 Calls, stack and AAPCS](06_calls_stack_and_aapcs.md)
- [C: jumps, goto and setjmp](../../01_C/01_learning/17_jumps_goto_and_setjmp.md)

### Summary Section
(I write this part myself, from memory, after practising.)
