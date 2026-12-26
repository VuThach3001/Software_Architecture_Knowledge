---
id: c-n-15-packing-data-and-bit-fields
title: Packing data and bit-fields
kind: concept
packages: [configuration_output, NeoComServices, generated_intermediates]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "3.14, 6.5.3.2, 6.7.2, 6.7.2.1", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "x86 Options (-mms-bitfields); Common Type Attributes (packed)", url: "https://gcc.gnu.org/onlinedocs/gcc/x86-Options.html" }
    - { title: "MISRA C:2012", section: "Rules 6.1, 6.2" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Platform_Types.h] }
    - { package: NeoComServices, path: "NeoComServices/Com" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Packing data and bit-fields

### Cue Column
- Why is a structure often larger than the sum of its members?
- How does the order of members change the size?
- What does `packed` cost, and what is dangerous about it?
- Which properties of a bit-field does the compiler decide?
- Why must a frame on a bus not be described with bit-fields alone?
- Why can two bit-fields next to each other disturb each other?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    Q{"Who else reads the bytes?"}
    Q -->|"only this program"| R{"Is RAM really short?"}
    R -->|"no"| P["Plain structure,<br/>large members first"]
    R -->|"yes, many flags"| B["Bit-fields"]
    Q -->|"bus, file, other CPU"| S["Shifts and masks<br/>into a byte array"]
    Q -->|"hardware register"| M["Masks, or the vendor's<br/>header for this compiler"]
```
*Inside one program the compiler may choose the layout. As soon as someone else reads the bytes, you must choose it.*

**Padding.** Most CPUs read a 32-bit value best from an address divisible by 4. So the compiler inserts unused bytes. The order of members is
kept, therefore you control the loss:

| Structure | Size on Arm and x86 |
|---|---:|
| `{ uint8_t a; uint32_t b; uint8_t c; uint16_t d; }` | 12 bytes |
| `{ uint32_t b; uint16_t d; uint8_t a; uint8_t c; }` | 8 bytes |
| The first one with `__attribute__((packed))` | 8 bytes |

Sorting from large to small usually costs nothing. `offsetof` and `_Static_assert(sizeof(X) == 8, "layout");` make the assumption visible.

![The same four members need 12 bytes in a poor order and 8 bytes sorted by size. Packed also needs 8, but misaligns b.](assets/15_packing_data_and_bit_fields-padding.svg)
*The same four members in 12 or 8 bytes. `packed` also needs 8, but `b` loses its alignment.*

**`packed` is not free.** `packed` is a compiler extension that removes the padding. The member `b` then stands at offset 1. A Cortex-M4 reads it with one unaligned load; for a Cortex-M0,
which cannot do that, GCC generates four byte loads with shifts. The dangerous part: `uint32_t *p = &s->b;` loses the information "maybe unaligned", and `*p` may
cause a fault. GCC warns with `-Waddress-of-packed-member`. Packing also does not solve the byte order.

**Bit-fields** give a member a width in bits:

```c
typedef struct {
    uint8_t  valid : 1;
    uint8_t  gear  : 3;
    uint16_t speed : 12;
    uint16_t temp  : 9;
} StatusBits;
```

Access looks normal (`s.gear = 6u;`), and the compiler generates masks and shifts. An unnamed field `: 3` is padding; `: 0` starts the next field in
a new unit. There are no arrays of bit-fields and no pointers to them: `&s.gear` is an error (6.5.3.2).

**What the standard leaves open** (6.7.2, 6.7.2.1):

- whether the first field is at the low or the high end of its unit;
- whether a field that does not fit continues in the next unit or starts a new one;
- the alignment of the unit, and which types besides `_Bool`, `signed int` and `unsigned int` are allowed;
- whether a plain `int f : 3` is signed. With GCC it is: 5 is read back as −3. Always write `unsigned` or a `uintN_t`.

Each compiler documents its choice. The code is correct C everywhere, but the bytes differ.

A value that is too large is cut: 20 in a 4-bit unsigned field becomes 4. No run-time check exists.

**Neighbours are not independent.** Writing a field is a read, change and write of the unit that contains it. If an interrupt writes another field of
the same unit in between, its change is lost. In the C11 memory model neighbouring bit-fields are *one* memory location (3.14). Give shared flags their own byte, or protect them.
For registers this read-change-write has the same dangers as `|=` in [note 14](14_bitwise_operators_and_masks.md).

**Shifts and masks** define every bit in the source:

```c
uint32_t w = (uint32_t)(s->valid & 0x1u)
           | ((uint32_t)(s->gear  & 0x7u)   << 1)
           | ((uint32_t)(s->speed & 0xFFFu) << 4)
           | ((uint32_t)(s->temp  & 0x1FFu) << 16);
out[0] = (uint8_t)w;                 /* lowest byte first, */
out[1] = (uint8_t)(w >> 8);          /* on every CPU       */
```

The shift works on the *value*, not on the memory, so the result is the same on little-endian and big-endian machines. The price is more text; put it into one
pack and one unpack function and test both together. Clear a field before you OR a new value in, otherwise old bits remain.

**Is it worth it?** Packing saves RAM only when there are many copies, for example a table with 1,000 rows. For a single structure the extra instructions
in flash can cost more than the bytes that you save in RAM.

#### 2. In the Reference Package
- **Bus data.** The layout of a frame is configuration, not a C structure: each signal has a bit position, a length and a byte order (`ComBitPosition`, `ComBitSize`,
  `ComSignalEndianness`), and the module `Com` puts the signals into the frame ([Com](../../../19_AUTOSAR/08_Communication-Stack/01_learning/02_com.md)).
- **The CPU is described.** The generated `Platform_Types.h` says little-endian (`LOW_BYTE_FIRST`) and `LSB_FIRST`. Portable code can test these symbols
  ([Standard and platform types](../../../19_AUTOSAR/05_BSW-General/01_learning/02_standard_and_platform_types.md)).
- **Packed members** get extra code: with `-no_misalign_pack` the compiler assumes that the target cannot read misaligned data
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
- **Tools find bit-fields** through the debug information, which stores position and width inside the unit; the A2L file then uses a bit mask
  ([Address calculation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/02_address_calculation.md)).

#### 3. Worked Example
**The same four values, five times.** valid = 1, gear = 6, speed = 1,449 (`0x5A9`), temp = 311 (`0x137`). By hand:

`0x1 | 6 << 1 | 0x5A9 << 4 | 0x137 << 16 = 0x01375A9D`, so the bytes are `9D 5A 37 01`.

[pack_status.c](../02_example/15_packing_data_and_bit_fields/pack_status.c) packs with shifts and with the structure above. The structure was compiled
in four configurations:

| Method | Size | Bytes |
|---|---:|---|
| Shifts, any target | 4 | `9D 5A 37 01` |
| Bit-fields, GCC x86-64, `-mno-ms-bitfields` (Linux layout) | 4 | `9D 5A 37 01` |
| Bit-fields, GCC x86-64, MinGW default (Microsoft layout) | 6 | `0D 00 A9 05 37 01` |
| Bit-fields, GCC Arm, little-endian | 4 | `9D 5A 37 01` |
| Bit-fields, GCC Arm, `-mbig-endian` | 4 | `E5 A9 9B 80` |

One source file, one compiler family, three layouts. The Microsoft layout starts a new unit when the type of the field changes from 8 to 16 bits.
A PC tool that reads the ECU's structure directly works in one build and fails in the next.

#### 4. Elsewhere

| Environment | Describing packed data |
|---|---|
| Linux kernel | Fixed-order types (`__le32`), `cpu_to_le32()`, `FIELD_PREP()`; bit-fields for internal flags |
| Python | `struct.pack("<HBB", …)`, `ctypes` bit-fields |
| Ada | Record representation clause: the language fixes each bit |
| Protocol Buffers, ASN.1, CAN databases | A description file, code is generated |

MISRA C:2012: bit-fields only with an appropriate type, such as `unsigned int` or `signed int` (6.1), and no single-bit field of a signed type (6.2): it could hold only
0 and −1.

**Related**
- [03 Sections and pragmas](03_sections_and_pragmas.md): `#pragma pack` · [14 Bitwise operators and masks](14_bitwise_operators_and_masks.md) · [16 Unions and type punning](16_unions_and_type_punning.md)

### Summary Section
(I write this part myself, from memory, after practising.)
