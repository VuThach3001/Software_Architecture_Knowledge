---
id: cpp-n-01-program-structure-and-compilation
title: Program structure and compilation
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[lex.phases], [basic.def.odr], [basic.start], [dcl.link]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "GCC manual", section: "Compiling C++ Programs", url: "https://gcc.gnu.org/onlinedocs/gcc/Invoking-G_002b_002b.html" }
    - { title: "Itanium C++ ABI", section: "5.1 External Names (a.k.a. Mangling)", url: "https://itanium-cxx-abi.github.io/cxx-abi/abi.html" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: draft
---

# Cornell Notes

## Topic: Program structure and compilation

### Cue Column
- What happens between `main.cpp` and a program that runs?
- What does `g++` do that `gcc` does not?
- What may stand in a header, and what must stand in one source file only?
- Why does the linker not find a C function that is clearly in the library?
- Which code runs before `main`, and who starts it on a microcontroller?
- Which compiler options belong in every build?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["main.cpp<br/>+ headers"] -->|preprocessor| B["translation unit"]
    B -->|compiler| C["main.o<br/>mangled names"]
    D["filter.cpp<br/>+ headers"] --> E["filter.o"]
    C --> F{{linker}}
    E --> F
    G["C library, libstdc++"] --> F
    F --> H["program"]
```
*Each `.cpp` file is compiled alone. Only the linker sees the whole program, and it knows names, not types.*

**The same pipeline as C.** The preprocessor pastes headers into the source file, and the result is a *translation unit*. The compiler
turns each one into an object file, and the linker joins them. `#include <x>` looks in the system folders; `#include "x"` looks next to the
including file first.

**`g++` or `gcc`?** Both are front doors to the same compilers, and both choose the language from the file ending: `.cpp` is C++ for either.
There are two differences:

- `g++` links the C++ standard library. `gcc main.cpp` compiles, but the link step reports undefined references such as `std::cout`.
- `g++` treats a `.c` file as C++. Compile C files with `gcc` (or put `-x c` before them).

**Declare many times, define once.** This *one-definition rule* decides what a header may hold ([basic.def.odr]):

| In a header | Not in a header |
|---|---|
| Function declarations | Ordinary function definitions |
| Class definitions, with member functions defined inside | Global variables without `inline` or `const` |
| `inline` functions and variables, templates, `constexpr` | `using namespace` |

An ordinary function defined in a header works as long as *one* file includes it. With the second file the linker reports a multiple
definition. An include guard does not help: it protects one translation unit, not the program. If two files hold *different* definitions of
the same class or inline function, no tool has to tell you, and the program is wrong.

**Name mangling.** C++ allows several functions with the same name, so the object file stores name *and* parameter types. `int add(int, int)`
becomes `_Z3addii` with GCC and Clang. A C compiler stores plain `add`. To call C code from C++, or to give C code a function it can find,
switch the mangling off:

```cpp
#ifdef __cplusplus
extern "C" {                 // C linkage: plain names
#endif
uint8_t crc8(const uint8_t *data, size_t len);
#ifdef __cplusplus
}
#endif
```

`extern "C"` changes the name only. The body may use all of C++, but two such functions cannot share one name. Interrupt handlers need it too:
the vector table looks for `TIM2_IRQHandler`, not for its mangled form. If you forget it, a weak default handler stays in place, and nobody warns.

**`main` is not the first code that runs.** Global objects with constructors are initialised before it. On a PC the C runtime does this; on
a microcontroller the start-up code must call the list of constructors, normally the section `.init_array`. If that loop is missing, global
objects contain only zeros. Inside one file the order is top to bottom. Between files it is not specified, so a global constructor must not
use a global of another file.

`main` returns `int`; reaching its end means `return 0`. In C++ a program must not call `main` itself. On a microcontroller it normally never returns.

**Options for every build**

| Option | Effect |
|---|---|
| `-std=c++17` | Fixes the language version; the default changes with the compiler |
| `-Wall -Wextra -Wpedantic` | Useful warnings, plus everything outside the standard |
| `-Wshadow -Wconversion` | Hidden names, silent narrowing |
| `-O0 -g` or `-Og -g` | Debugging |
| `-O2`, `-Os` | Speed, size |
| `-fno-exceptions -fno-rtti` | Usual on small targets ([note 25](25_cpp_on_microcontrollers.md)) |

The macro `__cplusplus` shows the version in the code: `201703L` for C++17, `202002L` for C++20.

#### 2. In the Reference Package
These notes record no C++ there: the project's compile group builds C files with `-c99`
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
The pipeline of object files and linker is the same. A C++ module added to such a project would need `extern "C"` on both sides of its interface.

#### 3. Worked Example
[main.cpp](../02_example/01_program_structure_and_compilation/main.cpp) calls a CRC function from
[crc8.c](../02_example/01_program_structure_and_compilation/crc8.c), a real C file:

```text
crc8("123456789") = 0xF4
static object ready before main: yes
```

| Object file | Name that `nm` shows |
|---|---|
| `crc8.o`, compiled as C | `crc8` |
| `main.o` with `extern "C"` | `crc8`, undefined: the linker connects the two |
| `main.o` without `extern "C"` | `_Z4crc8PKhj` on a 32-bit Arm target: *undefined reference* |

Read the last name from left to right: `_Z`, 4 letters `crc8`, **P**ointer to **K**onst **h** (`unsigned char`), **j** (`unsigned int`).
`c++filt` translates such names back.

#### 4. Elsewhere

| Environment | Difference |
|---|---|
| Visual C++ | `cl /std:c++17 /W4 /EHsc`; another mangling, so object files do not mix with GCC |
| C | No mangling; `inline` has other rules ([C note 07](../../01_C/01_learning/07_inline_and_static_functions.md)) |
| C++20 modules | `import filter;` replaces textual inclusion; build tools still differ in support |
| Rust, Go | No headers; the compiler reads the interface from the module or package |

**Related**
- [02 Namespaces](02_namespaces_and_linkage.md) · [07 Functions and overloading](07_functions_and_overloading.md) · [25 C++ on microcontrollers](25_cpp_on_microcontrollers.md)
- [C: multi-file programs and make](../../01_C/01_learning/09_multi_file_programs_and_make.md) · [C: header roles](../../01_C/01_learning/05_header_roles_and_include_hubs.md)

### Summary Section
(I write this part myself, from memory, after practising.)
