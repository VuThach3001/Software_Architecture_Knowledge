---
id: assembly-n-04-data-processing-and-memory-access
title: Data processing and memory access
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ARMv7-M Architecture Reference Manual (Arm DDI 0403D)", section: "A3.2.1 Alignment behavior; A4.4 Data-processing instructions; A4.4.6 Divide instructions; A4.6 Load and store instructions; A4.6.5 Addressing modes; A4.7 Load Multiple and Store Multiple; A5.3.2 Modified immediate constants", url: "https://developer.arm.com/documentation/ddi0403/latest" }
    - { title: "Using as (GNU Binutils)", section: "9.4.4 ARM Machine Directives (.ltorg); 9.4.5 Opcodes (LDR =, ADR)", url: "https://sourceware.org/binutils/docs/as/" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Data processing and memory access

### Cue Column
- Which constants fit into an instruction, and what happens to the others?
- What does `ldr r0, =value` really produce?
- What is the difference between `[r0, #4]`, `[r0, #4]!` and `[r0], #4`?
- When do you need `ldrsh` instead of `ldrh`?
- Which accesses may be unaligned, and which always fault?
- How do you change a bit field without shifts and masks?
- What does a division by zero return on a Cortex-M4?

### Notes Section

#### 1. Essence

![Animated figure: offset, pre-index and post-index addressing with the same base register](assets/04_data_processing_and_memory_access-addressing-modes.svg)
*Three instructions that differ by one character. Look at the word that is read and at r0 afterwards.*

Every change of a variable is three steps: load, calculate, store. An interrupt can come between them.

**Constants.** A 32-bit instruction has no room for every 32-bit number. The assembler and the compiler choose one of these:

| Way | Fits | Example |
|---|---|---|
| Modified immediate | 8 bits shifted to any place, or a byte pattern `00XY00XY`, `XY00XY00`, `XYXYXYXY` | `mov.w r0, #0x00AB0000` |
| `mvn` | the inverse of such a number | `0xFFFFFF00` as `mvn r0, #0xFF` |
| `movw` | 16 bits | `movw r0, #0x5678` |
| `movw` + `movt` | everything, 8 bytes of code | upper half with `movt r0, #0x1234` |
| Literal pool | everything, 2 or 4 bytes of code + 4 bytes of data | `ldr r0, =0x12345678` |

`ldr r0, =x` is no real instruction. The assembler uses `mov` or `mvn` if the number fits. Otherwise it puts the number into a *literal pool* near the code and loads it relative to PC.
The pool stands at the end of the section or where you write `.ltorg`: always behind a jump or return, or the core would execute the data.

**Calculating**

| Group | Instructions | Note |
|---|---|---|
| Add, subtract | `add`, `sub`, `rsb`, `adc`, `sbc` | `rsb` is "reverse": second minus first; `adc`, `sbc` use the carry for 64 bits |
| Logic | `and`, `orr`, `eor`, `bic`, `mvn` | `bic` clears the bits that are 1 in the mask |
| Shift | `lsl`, `lsr`, `asr`, `ror` | `asr` keeps the sign |
| Multiply | `mul`, `mla`, `mls`, `umull`, `smull` | the last two give 64 bits |
| Divide | `udiv`, `sdiv` | remainder: `udiv`, then `mls` |
| Bit field | `ubfx`, `sbfx`, `bfi`, `bfc` | extract, insert, clear in one step |
| Saturate | `ssat`, `usat` | limit instead of overflow |

The last operand can be shifted on the way: `add r0, r1, r2, lsl #2` is `r1 + 4 * r2`.
A division by zero returns 0 unless the trap bit `CCR.DIV_0_TRP` is set; after reset it is not.

**Loading.** Small types must fill the whole register:

| Instruction | C type | Upper bits |
|---|---|---|
| `ldrb`, `ldrh` | `uint8_t`, `uint16_t` | zero |
| `ldrsb`, `ldrsh` | `int8_t`, `int16_t` | copy of the sign |
| `ldr` | 32 bits, pointers | – |
| `ldrd` | 64 bits, two registers | – |

Stores have no signed form: `strb` and `strh` write the low bits.

**Addressing modes**

| Form | Address used | Base register afterwards | Typical for |
|---|---|---|---|
| `[r0, #8]` | r0 + 8 | unchanged | structure member, register block |
| `[r0, r1, lsl #1]` | r0 + 2 · r1 | unchanged | array with index |
| `[r0, #4]!` | r0 + 4 | r0 + 4 | step first, then use |
| `[r0], #4` | r0 | r0 + 4 | `*p++` |

`ldm` and `stm` move several registers at once. The lowest register always has the lowest address, in whatever order you write the list. `push` and `pop` are `stm` and `ldm` on SP.

**Alignment on Armv7-M.** `ldr`, `ldrh`, `str` and `strh` accept any address in normal memory, unless `CCR.UNALIGN_TRP` is set. `ldm`, `stm`, `push`, `pop`, `ldrd`, `strd`, `ldrex` and
`strex` need a multiple of 4 and otherwise always fault. So a cast from `uint8_t *` to `uint32_t *` may work for months, until the compiler joins two loads into one `ldrd`. Peripheral
registers must always be accessed aligned.

> [!WARNING]
> `ldr`, `orr`, `str` on a register is not one step. If an interrupt changes the same register in between, its change is lost. Use the set and clear registers of the chip, or a lock ([note 08](08_exceptions_barriers_and_atomics.md)).

#### 2. In the Reference Package
Compiler options decide what you see in its disassembly
([Compiler suite and target options](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/01_compiler_suite_and_target_options.md)):
the code uses the T32 instructions of this note, and `float` uses the floating-point unit while each `double` operation is a call to a library function.
Such a call in the disassembly of `float` code points to a constant without `f`.
Another option treats the target as unable to read misaligned data, so a packed member needs extra code
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)). How the package scales integers is told in
[Fixed-point arithmetic](../../01_C/01_learning/06_fixed_point_arithmetic.md).

