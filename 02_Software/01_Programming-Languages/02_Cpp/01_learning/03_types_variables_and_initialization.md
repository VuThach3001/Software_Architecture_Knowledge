---
id: cpp-n-03-types-variables-and-initialization
title: Types, variables and initialisation
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[basic.fundamental], [dcl.init], [dcl.init.list], [dcl.enum], [stmt.dcl], [dcl.spec.auto]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "ES.20, ES.21, ES.23, Enum.3", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Platform_Types.h] }
status: reviewed
---

# Cornell Notes

## Topic: Types, variables and initialisation

### Cue Column
- What is the difference between `int x;`, `int x{};` and `int x = 5.7;`?
- Which initialisation refuses to lose data?
- Why does `Timer t();` not create a timer?
- What does `auto` keep of the original type, and what does it drop?
- What does an `enum class` do better than an `enum`?
- When is a `static` local variable initialised?
- Why does printing a `uint8_t` show a letter?

### Notes Section

#### 1. Essence

| Written | Name | Result for an `int` | Narrowing |
|---|---|---|---|
| `int a;` | Default initialisation | Local: *indeterminate*. Global or `static`: 0 | – |
| `int a{};` | Value initialisation | 0 | – |
| `int a = 5.7;` | Copy initialisation | 5, silently | Allowed |
| `int a(5.7);` | Direct initialisation | 5, silently | Allowed |
| `int a{5.7};` | List initialisation | Does not compile | **Refused** |

*Braces are the only form that protects you. Reading the indeterminate value of the first row is undefined behaviour.*

![Without an initialiser the memory keeps an old value. Empty braces give zero. An equals sign cuts 5.7 to 5 silently. Braces with 5.7 do not compile.](assets/03_types_variables_and_initialization-four-ways.svg)
*Only the braces of the last line notice that 0.7 would be lost.*

**A variable has a type, a name, a lifetime and a scope.** Declare it at the point where you know its first value, and always give
one. The compiler warns about some uninitialised reads, not about all.

**Narrowing** is a conversion that can lose information: `double` to `int`, `int` to `uint8_t`, `int` to `float`. Braces refuse it unless the
source is a constant that fits: `uint8_t a{200};` is fine, `uint8_t a{300};` is an error.

```cpp
int raw = 300;
std::uint8_t a = raw;               // 44: the upper bits are lost
std::uint8_t b{raw};                // error: narrowing
std::uint8_t c{static_cast<std::uint8_t>(raw)};   // 44, and everybody sees it
```

**Two traps with brackets**
- `Timer t();` declares a *function* named `t` that returns a `Timer`. Write `Timer t;` or `Timer t{};`.
- `std::vector<int> v(10, 0);` has ten elements, `std::vector<int> v{10, 0};` has two. If a class has a constructor for a list, braces choose it.

**Built-in types.** The standard fixes only minimum sizes: `short` and `int` 16 bits, `long` 32, `long long` 64, `char` exactly
one byte. For registers, buses and memory use `<cstdint>`: `std::uint8_t` … `std::uint64_t`.

| Type | Point to remember |
|---|---|
| `char` | Separate type; signed on x86, unsigned on Arm. Use it for text only |
| `std::uint8_t` | Normally `unsigned char`, so `std::cout` prints a *character* |
| `bool` | `true` or `false`; every value except 0 converts to `true` |
| `float`, `double` | 32 and 64 bits with about 7 and 16 significant digits on common targets. `0.1` is a `double`, `0.1f` a `float` |
| `std::size_t` | Unsigned type of `sizeof` and of container sizes |

`std::numeric_limits<T>::max()` from `<limits>` gives the range of any arithmetic type, without a macro.

**Literals:** `0b1010'0001` (binary, `'` separates digits), `0xFF`, `12U`, `12UL`, `12.5F`, `'A'`, `"text"`.
A leading zero means octal: `010` is 8.

**`auto`** takes the type from the initial value. It drops a top-level `const` and a reference: with `const int &r = x;` the line `auto y = r;` makes
an `int` copy. Write `const auto &y = r;` if you want no copy. Use `auto` where the type is obvious or long, for example for iterators. Do not
use it where the exact width matters.

**Scoped enumerations**

```cpp
enum class State : std::uint8_t { off, starting, running };

State s = State::off;
int n = s;                          // error: no silent conversion
int m = static_cast<int>(s);        // 0
```

An `enum class` keeps its names inside (`State::off`), does not turn into `int` by itself, and lets you choose the size. A plain `enum` puts its
names into the surrounding scope. Note that a value outside the list can still arrive through a cast, so check values from a bus.

**Where variables live**

| Kind | Initialised | Destroyed |
|---|---|---|
| Local | Each time control reaches it | End of its block |
| `static` local | The *first* time control reaches it | End of the program |
| Global, namespace scope | Before `main` | After `main` |

The initialisation of a `static` local is thread-safe since C++11. The compiler adds a hidden flag and a lock for it, if the value is not a
compile-time constant. On a small target `-fno-threadsafe-statics` removes the lock. Global variables are simple to reach, and that is the
problem: every function may change them. Keep global data `constexpr`, or hide it behind functions.

#### 2. In the Reference Package
It is C, with AUTOSAR names for the fixed-width types: the generated `Platform_Types.h` defines `uint8`, `sint16`, `boolean` and `float32`.
On that target `uint32` is `unsigned long`
([Standard and platform types](../../../19_AUTOSAR/05_BSW-General/01_learning/02_standard_and_platform_types.md)). In C++ such a detail has more weight
than in C: `f(unsigned int)` and `f(unsigned long)` are two different overloads.

#### 3. Worked Example
[initialization.cpp](../02_example/03_types_variables_and_initialization/initialization.cpp) prints:

```text
narrowed 300 -> 44
as stream output: 'A', as number: 65
auto copy 1, reference 2
vector(3, 7): 3 elements, vector{3, 7}: 2 elements
calls: 1 2 3
```

1. 300 = 256 + 44. Eight bits keep the 44.
2. A `std::uint8_t` with the value 65 prints as `A`. `static_cast<int>(value)` or the short form `+value` prints the number.
3. `auto copy = r;` is an own variable; `auto &ref = r;` follows the original, which was changed to 2.
4. The two vectors show the bracket trap.
5. `next_id` has a `static` local counter. Its initialisation runs once, so the calls count up.

#### 4. Elsewhere

| Language | Uninitialised variable | Narrowing |
|---|---|---|
| C | Allowed; C23 has `{}` for zero | Silent |
| Rust | Reading it does not compile | Only with `as` or `try_into` |
| Go | Always zero | Explicit conversion needed |
| Python | Not possible: a name appears with its value | Integers have no fixed width |

C++26 plans to make an uninitialised read "erroneous" instead of undefined (to verify in the final standard). The C++ Core Guidelines
recommend: always initialise (ES.20), prefer `{}` (ES.23), prefer `enum class` (Enum.3).

**Related**
- [04 Expressions and conversions](04_expressions_and_conversions.md) · [06 Arrays, vectors and strings](06_arrays_vectors_and_strings.md) · [20 constexpr](20_constexpr_and_compile_time.md)
- [C: fixed-width and platform types](../../01_C/01_learning/01_fixed_width_and_platform_types.md)

### Summary Section
(I write this part myself, from memory, after practising.)
