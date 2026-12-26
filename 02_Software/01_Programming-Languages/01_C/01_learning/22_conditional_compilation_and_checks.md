---
id: c-n-22-conditional-compilation-and-checks
title: Conditional compilation and compile-time checks
kind: concept
packages: [generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.8" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "5.1.1.2, 6.7.10, 6.10.1, 6.10.3.5, 6.10.4, 6.10.5", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GNU C Preprocessor manual", section: "Conditionals; Diagnostics; Line Control", url: "https://gcc.gnu.org/onlinedocs/cpp/Conditionals.html" }
    - { title: "MISRA C:2012", section: "Rules 20.5, 20.8, 20.9" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap", symbols: ["<Module>_MemMap.h"] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Conditional compilation and compile-time checks

### Cue Column
- What does `#if` do with a name that is not defined, and how do you catch it?
- Why is `#if FEATURE == 1` safer than `#ifdef FEATURE`?
- Which things can `#if` not know, and which tool knows them?
- When do you use `#error`, and when `_Static_assert`?
- What are `#undef` and `#line` good for?
- What does every additional switch cost?

### Notes Section

#### 1. Essence

| Check | Done by | Knows | Example |
|---|---|---|---|
| `#if` + `#error` | Preprocessor | Macros and integer constants only | Unknown board, wrong version |
| `_Static_assert` | Compiler | Types, `sizeof`, enumerators | Size of a frame, length of a table |
| `if` with a constant | Compiler, then removed by the optimiser | Everything, and the code is still compiled | Trace output |
| `assert` | Running program | Values at run time | Pointer is not null ([note 28](28_assert_and_stdlib.md)) |

*The earlier a mistake is found, the cheaper it is. The first two rows cost no byte in the image.*

**The directives.** `#if`, `#elif`, `#else` and `#endif` choose which lines the compiler gets to see. The other lines
are dropped, together with their syntax errors. `#ifdef X` is short for `#if defined(X)`, `#ifndef X` for `#if
!defined(X)`. Only `defined` can be combined: `#if defined(A) && !defined(B)`. C23 adds `#elifdef`, `#elifndef` and
`#warning`; GCC has had `#warning` for a long time as an extension. A macro can come from the source or from the
command line: `-DBOARD=2`; `-DTRACE` alone defines it as 1.

![With BOARD equal to 2 only one line survives. An unknown board stops the build with #error.](assets/22_conditional_compilation_and_checks-branches.svg)
*One value decides which line the compiler gets. `#error` catches a value that nobody thought of.*

**What `#if` can calculate.** Only integer constant expressions after macro replacement: arithmetic, comparisons,
`&&`, `||`, `defined`. The preprocessor runs before types exist, so there is no `sizeof`, no cast and no variable.

> [!WARNING]
> Every name that is still left counts as **0** (6.10.1). This includes misspelled macros *and enumerators*. If
> neither `TARGET` nor `TARGET_B` exists, `#if TARGET == TARGET_B` is `0 == 0`: true. Use `-Wundef`, better
> `-Werror=undef`.

**Three habits for switches**

1. *Always defined, always with a value.* With `#ifdef TRACE`, the line `#define TRACE 0` switches the trace *on*, and
   a forgotten include switches it off silently. `#if TRACE == 1` together with `-Wundef` finds both.
2. *Give defaults in one place:* `#ifndef CHANNELS`, `#define CHANNELS 4`, `#endif`. The build can then override it.
3. *End every choice with `#else` + `#error`.* A new variant then stops the build, and does not quietly take the last
   branch.

**`#error`** stops the translation with your message (6.10.5). Write what to do, not only what is wrong: `"BOARD is
not set: use -DBOARD=1 or -DBOARD=2"`. GCC goes on for a while, so other errors may follow; read the *first* one.

**`_Static_assert(condition, "text");`** (C11, 6.7.10) is a declaration, so it may stand at file scope, in a function
or in a struct. `<assert.h>` defines the nicer name `static_assert`; in C23 this is a keyword, and the text is
optional. Good candidates are agreements between two places:

```c
_Static_assert(sizeof(Frame) == 8u, "a frame must have 8 bytes");
_Static_assert(sizeof names / sizeof names[0] == CMD_COUNT,
               "names[] and enum command differ");
```

**`#undef NAME`** removes a macro; for an unknown name it does nothing. Useful cases are few: helper macros that
should not leave a header, X-macros, and headers that are included several times on purpose. Undefining and redefining
a macro in the middle of a file makes the meaning of a name depend on the line.

**`#line 100 "model.txt"`** makes the compiler report the next line as line 100 of `model.txt`; `__LINE__` and
`__FILE__` change as well. Code generators use it, so that an error points to the source that people edit.

**What switches cost.** Each independent on/off switch doubles the number of possible programs: ten switches give
1,024 variants, and CI builds perhaps five. A branch that nobody builds rots. Therefore keep `#if` out of function
bodies, put variants into separate files that the build selects, and prefer a plain `if (TRACE_ENABLED)` where the
code compiles in all variants. Macros themselves are in [note 04](04_macro_layers_and_compiler_abstraction.md),
include guards in [note 05](05_header_roles_and_include_hubs.md).

#### 2. In the Reference Package
- **`#error` as a net.** Each generated `<Module>_MemMap.h` header is one `#if defined … #elif … #error`
  chain: an unknown section name stops the compile. In `CanIf_MemMap.h`, for example, the matching branch also removes
  its keyword with `#undef` ([Memory map header generation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/03_memory_map_header_generation.md),
  [Memory mapping](../../../19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md)).
- **Same constant, many headers.** A system constant is repeated in the data header of every user. A guard with `#elif` and
  `#error` stops the build if two values differ ([System constants](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/04_system_constants_and_conditions.md)).
- **Undefined macros** in `#if` are errors in this build ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
- AUTOSAR compares switches with `STD_ON` and does not test them with `#ifdef` ([Configuration classes](../../../19_AUTOSAR/05_BSW-General/01_learning/08_config_classes_precompile_link_postbuild.md)), and
  modules check each other's release with `#if` and `#error` (SWS_BSWGeneral 5.1.8, [Version checks](../../../19_AUTOSAR/05_BSW-General/01_learning/07_version_checks.md)).

#### 3. Worked Example
[build_checks.c](../02_example/22_conditional_compilation_and_checks/build_checks.c) needs a board number. The large
board must have a frame of 8 bytes: one per channel plus 4 reserved.

| Build option | First message, or output |
|---|---|
| none | `#error "BOARD is not set: use -DBOARD=1 or -DBOARD=2"` |
| `-DBOARD=7` | `#error "unknown BOARD"` |
| `-DBOARD=2` | `board 2: 4 channels, trace off, frame 8 bytes` |
| `-DBOARD=2 -DCHANNELS=9` | `static assertion failed: "a frame must have 8 bytes"` |

In the last case the preprocessor was satisfied: 9 is a fine number. Only the compiler can calculate 9 + 4 = 13 bytes
and object.

**The zero trap, really compiled.** A program with `#define TARGET_A 1` and the line `#if TARGET == TARGET_B` was
built without any `TARGET`. It compiled and printed the text of the branch for B. With `-Wundef`, GCC 13.1 gave two
warnings: `"TARGET" is not defined, evaluates to 0`, and the same for `"TARGET_B"`.

#### 4. Elsewhere

| Language or project | Variants and checks at compile time |
|---|---|
| Linux kernel | Kconfig, `IS_ENABLED(CONFIG_X)` in a normal `if`, `BUILD_BUG_ON` |
| Zephyr | Kconfig and devicetree, `BUILD_ASSERT` |
| C++ | `if constexpr`, `static_assert`, templates |
| Rust | `#[cfg(feature = "x")]`, `const` assertions |
| Go | Build tags for each file |

MISRA C:2012: `#undef` should not be used (Rule 20.5, advisory); the condition of `#if` evaluates to 0 or 1 (20.8,
advisory); all names in it are defined (20.9, required).

**Related**
- [04 Macro layers](04_macro_layers_and_compiler_abstraction.md) · [05 Header roles](05_header_roles_and_include_hubs.md) · [03 Sections and pragmas](03_sections_and_pragmas.md)
- [The compile pipeline](../../../05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md)

### Summary Section
(I write this part myself, from memory, after practising.)
