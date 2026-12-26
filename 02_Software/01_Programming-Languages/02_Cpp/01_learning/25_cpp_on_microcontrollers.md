---
id: cpp-n-25-cpp-on-microcontrollers
title: C++ on microcontrollers
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[intro.compliance] (freestanding), [compliance], [dcl.type.cv], [basic.start.dynamic]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[depr.volatile.type]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "GCC manual", section: "Options Controlling C++ Dialect; Code Gen Options", url: "https://gcc.gnu.org/onlinedocs/gcc/C_002b_002b-Dialect-Options.html" }
    - { title: "C++ Core Guidelines", section: "Per.7, Per.11, CP.200", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: C++ on microcontrollers

### Cue Column
- Which C++ features cost nothing on the target?
- Which features cost memory or time that is hard to predict?
- What do `-fno-exceptions`, `-fno-rtti` and `-fno-threadsafe-statics` remove?
- What must the start-up code do for C++ that it does not do for C?
- How do you write an interrupt handler in C++?
- How does a type describe a register block without extra code?
- Which rule sets exist for C++ in safety-related software?

### Notes Section

#### 1. Essence

| Costs nothing or less than by hand | Small, known price | Avoid, or only at start-up |
|---|---|---|
| Namespaces, `enum class`, references | Virtual functions: a table in flash, 4 bytes per object | Heap in the control loop: `new`, `vector`, `string`, `map` |
| Classes, constructors, RAII | `std::function` without heap | Exceptions, if time must be bounded |
| `constexpr`, `static_assert` | Local `static` objects | RTTI: `dynamic_cast`, `typeid` |
| `std::array`, `span`, `string_view`, `optional` | Templates: one version per type | `<iostream>`, `<regex>`, locale |
| Algorithms and lambdas | | `std::thread` without an operating system |

*The left column makes a small program safer at no cost. The right column decides whether C++ has a bad name in a project.*

![Measured flash size of tiny programs for a Cortex-M4 with GCC 10 and Os: baseline 484 bytes, lambda 488, virtual functions 572, vector 1632, map 2100, exceptions 8976, cout 161111 bytes.](assets/25_cpp_on_microcontrollers-flash.svg)
*The first features are nearly free. The two red bars decide whether a program fits into a small flash.*

**Measured.** Flash of tiny complete programs for a Cortex-M4 (GCC 10, `-Os`, newlib-nano, unused sections removed):

| Program | Flash in bytes |
|---|---|
| Reads one variable, writes another | 484 |
| The same through a lambda that captures a value | 488 |
| Error reported by return value | 492 |
| Two classes with a virtual function | 572 |
| `new` and `delete`, or `std::unique_ptr` | about 1,320 |
| `std::vector<int>` with `push_back` | 1,632 |
| `std::map<int, int>` | 2,100 |
| Error reported by `throw` and `catch` | 8,976 |
| `std::cout << "hi"` | 161,111 |

The numbers contain the start-up code of the library. They show the order of magnitude, not your project.

**Compiler options**

| Option | Effect |
|---|---|
| `-fno-exceptions` | No `throw`, `try`; no unwinding tables for your code |
| `-fno-rtti` | No `typeid`; `dynamic_cast` only where no run-time check is needed |
| `-fno-threadsafe-statics` | No lock around the first call of a function with a local `static` object |
| `-ffunction-sections -fdata-sections`, linker `--gc-sections` | Unused functions disappear |
| `-Os`, `-flto` | Small code, inlining across files |

**Freestanding.** Without an operating system the standard demands only a part of the library, for example `<cstdint>`, `<cstddef>`, `<limits>`, `<type_traits>`, `<atomic>`. In practice a bare-metal
toolchain delivers nearly all headers. What needs no heap and no system calls works.

**Start-up.** For C the start-up code copies `.data` and clears `.bss`. C++ needs a third step: it must call the constructors of the global
objects, whose addresses are in the section `.init_array`; with newlib the function `__libc_init_array` does it. If the step is missing, the program
starts, and every object with a non-trivial constructor is empty. Better: `constexpr` constructors, which need no code, and a function
`init()` for the hardware. The order between files is not fixed, and the clock may not be running yet.

**Interrupt handlers.** The vector table contains names in C form, so the handler needs `extern "C"`:

```cpp
class Uart {
public:
    void on_interrupt() { count_.fetch_add(1, std::memory_order_relaxed); }
private:
    std::atomic<std::uint32_t> count_{0};
};

Uart uart2;

extern "C" void USART2_IRQHandler() { uart2.on_interrupt(); }
```

If `extern "C"` is missing, the name is mangled. The weak default handler stays in the table, and the linker reports nothing. Data shared with an
interrupt needs `std::atomic` or a lock; `volatile` alone does not protect a read-modify-write. C++20 marks `reg += 1` on a
`volatile` object as deprecated, because it looks like one access but is two.

**Registers as types.** Describe the block as a `struct` and check it with `static_assert`. A template parameter then selects block and pin at build time:

```cpp
struct GpioRegs { volatile std::uint32_t moder, otyper, ospeedr, pupdr, idr, odr, bsrr; };
static_assert(offsetof(GpioRegs, bsrr) == 0x18);
extern GpioRegs gpio_a;                       // its address is given in the linker script

template <GpioRegs &Port, unsigned N>
struct Pin {
    static_assert(N < 16u, "a port has 16 pins");
    static void set() { Port.bsrr = 1u << N; }
    static void clear() { Port.bsrr = 1u << (N + 16u); }
};
using Led = Pin<gpio_a, 5>;
void led_on() { Led::set(); }
```

**Rules for safety-related code.** MISRA C++:2023 is written for C++17 and has taken over the AUTOSAR C++14 guidelines (to verify). Typical
points: no dynamic memory after start-up, no implicit narrowing, one owner for each resource.

**Bringing C++ into a C project.** Compile C files as C and C++ files as C++, and join them with `extern "C"` headers
([note 02](02_namespaces_and_linkage.md)). Begin with what is free: `enum class`, `constexpr`, `std::array`, RAII locks. Look at the map file after each new library part.

#### 2. In the Reference Package
The compile group of the package builds C99 (`-c99`) with a fixed list of diagnostics raised to errors
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
C++ belongs to the other AUTOSAR platform: Adaptive offers its services as C++ APIs on a POSIX system
([Classic versus Adaptive](../../../19_AUTOSAR/01_Layered-Architecture/01_learning/04_classic_vs_adaptive.md)).

#### 3. Worked Example
[pins.cpp](../02_example/25_cpp_on_microcontrollers/pins.cpp) contains the `Pin` class and runs on the PC, with a normal variable as register block:

```text
set  : bsrr = 0x00000020
clear: bsrr = 0x00200000
mode : moder = 0x00000400
```

1. *Values:* pin 5 is bit 5 = `0x20`. Clearing uses the upper half: bit 21 = `0x200000`. Output mode is `01` in the two bits 10 and 11: `0x400`.
2. *On the target* `led_on()` becomes four instructions: load the address, load 32, store at offset 24, return. A C macro with the fixed address gives the same
   four (GCC 10, `-Os`).
3. *Test without hardware:* the port is a template parameter, so the test passes its own variable. The code under test stays unchanged.
4. *Mistakes found while compiling:* `Pin<gpio_a, 16>` stops at the `static_assert`.

#### 4. Elsewhere

| Language | On microcontrollers |
|---|---|
| C | Every chip, every vendor library |
| Rust | `no_std`, ownership checked by the compiler, `embedded-hal` |
| Go | TinyGo, with a garbage collector |
| Python | MicroPython, interpreted, for larger chips |

**Related**
- [08 Dynamic memory](08_pointers_and_dynamic_memory.md) · [15 Virtual functions](15_virtual_functions_and_interfaces.md) · [17 Exceptions](17_exceptions_and_error_handling.md) · [20 constexpr](20_constexpr_and_compile_time.md)
- [C: volatile and qualifiers](../../01_C/01_learning/02_volatile_const_and_qualifiers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
