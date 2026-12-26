---
id: c-n-07-inline-and-static-functions
title: Inline and static functions
kind: concept
packages: [NeoCel, Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1.3" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.2, 6.5.7, 6.7.4, 7.23", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "An Inline Function is As Fast As a Macro", url: "https://gcc.gnu.org/onlinedocs/gcc/Inline.html" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Compiler.h, INLINE, LOCAL_INLINE] }
    - { package: Mem, path: "Mem/NvM" }
status: reviewed
---

# Cornell Notes

## Topic: Inline and static functions

### Cue Column
- What does `static` in front of a function change, and what does the compiler gain?
- What does `inline` really mean in C99, given that the compiler decides about inlining?
- Why can a plain `inline` function in a header cause "undefined reference"?
- Why is `static inline` the usual form in headers?
- When does inlining make a program larger or slower?
- What does `_Noreturn` promise, and what if the function returns after all?

### Notes Section

#### 1. Essence

| Declaration | Visible to the linker | Where the body lives |
|---|---|---|
| `void f(void)` | Yes (external linkage) | One `.c` file |
| `static void f(void)` | No (internal linkage) | One `.c` file |
| `static inline void f(void)` | No | Header; each file that includes it has its own copy |
| `inline void f(void)` | Name yes, body no | Header, *plus* one file with `extern inline void f(void);` |

**`static`: private to the file.** A function has external linkage unless you say otherwise (6.2.2).
`static` keeps its name inside the translation unit: another file can have its own `init()` without a clash, and
nobody can call it from outside. The compiler profits too, since it sees every call: it can inline the function,
drop the separate copy, or warn that it is never used. Rule of thumb: every function is `static` until another file needs it.

**What a call costs.** Arguments go into registers or onto the stack, the CPU branches and returns, and registers are
saved. For a two-line function that can be more than the work itself. *Inlining* puts the body in place of the call. The
larger gain is often what follows: with constant arguments, whole branches vanish.

![A normal call jumps to the function and back. After inlining the body stands in the caller.](assets/07_inline_and_static_functions-call-or-inline.svg)
*A call jumps away and comes back. After inlining, only the body is left, in the place of the call.*

**`inline` is not an order.** It suggests that calls be fast; how far that is followed is
implementation-defined (6.7.4). At `-O2` compilers inline small functions without being asked, and at `-O0` GCC inlines
nothing unless forced (`__attribute__((always_inline))`).

What `inline` changes for certain is *linkage*. A plain `inline` definition in C99 provides a body that the compiler
*may* use, but no external definition. If the compiler chooses a normal call, the linker needs one
from somewhere:

```c
/* clamp.h */
inline int clamp(int x, int hi) { return x > hi ? hi : x; }
/* clamp.c: exactly one file provides the external definition */
#include "clamp.h"
extern inline int clamp(int x, int hi);
```

Without `clamp.c`, the program may link at `-O2` and fail at `-O0` with "undefined reference to `clamp`".
`static inline` avoids the question: every file has its own private copy, and an unused one costs nothing. It is
the one exception to "no function bodies in headers".

> [!NOTE]
> Before C99, GCC gave `inline` and `extern inline` the opposite meaning (`-std=gnu89`). Old code and old advice on
> `extern inline` can therefore be exactly wrong today. C++ has its own rule: identical inline definitions are merged.

**When inlining hurts.** A large body copied to twenty call sites costs flash and instruction cache, and can make the program
*slower*. Inlined code also moves stack use into the caller and is harder to step through. Good candidates are
short, called often, or called with constants: register access, bit helpers, unit conversion. Measure; do not guess.

**Functions that never return.** C11 adds `_Noreturn` (macro `noreturn` in `<stdnoreturn.h>`) for functions such as an
endless error loop or `exit`. Callers need no code after the call, and warnings about a missing `return` disappear. It is a
promise: if the function does return, the behaviour is undefined (6.7.4). It is not the same as
`void`, which does return, only without a value. C23 replaces it with the attribute `[[noreturn]]`.

#### 2. In the Reference Package
- `Compiler.h` offers `INLINE` and `LOCAL_INLINE` (SWS_CompilerAbstraction 7.1.3). Here `LOCAL_INLINE` is a *forced* static
  inline; in the SIL build it is plain `static`, so the same helper is an ordinary function on the PC.
- `_Inl.h` headers hold the inline functions of BSW modules and are included through private headers; `NvM` is one
  such module. The suffixes are explained in
  [Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md).
- RAM initialisation at start-up uses inline functions that walk the section tables
  ([RAM initialisation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)).

#### 3. Worked Example
A helper that costs nothing with constant arguments:

```c
static inline uint32_t field_put(uint32_t reg, uint32_t val,
                                 uint32_t pos, uint32_t width)
{
    uint32_t mask = ((UINT32_C(1) << width) - 1u) << pos;
    return (reg & ~mask) | ((val << pos) & mask);
}

ctrl = field_put(ctrl, 5u, 8u, 4u);
```

By hand: the mask is `0xF << 8 = 0xF00`, the value part `5 << 8 = 0x500`. For `ctrl = 0x1234` the result is
`(0x1234 & ~0xF00) | 0x500 = 0x1534`. After inlining at `-O2` the compiler computes mask and value itself; only a load, a bit-field
insert or an AND and OR, and a store remain. `width` must stay below 32: a shift by the full width is undefined.
Compare `cc -O2 -S` with and without `inline`: for a static function this small there is normally no difference.

#### 4. Elsewhere

| Language or project | Equivalent |
|---|---|
| Linux kernel | `static inline` in headers, `__always_inline`, `noinline` |
| CMSIS | `__STATIC_INLINE`, `__STATIC_FORCEINLINE`, `__NO_RETURN` |
| C++ | `inline` (merged), `constexpr`, member functions defined in the class |
| Rust | `#[inline]`, return type `!` for "never returns" |

With link-time optimisation (`-flto`) the compiler can also inline across `.c` files, so a body need not be in a header
for speed alone. MISRA C:2012 Rule 8.10 requires `static` with `inline`, and Rule 8.8 requires `static` on every
declaration of an internal function.

**Related**
- [04 Macro layers and compiler abstraction](04_macro_layers_and_compiler_abstraction.md) · [10 Storage classes and linkage](10_storage_classes_and_linkage.md)
- [Compiler flags that matter](../../../05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md)

### Summary Section
(I write this part myself, from memory, after practising.)
