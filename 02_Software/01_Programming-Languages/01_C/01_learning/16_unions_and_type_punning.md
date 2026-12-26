---
id: c-n-16-unions-and-type-punning
title: Unions and type punning
kind: concept
packages: []
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.6.1, 6.5, 6.5.2.3, 6.7.2.1, 6.7.9", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Options That Control Optimization: -fstrict-aliasing", url: "https://gcc.gnu.org/onlinedocs/gcc/Optimize-Options.html" }
    - { title: "MISRA C:2012", section: "Rule 19.2" }
status: reviewed
---

# Cornell Notes

## Topic: Unions and type punning

### Cue Column
- How does the memory of a union differ from the memory of a struct?
- Why does a union usually need a tag beside it?
- What happens when you read a member that was not the last one written?
- What is the strict aliasing rule, and what may the compiler do because of it?
- Why is `memcpy` the safest way to look at the bits of a `float`?
- Why is a union a poor tool for decoding a bus message?

### Notes Section

#### 1. Essence

| | `struct` | `union` |
|---|---|---|
| Members | One after the other, with padding | All at offset 0 |
| Size | At least the sum of the members | At least the largest member, rounded up to the alignment |
| Valid at one time | All members | The member written last |
| Meaning | "this *and* that" | "this *or* that" |

**One place, several views.** Members are declared and accessed as in a struct, with `.` and `->`. A write to one member
overwrites the others. An initialiser without a name sets the *first* member; `{ .f = 1.0f }` picks another (6.7.9).

![The four bytes of a union are written as float 1.0 and read as an integer, then overwritten by an integer.](assets/16_unions_and_type_punning-same-bytes.svg)
*The bytes stay the same, only the type used for reading decides what they mean (little-endian machine).*

**A tagged union.** The union itself does not know which member is valid. Reading the wrong one gives a
meaningless value and no error. So keep a *tag* next to it, and write tag and member together:

```c
typedef enum { VALUE_INT, VALUE_FLOAT } ValueKind;

typedef struct {
    ValueKind kind;
    union {
        int32_t i;
        float   f;
    };                 /* anonymous union (C11): v.i, v.f */
} Value;
```

Every reader does a `switch` on `kind`. With GCC's `-Wall`, a `switch` over an enum without a `default` even warns
about a kind that you forgot. Typical uses are messages of several types in one queue and nodes of a syntax tree.

**Type punning** means reading the bytes of one type as another type. Three ways are common in C, and only two of them
are correct:

```mermaid
flowchart TB
    Q["Need the bits of a float<br/>as uint32_t"] --> A["memcpy into a uint32_t"]
    Q --> B["write u.f, read u.u"]
    Q --> C["*(uint32_t *)&f"]
    A --> OK["Defined in C and C++"]
    B --> CO["Defined in C99/C11,<br/>undefined in C++"]
    C --> UB["Undefined:<br/>breaks strict aliasing"]
```
*The three forms often produce the same instruction. The difference is what the compiler may assume.*

- **`memcpy`** copies the bytes into an object of the right type. Compilers know the function: at `-O2`, a copy of
  four bytes becomes a register move, not a call.
- **Union.** In C11 the stored bytes are reinterpreted in the type of the member that you read (footnote to 6.5.2.3).
  If the new type is wider than what you wrote, the extra bytes are unspecified (6.2.6.1). C++ has no such permission.
- **Pointer cast.** The *strict aliasing rule* (6.5, paragraph 7) lists the types through which an object may be
  accessed: its own type, with other qualifiers or signedness, a struct or union that contains it, or a character
  type. A `float` read through `uint32_t *` is none of them, so the behaviour is undefined. The cast can also create a
  misaligned pointer.

**Why the rule exists.** The compiler may assume that an `int *` and a `float *` never point to the same object. Then
it can keep values in registers across a write through the other pointer. GCC uses this from `-O2` on
(`-fstrict-aliasing`). `-fno-strict-aliasing` switches it off, which the Linux kernel does. Going the other way is
always allowed: any object may be inspected through `unsigned char *`.

> [!WARNING]
> The GCC manual allows punning through a union only when the access goes *through the union*. Taking `&u.i` and
> `&u.f` and using the two pointers elsewhere is the pointer-cast case again.

**Unions and bus data.** A union of a byte array and a `uint32_t` looks like an easy decoder. The result depends on
the byte order of the CPU: bytes `0x34 0x12` give `0x1234` on a little-endian machine and `0x3412` on a big-endian
one. Padding and bit-field order add more surprises. Shifts state the byte order in the code and are portable:
`(uint16_t)(b[0] | (b[1] << 8))`. The same holds for register unions that combine bit-fields with a whole word: they
fit one compiler and one target.

**Common mistakes**

- Changing the member and forgetting the tag.
- Comparing two unions with `memcmp`: unused bytes and padding are compared as well.
- Sending a whole union over a network: size, padding and byte order are private to the compiler.

#### 2. In the Reference Package
The notes in this repository record no use of unions there. For the job where hand-written code often reaches for a
union, unpacking bus signals, AUTOSAR uses a description instead: bit position, size and byte order of each signal are
configured, and the module Com does the unpacking
([Com](../../../19_AUTOSAR/08_Communication-Stack/01_learning/02_com.md)).

#### 3. Worked Example
**Take −6.5 apart.** An IEEE 754 `float` has 1 sign bit, 8 exponent bits (bias 127) and 23 fraction bits.

1. 6.5 = 1.625 × 2². So the exponent field is 127 + 2 = 129 = `0x81`.
2. The fraction 0.625 × 2²³ = 5,242,880 = `0x500000`. The sign is 1.
3. Together: `1 10000001 101 0000…` = `0xC0D00000`.

[float_bits.c](../02_example/16_unions_and_type_punning/float_bits.c) reads the bits with `memcpy` and with a union;
both print `0xC0D00000`. It also prints the tagged union from part 1.

**See strict aliasing at work.** Both pointers get the address of the same variable:

```c
int store_both(int *i, float *f)
{
    *i = 1;
    *f = 2.0f;
    return *i;
}
```

| GCC 13.1, x86-64 | Returned value |
|---|---|
| `-O0` | 1073741824 (`0x40000000`, the bits of 2.0f) |
| `-O2` | 1 |
| `-O2 -fno-strict-aliasing` | 1073741824 |

At `-O2` the compiler returns the constant 1, because a `float` write "cannot" change an `int`. The program is wrong,
not the compiler. `-Wall` said nothing here; only the noisier `-Wstrict-aliasing=1` warned about the cast in the
caller.

#### 4. Elsewhere

| Language | "One of several types" | Reinterpreting bits |
|---|---|---|
| C++ | `std::variant`, checked | `std::bit_cast` (C++20), `memcpy` |
| Rust | `enum` with data; the compiler checks the tag | `f32::to_bits()` |
| Python | Any object | `struct.pack` and `struct.unpack` |
| Linux kernel | Tagged unions; built with `-fno-strict-aliasing` | `get_unaligned_le16()` for bus data |

MISRA C:2012 Rule 19.2 (advisory) says that unions should not be used. Projects that need them, usually as tagged
unions, document it.

**Related**
- [15 Packing data and bit-fields](15_packing_data_and_bit_fields.md) · [14 Bitwise operators and masks](14_bitwise_operators_and_masks.md) · [25 Double and void pointers](25_double_and_void_pointers.md)
- [02 volatile, const and qualifiers](02_volatile_const_and_qualifiers.md): `restrict`, the promise about aliasing
  that you make yourself

### Summary Section
(I write this part myself, from memory, after practising.)
