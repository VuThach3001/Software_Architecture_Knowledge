---
id: ar-libraries-n-03-bit-handling
title: Bit handling
kind: concept
packages: [NeoSrvLibs, NeoSrvPT, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BFXLibrary, section: "7.1, 7.2, 8.3, 8.4.1, 8.4.2, 8.4.3, 8.4.4, 8.4.5, 8.4.6, 8.4.7, 8.4.8, 8.4.9, 8.4.13, 8.4.15, 8.4.17, 8.4.19" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Bfx/Bfx_Bit_Inl.h" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/neo_Bfx<Device>" }
    - { package: NeoSrvPT, path: "NeoSrvPT" }
    - { package: configuration_output, path: "_neoout/Bfx_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: Bit handling

### Cue Column
- Which bit functions take a pointer, and which take a value?
- What is the difference between `Bfx_TstBitMask` and `Bfx_TstBitLnMask`?
- What happens when the bit position is too large?
- Why can a correct bit function still lose a bit?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Old word<br/>0xA5FB"] --> B["Clear the field<br/>bits 8 to 11"]
  B --> C["0xA0FB"]
  D["Pattern 6"] --> E["Move to<br/>bit 8: 0x0600"]
  C --> F["Combine<br/>with OR"]
  E --> F
  F --> G["New word<br/>0xA6FB"]
  classDef lib fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class B,C,E,F lib
  class A,D,G app
```
*Writing a bit field always means: clear the old field, move the new pattern into place, combine. All other bits stay as they were.*

Status words, message fields and hardware registers pack several facts into one integer.
The `Bfx` library gives each bit operation a name and a type. Bit 0 is the lowest bit.

A **mask** is a number whose 1 bits select the bits to work on. 0x0F selects bits 0 to 3.

| Task | Function | Takes |
|---|---|---|
| Set, clear or write one bit | `Bfx_SetBit`, `Bfx_ClrBit`, `Bfx_PutBit` | pointer |
| Read one bit | `Bfx_GetBit` | value |
| Write a field | `Bfx_PutBits` | pointer, start, length, pattern |
| Read a field | `Bfx_GetBits` | value, start, length |
| Set or clear several bits | `Bfx_SetBitMask`, `Bfx_ClrBitMask` | pointer, mask |
| Shift or rotate | `Bfx_ShiftBitLt`, `Bfx_RotBitLt` | pointer, count |

The full name adds the types, for example `Bfx_PutBits_u16u8u8u16`. Functions that change data take a pointer.
Functions that only read take a value.

##### Two tests that look alike

| Function | True when | Data 0x93, mask 0x94 |
|---|---|---|
| `Bfx_TstBitMask` | **all** mask bits are set | FALSE |
| `Bfx_TstBitLnMask` | **at least one** mask bit is set | TRUE |

0x93 has bits 7 and 4 of the mask, but not bit 2. Mixing up the two functions gives code that works
in most tests, because with a mask of one bit both return the same.

##### Shift or rotate

A shift drops the bits that leave the word and fills with zeros. A rotation brings them back on the
other side. For 0x96 and three places to the left, the shift gives 0xB0 and the rotation gives 0xB4.

##### Parity

`Bfx_TstParityEven` returns TRUE when the number of 1 bits is even. A single changed bit always changes
the parity. Two changed bits do not.

#### 2. In the Reference Package

| Question | The standard says | This package does |
|---|---|---|
| Function or inline code | Both are allowed | All 88 configured functions are inline; the linked image contains no `Bfx` function |
| Bit position too large | Not detected by the library | No check; the shift is simply carried out |
| Parity test | Only the result is defined | Folds the word onto itself with XOR; a device variant does it with a short assembly loop |

Inline code makes sense here. Setting a bit takes a few instructions, about as many as a function call.

What does "no check" mean in practice? `Bfx_SetBit_u8u8(&Data, 9)` shifts a 1 to bit 9 and then cuts
the result to 8 bits. The mask becomes 0, so nothing is set and nothing is reported. In a 32-bit word,
position 32 is worse: C does not define such a shift, so the result depends on the compiler and the processor.

Component code calls `Bfx` functions about 1,800 times. Reading a bit from a 32-bit word is the most common call.
(Counted in `.c` files without comments, without the libraries themselves and without generated code.)
Older names in `NeoSrvPT` are forwarded to the same functions by macros.

#### 3. Worked Example

A 16-bit status word holds 0xA5F3. Bits 8 to 11 hold an operating mode.

| Step | Call | Word or result |
|---|---|---|
| 1 | `Bfx_SetBit_u16u8(&Word, 3)` | 0xA5FB |
| 2 | `Bfx_PutBits_u16u8u8u16(&Word, 8, 4, 6)` | 0xA6FB |
| 3 | `Bfx_ClrBitMask_u16u16(&Word, 0x0003)` | 0xA6F8 |
| 4 | `Bfx_GetBits_u16u8u8_u16(Word, 8, 4)` | 6 |
| 5 | `Bfx_TstParityEven_u16_u8(Word)` | FALSE |

Step 1 changes the last digit: 3 is binary 0011, and with bit 3 it becomes 1011, which is B.
Step 2 replaces the mode 5 by 6 and leaves the other three digits alone. In step 5, 0xA6F8 has
2 + 2 + 4 + 1 = 9 bits set. Nine is odd.

What if the mode in step 2 is too large for the field? Pattern 0x16 needs five bits, but the length is four.
The function cuts the pattern to 0x6. The neighbour bits are safe, but the wrong mode is stored silently.

##### Losing a bit between two tasks

`Bfx_SetBit` reads the word, changes it and writes it back. These are separate steps:

1. The low-priority task reads 0x00 and wants to set bit 0.
2. A high-priority task interrupts it, sets bit 1 and stores 0x02.
3. The low-priority task continues with its old copy and stores 0x01.

Bit 1 is lost. Each call was correct. The word needs an exclusive area around the whole
operation, or each task needs its own word. "Reentrant" in the specification means that the function
can be called in parallel. It does not protect data that two callers share.

#### 4. Elsewhere

- **C bit-fields** are easier to read. The compiler chooses the layout, so they do not suit messages that go to another ECU.
- **C11 atomics** such as `atomic_fetch_or` set a bit in one step that cannot be interrupted.
- **The Linux kernel** has `set_bit`, which is atomic, and `__set_bit`, which is not. The name makes the choice visible.

Pitfall: some hardware flags are cleared by writing 1. `Bfx_SetBit` on such a register reads all pending
flags and writes them back as 1, which clears them all. Write only the wanted mask instead.

**Related**
- [Fixed and float math](01_fixed_and_float_math.md)
- [Inter-runnable variables and exclusive areas](../../03_Software-Components-and-VFB/01_learning/10_inter_runnable_variables_and_exclusive_areas.md)
- [Libraries around the AUTOSAR stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/16_Libraries/README.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
