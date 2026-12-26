---
id: cpp-n-20-constexpr-and-compile-time
title: constexpr and compile-time computation
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[dcl.constexpr], [expr.const], [stmt.if], [dcl.dcl] (static_assert), [basic.start.static]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[dcl.constexpr] (consteval), [dcl.constinit]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "C++ Core Guidelines", section: "Con.5, ES.31, F.4, P.5", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
status: reviewed
---

# Cornell Notes

## Topic: constexpr and compile-time computation

### Cue Column
- What is the difference between `const` and `constexpr`?
- When does a `constexpr` function run at compile time, and when not?
- What do `consteval` and `constinit` add?
- How does a lookup table get into flash without a script?
- What can `static_assert` check?
- What happens to the branch that `if constexpr` does not take?
- Why does `constexpr` help with the start-up of a microcontroller?

### Notes Section

#### 1. Essence

| Word | On | Meaning |
|---|---|---|
| `#define N 8` | – | Text; no type, no scope |
| `const int n = f();` | Variable | Cannot be changed afterwards; may be computed at run time |
| `constexpr int n = 8;` | Variable | Value known at compile time, and `const` |
| `constexpr int f(int)` | Function | *Can* run at compile time, also at run time |
| `consteval int f(int)` (C++20) | Function | *Must* run at compile time |
| `constinit int n = 8;` (C++20) | Static variable | Initialised at compile time, may change later |

*From top to bottom the compiler gets more precise information. `const` alone says nothing about when the value is computed.*

![A constexpr table is calculated by the compiler. static_assert checks it. The finished values go into flash and the target only reads them.](assets/20_constexpr_and_compile_time-table.svg)
*The work is done before the program exists. The target finds a finished table.*

**The idea:** what is known while compiling should also be calculated then. The result goes into flash as a constant, needs no time on the target and
can be checked before the program runs once.

**A `constexpr` variable** can be used where the language demands a constant: array sizes, `case` labels, template arguments. It replaces
nearly every `#define` for numbers. It has a type and a scope, and the debugger knows it. If nobody takes its address, it needs no memory.

**A `constexpr` function** is a normal function with a permission. Whether it runs at compile time depends on the call:

```cpp
constexpr std::uint32_t baud_divider(std::uint32_t clock, std::uint32_t baud)
{
    return (clock + baud / 2u) / baud;           // rounded
}

constexpr auto divider = baud_divider(84'000'000u, 115'200u);   // compile time: guaranteed
static_assert(divider == 729u);

std::uint32_t at_run_time(std::uint32_t baud) { return baud_divider(84'000'000u, baud); }
```

Only a context that *needs* a constant guarantees the early evaluation: a `constexpr` variable, `static_assert`, an array size. For
`auto d = baud_divider(84'000'000u, 115'200u);` the optimiser decides.

At compile time there is no undefined behaviour: an overflow, an index outside the array or a division by zero is an *error message*. This makes a
`static_assert` with a `constexpr` function a very strict unit test.

**What is allowed inside** has grown: C++11 only one `return`; C++14 loops and local variables; C++17 lambdas; C++20 also `new` with `delete`
before the end, and `std::vector` in newer libraries. Not allowed are I/O, reading a `volatile` object, and `reinterpret_cast`. So a register
address cannot be a `constexpr` pointer; store the address as a number and convert at the access.

**`static_assert(condition, "text")`** stops the build if the condition is false. Good uses: size of a frame structure, a table with one entry
per enumerator, a baud rate error below 2 %, a stack size that is a multiple of 8. It costs nothing in the program.

**`if constexpr`** selects a branch while compiling. In a template the other branch is thrown away and need not fit the type:

```cpp
template <typename T>
int to_int(const T &v)
{
    if constexpr (std::is_arithmetic_v<T>) {
        return static_cast<int>(v);
    } else {
        return static_cast<int>(v.size());       // not compiled for numbers
    }
}
```

This replaces many `#if` blocks and has one advantage over them: outside templates both branches are still checked for correct syntax and types.

**Start-up.** A global object with a `constexpr` constructor and constant arguments is *constant initialised*: its bytes are in the image, no
code runs before `main`, and the question of order between files disappears ([note 01](01_program_structure_and_compilation.md)). `constinit` demands this and
reports an error if it is not possible. A `constexpr` object can be placed in flash instead of RAM.

**Common mistakes**
- Believing that `const` means "in flash". `const int n = read_adc();` is computed at run time and lies in RAM.
- A large local `constexpr` table without `static`: the compiler may build it on the stack at each call. Write `static constexpr`, or put it
  at namespace scope.
- `constexpr` in a header without `inline`: allowed, but each file may get its own copy of a table. Use `inline constexpr`.
- Large computations: the build becomes slow, and compilers have a step limit (`-fconstexpr-ops-limit` in GCC).

#### 2. In the Reference Package
Tables and constants come from generators: scripts read descriptions and write C headers. System constants are repeated in the data
headers of all users, and a guard with `#error` stops the build if two values differ
([System constants](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/04_system_constants_and_conditions.md)).
A `constexpr` with `static_assert` can replace small tables of this kind, but not data that calibration tools must change later.

#### 3. Worked Example
[crc_table.cpp](../02_example/20_constexpr_and_compile_time/crc_table.cpp) lets the compiler fill the 256 entries of a CRC-8 table (polynomial `0x07`):

```cpp
constexpr std::array<std::uint8_t, 256> make_table()
{
    std::array<std::uint8_t, 256> table{};
    for (unsigned i = 0; i < 256u; ++i) {
        unsigned crc = i;
        for (int bit = 0; bit < 8; ++bit) {
            crc = (crc & 0x80u) ? ((crc << 1) ^ 0x07u) : (crc << 1);
        }
        table[i] = static_cast<std::uint8_t>(crc);
    }
    return table;
}

inline constexpr auto crc_table = make_table();
static_assert(crc_table[1] == 0x07);
```

1. *Check during the build:* the program contains `static_assert(crc8("123456789") == 0xF4)`, the known check value of this CRC. A wrong
   polynomial would stop the compiler.
2. *Memory:* 256 bytes in `.rodata`, that is flash; no RAM and no start-up code.
3. *Speed:* one table access per byte instead of eight passes of the inner loop.
4. The C function of [note 01](01_program_structure_and_compilation.md) gives the same `0xF4` bit by bit.

#### 4. Elsewhere

| Language | Compile-time computation |
|---|---|
| C | Macros, constant expressions; `constexpr` for objects only (C23) |
| Rust | `const fn`, `const` |
| Zig | `comptime`: any code |
| D | Ordinary functions, where a constant is needed |
| Build systems | A script that writes a table as a source file |

**Related**
- [03 Types and initialisation](03_types_variables_and_initialization.md) · [19 Templates](19_templates.md) · [25 C++ on microcontrollers](25_cpp_on_microcontrollers.md)
- [C: conditional compilation and checks](../../01_C/01_learning/22_conditional_compilation_and_checks.md)

### Summary Section
(I write this part myself, from memory, after practising.)
