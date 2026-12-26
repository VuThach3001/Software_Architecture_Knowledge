---
id: c-n-04-macro-layers-and-compiler-abstraction
title: Macro layers and compiler abstraction
kind: concept
packages: [NeoCel, NeoCdGen, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1.3, 8.2" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.4.2.2, 6.10.3, 6.10.3.2, 6.10.3.3, 6.10.3.4, 6.10.8", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GNU C Preprocessor manual", section: "Macros", url: "https://gcc.gnu.org/onlinedocs/cpp/Macros.html" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Compiler.h, FUNC, P2VAR, LOCAL_INLINE] }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen" }
status: reviewed
---

# Cornell Notes

## Topic: Macro layers and compiler abstraction

### Cue Column
- What does the preprocessor really do with a macro, and what does it not know?
- Why does every parameter and the whole body need parentheses?
- Which bug do parentheses *not* cure?
- What do `#` and `##` do, and why does a second macro level matter?
- Why is a multi-statement macro wrapped in `do { … } while (0)`?
- When is a macro still the right tool, given `const`, `enum` and `static inline`?
- How does a macro layer make one source fit several compilers?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Portable source<br/>LOCAL_INLINE, FUNC(…)"] --> L["Abstraction header<br/>one per compiler"]
    L -->|"GCC"| G["static inline"]
    L -->|"other compiler"| O["its own keywords"]
```
*A macro layer gives a stable name to something that differs per compiler. The source uses the name; one header knows the spelling.*

**Text, not values.** A macro replaces tokens before the compiler checks types or knows any variable. An
*object-like* macro names a constant; a *function-like* macro has parameters:

```c
#define BUFFER_SIZE   64u
#define SQUARE_BAD(x) x * x
#define SQUARE(x)     ((x) * (x))
```

`SQUARE_BAD(a + 1)` becomes `a + 1 * a + 1`. So put parentheses around each parameter and around the
whole body. They do not help with **double evaluation**: `SQUARE(i++)` still increments twice, which is
undefined behaviour. Only a function evaluates its argument once.

![SQUARE_BAD(a + 1) becomes a + 1 * a + 1 and gives 7. With parentheses the result is 16.](assets/04_macro_layers_and_compiler_abstraction-text-replacement.svg)
*A macro replaces text and knows no values. The parentheses keep the argument together.*

**The two operators.** `#x` turns the argument into a string; `a ## b` joins two tokens into one. Both use
the argument *as written*, before expansion, so a second level is needed to expand it first
(6.10.3.1–6.10.3.3):

```c
#define STR_(x)  #x
#define STR(x)   STR_(x)
#define VERSION  42
/* STR_(VERSION) gives "VERSION", STR(VERSION) gives "42" */
```

**Statement macros.** A body of several statements goes into `do { … } while (0)`: it then acts as one
statement, takes a semicolon and is safe in an `if … else` without braces. A backslash at the very end
of a line continues the definition.

**X-macros.** One list, used several times with different meanings, keeps an enum and a table in step:

```c
#define COMMANDS(X) X(start) X(stop) X(status)

#define AS_ENUM(n)  CMD_##n,
#define AS_NAME(n)  #n,
enum command { COMMANDS(AS_ENUM) CMD_COUNT };
static const char *const names[CMD_COUNT] = { COMMANDS(AS_NAME) };
```

**Predefined names.** `__FILE__`, `__LINE__`, `__DATE__`, `__TIME__` and `__STDC_VERSION__` (199901L for C99,
201112L for C11, 201710L for C17, 202311L for C23) are standard macros (6.10.8). `__func__` is
standard too, since C99, but it is not a macro: it behaves like a local array with the function's
name (6.4.2.2). `__DATE__` and `__TIME__` make a build impossible to reproduce bit for bit.

**Macro or something else?**

| Need | Prefer | Why |
|---|---|---|
| Integer constant | `enum`, or a macro if `#if` needs it | An enumerator is visible in the debugger |
| Typed constant, table | `static const` | Has a type and an address |
| Small helper function | `static inline` ([note 07](07_inline_and_static_functions.md)) | Type checks, one evaluation, can be stepped through |
| Token building, `__LINE__`, conditional code, compiler keywords | Macro | Nothing else can do it |

The old argument that a macro is faster than a function no longer holds: with optimisation on, a
small `static inline` function normally gives the same code. `cc -E file.c` shows what a macro expanded to.

#### 2. In the Reference Package
Two macro layers are stacked:

- **Compiler abstraction.** `_neoout/Compiler.h`, generated from `NeoCel`, defines `FUNC`, `P2VAR`,
  `CONST`, `INLINE` and `LOCAL_INLINE` (SWS_CompilerAbstraction 7.1.3, 8.2). On this flat 32-bit target
  `FUNC(rettype, memclass)` is just `rettype`; `LOCAL_INLINE` is a forced static inline, or plain
  `static` in the SIL build. The why and the class names are in
  [Compiler abstraction](../../../19_AUTOSAR/05_BSW-General/01_learning/03_compiler_abstraction.md).
- **Generator runtime.** Model-generated code calls service macros from `NeoCdGen` (folder
  `CodeGen`), for example arithmetic with and without limitation, so a new generator version and the
  macros must fit together. See
  [Model-generated application code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/08_model_generated_application_code.md).

The build warns about undefined macros in `#if` (`-Wundef`) and promotes that diagnostic to an error, because a
mistyped name would silently count as 0.

#### 3. Worked Example
A small self-written layer, and what it saves:

```c
/* toolchain.h */
#if defined(__GNUC__)
#  define ALWAYS_INLINE  static inline __attribute__((always_inline))
#  define NO_RETURN      __attribute__((noreturn))
#elif defined(__ICCARM__)
#  define ALWAYS_INLINE  _Pragma("inline=forced") static inline
#  define NO_RETURN      __noreturn
#else
#  error "toolchain.h: unknown compiler"
#endif
```

A driver writes `ALWAYS_INLINE uint32_t bit(uint32_t n) { return UINT32_C(1) << n; }` once. Moving to a third
compiler means one new branch here and no change in the drivers. The `#error` matters: without it, an unknown
compiler would fail later with a misleading message. Clang also defines `__GNUC__`, so a Clang branch must come first.

#### 4. Elsewhere

| Project | Its macro layer |
|---|---|
| Arm CMSIS | `cmsis_compiler.h`: `__STATIC_INLINE`, `__PACKED`, `__WEAK` |
| Zephyr | `zephyr/toolchain.h`: `ALWAYS_INLINE`, `__packed`, `BUILD_ASSERT` |
| Linux kernel | `compiler_attributes.h`, and `min()` built from GNU statement expressions to evaluate once |
| C++ | `constexpr`, templates and `inline` replace most macros |

MISRA C:2012 advises a function instead of a function-like macro where both work (Directive 4.9),
requires parentheses around expanded parameters (Rule 20.7) and advises against `#` and `##` (Rule 20.10).

**Related**
- [22 Conditional compilation and checks](22_conditional_compilation_and_checks.md) · [05 Header roles and include hubs](05_header_roles_and_include_hubs.md)
- [The compile pipeline](../../../05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md)

### Summary Section
(I write this part myself, from memory, after practising.)
