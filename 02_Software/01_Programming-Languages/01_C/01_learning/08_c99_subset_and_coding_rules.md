---
id: c-n-08-c99-subset-and-coding-rules
title: "C standards, the C99 subset and coding rules"
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C99 (draft N1256)", section: "Foreword", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1256.pdf" }
    - { title: "ISO C11 (draft N1570)", section: "3.4, 4, 6.7.10, 6.10.8.3, Annex J, Annex K", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Language Standards Supported by GCC", url: "https://gcc.gnu.org/onlinedocs/gcc/Standards.html" }
    - { title: "MISRA C:2012", section: "Rules named in the text" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: draft
---

# Cornell Notes

## Topic: C standards, the C99 subset and coding rules

### Cue Column
- What did C99, C11, C17 and C23 each bring that an embedded developer notices?
- Which C99 features became optional in C11?
- What is the difference between undefined, unspecified and implementation-defined behaviour?
- Why can code with undefined behaviour work for years and then break?
- What is a language subset, and which parts of C does MISRA C restrict?
- What are the three rule categories of MISRA C, and what is a deviation?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C89["C89 / C90<br/>first standard"] --> C99["C99<br/>stdint, inline, //"]
    C99 --> C11["C11<br/>atomics, static assert"]
    C11 --> C17["C17<br/>corrections only"]
    C17 --> C23["C23<br/>attributes, bool, nullptr"]
```
*Five editions. Most embedded projects fix one of them, usually C99 or C11, and switch parts of it off.*

**What each edition brought**

| Edition | Worth knowing |
|---|---|
| C99 | `stdint.h`, `stdbool.h`, `inline`, `restrict`, `//` comments, declarations anywhere and in `for (int i = 0; …)`, designated initialisers, compound literals, flexible array members, VLAs, variadic macros, complex numbers. Implicit `int` and implicit function declarations removed |
| C11 | `_Static_assert`, `_Atomic` and a memory model, `_Generic`, `_Alignas`, `_Noreturn`, anonymous structs and unions, optional `threads.h`; `gets` removed |
| C17 | Defect corrections, nothing new |
| C23 | `bool`, `true`, `false`, `static_assert` as keywords, `nullptr`, `constexpr` objects, `[[attributes]]`, binary literals, `#embed`; two's complement required |

C99 is old and widely supported: all the usual embedded compilers handle it, apart from rarely used corners. Where it met resistance, C11 made
features optional. An implementation can say so with `__STDC_NO_VLA__`, `__STDC_NO_COMPLEX__`,
`__STDC_NO_ATOMICS__` and `__STDC_NO_THREADS__` (6.10.8.3). The "safer" functions with the suffix `_s` (Annex K) are
optional as well, and few libraries provide them.

Choose the edition explicitly. GCC's default is a GNU dialect that changes between versions (`gnu17` from GCC 8, `gnu23` from
GCC 15), so the same file can behave differently after an update. `-std=c99 -pedantic` keeps extensions out.

**Behaviour the standard does not fix** (3.4, listed in Annex J)

| Kind | Meaning | Example |
|---|---|---|
| Implementation-defined | The compiler chooses and documents it | Size of `int`, `>>` of a negative value |
| Unspecified | One of several results, need not be documented | Order in which function arguments are evaluated |
| Undefined | No requirement at all | Signed overflow, access past an array, data race |

Undefined does not mean "crashes". The compiler may *assume* it never happens and optimise on that basis. That is why such code
passes tests at `-O0`, and fails after a compiler update or at a higher optimisation level.

**Subsets and coding rules.** C allows more than a safety-related project can check. A *subset* bans or restricts
constructs that are undefined, hard to analyse or often misread. The best-known one is **MISRA C**. It has *directives*
(need judgement or documents) and *rules* (checkable in the code), in three categories: *mandatory* (no exceptions),
*required* (exception only with a documented **deviation**) and *advisory*. Examples from MISRA C:2012:

| Construct | Guideline | Note |
|---|---|---|
| Recursion | Rule 17.2, required | [21](21_recursion.md) |
| Heap: `malloc`, `free` | Rule 21.3, required | [11](11_stack_heap_and_lifetime.md) |
| Variable-length arrays | Rule 18.8, required | [13](13_vla_flexible_arrays_and_complex.md) |
| `setjmp`, `longjmp` | Rule 21.4, required | [17](17_jumps_goto_and_setjmp.md) |
| `stdio.h` input and output | Rule 21.6, required | [19](19_formatted_io.md) |
| `goto` | Rule 15.1, advisory | [17](17_jumps_goto_and_setjmp.md) |
| Unions | Rule 19.2, advisory | [16](16_unions_and_type_punning.md) |

A rule is a tool against a *class* of errors, not a proof of quality. Its value comes from checking every build with a static
analyser and explaining each deviation.

#### 2. In the Reference Package
- C files are compiled as C99 (`-c99`), with variable-length arrays switched off (`--no_vla`): a subset enforced by the compiler.
- `-Wundef`, `-Wimplicit-int` and `-Wshadow` are on. Four compiler diagnostics are errors: an undefined macro in `#if`,
  a missing `return`, returning a pointer to a local variable, and an implicit function declaration.
- The log of the project's compile group still holds about 29,800 warning lines for 6,551 files. Raising the important ones to
  errors is what keeps them visible
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).

Which MISRA edition applies, and how deviations are recorded, is not in these notes (to verify).

#### 3. Worked Example
**A check that the compiler removes.** The first version tries to detect overflow after the fact:

```c
int next_bad(int x)
{
    if (x + 1 < x) { return INT_MAX; }  /* relies on signed overflow */
    return x + 1;
}

int next_ok(int x)
{
    return (x == INT_MAX) ? INT_MAX : x + 1;
}
```

1. Signed overflow is undefined, so the compiler may treat `x + 1 < x` as always false.
2. Compilers use that: GCC 13 drops the `if` even at `-O0`, and `next_bad(INT_MAX)` returns −2,147,483,648.
3. `next_ok` asks *before* the addition. No undefined step is ever reached.
4. Catch it earlier: `-fsanitize=undefined` reports the overflow in a PC test, and a MISRA checker or static analyser
   can flag it without running the code.

A related tool from C11: `_Static_assert(sizeof(int) == 4, "int must be 32 bits");` turns an assumption into a compile error.

#### 4. Elsewhere

| Rule set | Focus |
|---|---|
| MISRA C:2012 with amendments, MISRA C:2023 | Safety-related embedded C; newer editions cover C11 and C17 |
| SEI CERT C | Security; free to read online |
| Barr Group Embedded C | Style plus bug prevention, short |
| Linux kernel coding style | Readability; uses many GNU extensions |
| AUTOSAR C++14, MISRA C++:2023 | The same idea for C++ |

**Related**
- [22 Conditional compilation and checks](22_conditional_compilation_and_checks.md) · [24 Profiling and static analysis](24_profiling_and_static_analysis.md)
- [Standards and certifications](../../../09_Testing/04_Standards-and-Certifications/README.md)

### Summary Section
(I write this part myself, from memory, after practising.)