#### 3. Worked Example
[access.s](../02_example/04_data_processing_and_memory_access/access.s) uses three ways for a constant. The function `mask_id`, disassembled:

```text
182:  and.w  r0, r0, #16711935     ; 0xff00ff
186:  movw   r1, #22136            ; 0x5678
18a:  movt   r1, #4660             ; 0x1234
18e:  eors   r0, r1
190:  ldr    r1, [pc, #4]          ; (198)
192:  eors   r0, r1
194:  bx     lr
198:  .word  0x89abcdef
```

1. `0x00FF00FF` has the pattern `00XY00XY`, so it is part of the `and`.
2. *Pool address:* the load at `0x190` reads PC as `0x194`. This is a multiple of 4; plus 4 is `0x198`. There is the constant.
3. *Value for `0x12345678`:* the mask gives `0x00340078`. With `0x12345678` it becomes `0x12005600`, with `0x89ABCDEF` it becomes `0x9BAB9BEF`.

The other functions in short:
- `sum_u16` uses `ldrh r3, [r0], #2`: load and `p++` in one instruction. `0x0FFF + 0x0171 + 0xFFFF = 0x1116F`: the sum has 32 bits although the elements have 16.
- `pick` returns `-2` from an `int16_t` table: `0xFFFFFFFE` with `ldrsh`. With `ldrh` it would be 65534.
- `set_mode` writes 2 into bits 5..4: `bfi r2, r1, #4, #2` makes `0xFFFFFFEF` of `0xFFFFFFFF`.

#### 4. Elsewhere

| Core | Difference |
|---|---|
| Cortex-M0, M0+ (Armv6-M) | Almost only 16-bit instructions; no `movw`, `udiv` or `bfi`; every unaligned access faults |
| Cortex-R52 | T32 like here, and A32 with constants of 8 bits rotated by an even number |
| RISC-V | `lui` + `addi` for 32-bit constants; no addressing mode that changes the base |

**Related**
- [03 Registers and instruction sets](03_registers_and_instruction_sets.md) · [05 Branches, conditions and loops](05_branches_conditions_and_loops.md)
- [C: bitwise operators and masks](../../01_C/01_learning/14_bitwise_operators_and_masks.md) · [C: packing data and bit-fields](../../01_C/01_learning/15_packing_data_and_bit_fields.md)

### Summary Section
(I write this part myself, from memory, after practising.)
