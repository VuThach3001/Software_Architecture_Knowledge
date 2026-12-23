---
id: c-n-01-fixed-width-and-platform-types
title: Fixed-width and platform types
kind: concept
packages: [NeoCel, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_PlatformTypes, section: "7.1, 7.4, 8.2" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.18.2.1" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "5.2.4.2.1, 6.2.5, 6.3.1.1, 6.3.1.8, 7.20", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Platform_Types.h, Std_Types.h] }
status: draft
---

# Cornell Notes

## Topic: Fixed-width and platform types

### Cue Column
- What does the C standard promise about the size of `int`, and what does it leave open?
- When is `uint8_t`, `uint_least8_t` or `uint_fast8_t` the right choice?
- What is integer promotion, and why can `~u8` be larger than 255?
- What happens when a signed and an unsigned `int` meet in one comparison?
- Why is unsigned overflow defined and signed overflow not?
- Which AUTOSAR name matches which `stdint.h` name, and where is the naming trap?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["uint8 a = 200<br/>uint8 b = 100"] -->|"integer promotion"| B["int 200 + int 100"]
    B -->|"arithmetic in int"| C["int 300"]
    C -->|"conversion on assignment<br/>modulo 256"| D["uint8 sum = 44"]
```
*Small types only exist in memory. Every calculation is done in `int` or wider; the narrow type comes back at the assignment.*

**What the standard promises.** C fixes *minimum ranges*, not sizes: `char` has at least 8 bits,
`short` and `int` at least 16, `long` at least 32, `long long` at least 64 (N1570 5.2.4.2.1). An
`int` is 16 bits on many 8- and 16-bit controllers and 32 bits on Arm Cortex; `long` is 32 bits
on 32-bit Arm and 64 bits on 64-bit Linux. Code that assumes a size works until it is moved.

**Three families in `stdint.h`** (N1570 7.20.1):

| Family | Promise | Use |
|---|---|---|
| `uint8_t`, `int32_t` … | Exactly n bits, no padding; signed ones are two's complement. Missing if the target has no such type | Registers, frames, stored data, interfaces |
| `uint_least8_t` … | The *smallest* type with at least n bits; always exists | Saving memory portably |
| `uint_fast8_t` … | A type with at least n bits that is usually *fastest* | Loop counters, local maths |

`stdint.h` also has the limits (`UINT16_MAX`), `uintptr_t` for an address held as an integer, and
constant macros such as `UINT32_C(1)`. `inttypes.h` has the matching `printf` formats (`PRIu32`).

**Integer promotion.** Before arithmetic, an operand narrower than `int` becomes `int` if `int`
can hold all its values, otherwise `unsigned int` (6.3.1.1). Three consequences:

- `uint8_t x = 0x0F; if (~x == 0xF0)` is false: `~x` is `0xFFFFFFF0` in a 32-bit `int`. Cast the
  result: `(uint8_t)~x`.
- `(uint16_t)a * (uint16_t)b` multiplies as signed `int` on a 32-bit target. With both at 65535
  the product exceeds `INT_MAX`: undefined behaviour, though every variable is unsigned.
- On a 16-bit target `1 << 15` overflows `int`; write `UINT32_C(1) << 15`.

**Mixed signedness.** When `int` meets `unsigned int`, the signed value is converted to unsigned
(6.3.1.8). `-1 < 1u` is therefore false: −1 has become the largest unsigned value.

**Overflow.** Unsigned arithmetic is modulo 2^n (6.2.5). That makes `now - start` correct even when
a free-running timer has wrapped, as long as less than one full period passed and the subtraction
is done in the timer's own width. Signed overflow is undefined: the compiler may assume that it
never happens, and may delete a check such as `if (x + 1 < x)`.

> [!WARNING]
> Plain `char` is signed on some targets and unsigned on others (6.2.5). Use it for text only; for
> small numbers and raw bytes use a fixed-width type.

#### 2. In the Reference Package
AUTOSAR forbids native types in BSW modules and supplies its own names (SWS_BSWGeneral
7.1.18.2.1): `uint8` … `uint64`, `sint8` … `sint64`, `boolean`, `float32`, `float64`. In the
reference package they come from the generated `_neoout/Platform_Types.h`, which describes a 32-bit
little-endian target: `uint32` is `unsigned long` and every `_least` type is a 32-bit `long`.

So on this target `uint32` and `unsigned int` have the same size but are *different types*: a
pointer to one is not compatible with a pointer to the other, and the compiler says so. Rules,
file structure and the `boolean` variants are in
[Standard and platform types](../../../19_AUTOSAR/05_BSW-General/01_learning/02_standard_and_platform_types.md).

#### 3. Worked Example
A 16-bit timer counts up at 1 MHz and wraps every 65.536 ms. A pulse starts at count 65,000 and
ends at count 1,000.

```c
#include <stdint.h>

uint16_t elapsed_us(uint16_t start, uint16_t end)
{
    return (uint16_t)(end - start);
}
```

1. Both operands are promoted: on a 32-bit target `1000 - 65000` is the `int` value −64,000.
2. The cast reduces it modulo 65,536: −64,000 + 65,536 = 1,536 µs. That is right: 536 counts to the
   wrap plus 1,000 after it.
3. Without the cast, `if (end - start > 1500)` compares −64,000 and never fires.

#### 4. Elsewhere

| Need | C (`stdint.h`) | AUTOSAR | Linux kernel |
|---|---|---|---|
| Exact 8 bits | `uint8_t` | `uint8` | `u8` |
| At least 8 bits, fast | `uint_fast8_t` | `uint8_least` | none |
| At least 8 bits, small | `uint_least8_t` | none | none |
| True / false | `bool` (`stdbool.h`; a keyword from C23) | `boolean` | `bool` |

The trap is the word *least*: AUTOSAR's `_least` types are chosen for speed, so they correspond to
C's `_fast` types. MISRA C:2012 Directive 4.6 asks for size-indicating typedefs; both families fit.
C23 also requires two's complement for all signed integers.

**Related**
- [06 Fixed-point arithmetic](06_fixed_point_arithmetic.md) · [14 Bitwise operators and masks](14_bitwise_operators_and_masks.md) · [08 C99 subset and coding rules](08_c99_subset_and_coding_rules.md)
- [Standard and platform types](../../../19_AUTOSAR/05_BSW-General/01_learning/02_standard_and_platform_types.md)

### Summary Section
(I write this part myself, from memory, after practising.)
