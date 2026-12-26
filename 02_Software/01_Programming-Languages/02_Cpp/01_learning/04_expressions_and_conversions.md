---
id: cpp-n-04-expressions-and-conversions
title: Expressions, operators and conversions
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[expr], [conv], [intro.execution], [expr.static.cast], [expr.reinterpret.cast]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[expr.spaceship], [utility.intcmp]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "C++ Core Guidelines", section: "ES.40-ES.49, ES.100-ES.103", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Expressions, operators and conversions

### Cue Column
- In which type is `a * b` calculated, and does the target variable matter?
- Why is `-1 < 1u` false?
- What does precedence decide, and what does it *not* decide?
- Which operands are guaranteed to be evaluated first?
- Which of the four casts fits which purpose?
- Why should `(T)x` not appear in C++ code?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    A["Operands of different types"] --> B{"One of them<br/>floating point?"}
    B -->|yes| C["Both become the wider<br/>floating-point type"]
    B -->|no| D["bool, char, short, uint8_t, uint16_t<br/>become int (promotion)"]
    D --> E{"Same signedness?"}
    E -->|yes| F["Wider type wins"]
    E -->|no| G["Unsigned wins, unless the signed<br/>type can hold all its values"]
```
*The compiler converts before it calculates. The type of the variable on the left of `=` plays no part.*

![Both operands are int, so the division is an int division with the result 0. Only then is the result converted to double. With 1.0 the other operand is converted first and the result is 0.5.](assets/04_expressions_and_conversions-one-half.svg)
*The variable on the left is asked last. One operand with a decimal point changes the whole calculation.*

**An expression has a type and a value.** The type comes from the operands alone. The three classic errors follow from this:

| Code | Result | Reason |
|---|---|---|
| `double r = 1 / 2;` | 0.0 | `int / int` is an `int` division |
| `std::int64_t us = ms * 1000;` with `int ms = 3'000'000` | Overflow, undefined | Calculated in `int`, widened too late |
| `if (-1 < 1u)` | false | −1 becomes 4,294,967,295 |

Cure for the first two: convert *one operand* before the operation: `static_cast<double>(1) / 2`. For the third, compare signed with signed.
C++20 has `std::cmp_less(-1, 1u)`, which compares the mathematical values.

**Unsigned numbers wrap around, signed numbers must not overflow.** Signed overflow is undefined, and the optimiser relies on it. `v.size() - 1`
for an empty container is a huge number, not −1. Write `i + 1 < v.size()` instead of `i < v.size() - 1`.

**Operators worth a remark**
- `%` gives the remainder with the sign of the *left* operand: `-7 % 3` is −1. It exists for integers only.
- `++i` changes and returns `i`; `i++` returns the old value, so it needs a copy. For an `int` there is no difference in speed; for an iterator there
  can be. Prefer `++i`.
- `&&` and `||` stop as soon as the result is known: `p != nullptr && p->ready()` is safe. The words `and`, `or`, `not` are legal alternatives.
- An assignment is an expression. `if (x = 5)` assigns and is always true; `-Wall` warns.
- `a <=> b` (C++20) returns *less, equal or greater* in one step. Its main use is to generate the comparison operators of a class
  ([note 13](13_operator_overloading.md)).

**Precedence is not order of evaluation.** Precedence says how operators group: `a + b * c` is `a + (b * c)`. It does not say whether `a` or
`c` is *read* first. That matters only if the parts have side effects:

```cpp
int next();                      // returns 1, 2, 3 ...
int f(int a, int b);
int r = f(next(), next());       // f(1, 2) or f(2, 1): both allowed
```

| Construct | Guaranteed order (C++17) |
|---|---|
| `a && b`, `a \|\| b`, `a, b`, `a ? b : c` | Left first |
| `a << b`, `a >> b`, `a[b]` | Left first |
| `a = b`, `a += b` | **Right** first |
| `f(a, b)` | Arguments one after the other, order open |
| `a + b`, `a * b`, `a == b` | None at all |

So `i++ + i++` is undefined, still today. One side effect per statement keeps you away from the whole subject. For grouping, write
parentheses when `&`, `|`, `<<` meet a comparison: `==` binds more tightly than `&`.

**The four casts**

| Cast | Does | Example |
|---|---|---|
| `static_cast<T>` | Conversions with a meaning, checked by the compiler | `double` to `int`, `enum class` to number, `void *` back to `T *` |
| `const_cast<T>` | Removes or adds `const` | Calling an old C interface that lacks `const` |
| `reinterpret_cast<T>` | Reads the same bits as another pointer type or address | Register address, byte view of an object |
| `dynamic_cast<T>` | Checks at run time inside a class hierarchy | Rare; needs RTTI ([note 15](15_virtual_functions_and_interfaces.md)) |

The C form `(T)x` tries `const_cast`, `static_cast` and `reinterpret_cast` in turn, and takes the first that compiles. After a type
changes elsewhere, the same line may silently become a more dangerous cast. The named forms cannot do this, and you can search for them.
`-Wold-style-cast` finds the old ones.

> [!WARNING]
> `reinterpret_cast<float *>(&word)` and reading through it breaks the aliasing rule and is undefined. To look at the bits of another type, use
> `std::memcpy`, or `std::bit_cast` in C++20.

#### 2. In the Reference Package
C has the same conversion rules, so the traps are the same. The compiler run enables `-Wshadow` and `-Wundef` and turns some diagnostics into
errors ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
Scaled integers replace most mixed arithmetic with floating point ([C note 06](../../01_C/01_learning/06_fixed_point_arithmetic.md)).

#### 3. Worked Example
An ADC returns 0 … 4095 for 0 … 3300 mV. [conversions.cpp](../02_example/04_expressions_and_conversions/conversions.cpp) computes
the voltage for the raw value 2048 in four ways:

| Expression | Result | Comment |
|---|---|---|
| `raw / 4095 * 3300` | 0 | Integer division first |
| `raw * 3300 / 4095` | 1650 | Fits: 6,758,400 is below $2^{31}$ |
| `std::uint16_t{…}` of `raw * 3300`, then `/ 4095` | 2 | Intermediate value cut to 16 bits: 8,192 |
| `static_cast<double>(raw) / 4095 * 3300` | 1650.4 | One operand converted first |

1. In row 3, 6,758,400 modulo 65,536 is 8,192, and 8,192 / 4,095 is 2.
2. On a CPU with a 16-bit `int`, row 2 would overflow too. `std::int32_t` for `raw` makes the line portable.
3. The program also shows `-1 < 1u` → `false` and `std::cmp_less(-1, 1u)` → `true`.

#### 4. Elsewhere

| Language | Mixed types |
|---|---|
| C | Same rules; only the `(T)x` cast |
| Rust | No implicit numeric conversion; overflow panics in debug builds |
| Go | No implicit conversion between numeric types; overflow wraps |
| Python | Integers grow; `/` is always a real division, `//` an integer one |
| Java | Fixed sizes, signed only (except `char`), order of evaluation always left to right |

**Related**
- [03 Types and initialisation](03_types_variables_and_initialization.md) · [09 References and value categories](09_references_and_value_categories.md)
- [C: bitwise operators](../../01_C/01_learning/14_bitwise_operators_and_masks.md) · [C: unions and type punning](../../01_C/01_learning/16_unions_and_type_punning.md)

### Summary Section
(I write this part myself, from memory, after practising.)
