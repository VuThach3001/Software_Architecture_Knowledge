---
id: c-n-03-sections-and-pragmas
title: Sections and pragmas
kind: concept
packages: [generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.1.3, 7.2.1.4, 7.2.2" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.10.6, 6.10.9", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Common Variable Attributes; Pragmas Accepted by GCC", url: "https://gcc.gnu.org/onlinedocs/gcc/Pragmas.html" }
    - { title: "GNU C Preprocessor manual", section: "Pragmas", url: "https://gcc.gnu.org/onlinedocs/cpp/Pragmas.html" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap" }
status: reviewed
---

# Cornell Notes

## Topic: Sections and pragmas

### Cue Column
- Into which section does the compiler put a function, a table, an initialised and a zeroed variable?
- What costs flash and RAM: an initialised variable or a zero-initialised one?
- What does the C standard say about `#pragma`, and what about one the compiler does not know?
- When is an attribute better than a pragma, and why does `_Pragma` exist?
- What must the linker script and the start-up code do for a new section?
- What do `#pragma once`, `poison` and `message` do in GCC?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C["C object"] --> D{"What is it?"}
    D -->|"function"| T[".text · flash"]
    D -->|"const, static storage"| R[".rodata · flash"]
    D -->|"initialised, not zero"| DA[".data · RAM + copy in flash"]
    D -->|"zero or no initialiser"| B[".bss · RAM only"]
    D -->|"named section"| N["your section · where the<br/>linker script puts it"]
```
*The compiler sorts objects into sections by what they are. The linker script decides where each section lives.*

**Default sections.** C itself knows nothing about sections; they are part of the object file format.
Start-up code copies `.data` from flash to RAM and clears `.bss` before `main`, because C requires
static objects to have their initial values before the program starts. So `static int a = 5;` costs flash *and* RAM,
`static int b;` costs RAM only. Static variables are never on the heap or the stack.

![Code, constants and start values are in flash. Start-up code copies .data to RAM and clears .bss, then main starts.](assets/03_sections_and_pragmas-startup.svg)
*Before `main` starts, the start-up code copies `.data` from flash to RAM and clears `.bss`.*

**Why name a section.** Fast code in tightly coupled memory, a RAM block that survives a reset, a
calibration area that can be flashed alone, a table at a fixed address, data of one core or protection domain together.

**Attribute or pragma.** An attribute belongs to one declaration; a pragma is a switch for everything
that follows, until it is switched back.

```c
/* GCC, Clang: attribute on one object */
__attribute__((section(".noinit"))) static uint32_t reset_count;
__attribute__((section(".fast_code"))) void Control_Step(void);
```

A new section also needs a place in the linker script, and a decision by the start-up code:
is it copied, cleared or left alone? A section that no rule mentions is an *orphan*:
GNU ld places it by its own rules, often silently (`--orphan-handling=error` makes it fail).

**What the standard says about `#pragma`.** A pragma causes implementation-defined behaviour, and a
pragma the compiler does not recognise is *ignored* (6.10.6). Only a few `#pragma STDC …` are
standard. The danger is clear: a typo in a placement pragma is not an error by default, the object just lands in the
default section. Turn the warning on (`-Wunknown-pragmas`, part of `-Wall`) and make it an error.

A macro cannot expand to a `#pragma` line. C99 added the operator `_Pragma("…")` for that (6.10.9), so
`#define PACK_ON _Pragma("pack(push, 1)")` works.

**Useful GCC pragmas**

| Pragma | Effect |
|---|---|
| `#pragma once` | Include this file once per translation unit. Widely supported, not standard; guards are portable ([note 05](05_header_roles_and_include_hubs.md)) |
| `#pragma GCC poison name` | Any later use of `name` is an error; good for banning `strcpy` or `malloc` |
| `#pragma GCC diagnostic push/ignored/pop` | Change one warning for a few lines |
| `#pragma GCC system_header` | Treat the rest of this header as a system header: most warnings are off |
| `#pragma GCC dependency "f"` | Warn if file `f` is newer than this one |
| `#pragma message "text"`, `GCC warning`, `GCC error` | Print a note, a warning or an error |
| `#pragma pack(push, n)` | Limit member alignment ([note 15](15_packing_data_and_bit_fields.md)) |

> [!WARNING]
> An unclosed section or `pack` pragma in a header leaks into every file that includes it. Always
> restore the previous state before the header ends.

#### 2. In the Reference Package
Placement is done with pragmas, hidden behind AUTOSAR memory mapping: a module defines a keyword and
includes `<Mip>_MemMap.h`, and that generated header emits the compiler's pragma
(SWS_MemoryMapping 7.2.1.4, 7.2.2).

- `armemmap/CanIf_MemMap.h` emits a Green Hills `#pragma ghs section` in every branch and ends with an
  `#error` for an unknown keyword.
- The compile command makes unknown and malformed pragmas errors (`--unknown_pragma_errors`,
  `--incorrect_pragma_errors`), which closes the gap the standard leaves open.
- Every function and data object gets its own section, so the linker file can place each one.

Details: [Memory mapping](../../../19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md),
[Memory map header generation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/03_memory_map_header_generation.md),
[Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md).

#### 3. Worked Example
**A counter that survives a watchdog reset**, with GCC. The variable goes to `.noinit`; the linker
script puts that section in RAM, outside the range that start-up code clears:

```text
.noinit (NOLOAD) : { *(.noinit*) } > RAM
```

After power-on the content is random, so the code needs a way to know whether it is valid:

```c
#define MAGIC 0x5AFE1234u
__attribute__((section(".noinit"))) static uint32_t magic, resets;

void Reset_Count(void)
{
    if (magic != MAGIC) {      /* cold start: RAM content is random */
        magic = MAGIC;
        resets = 0u;
    }
    resets++;
}
```

On RAM with ECC, reading a word that was never written can raise an error. There the start-up code
must initialise the area after power-on, and only then.

#### 4. Elsewhere

| Toolchain | Put an object into a section |
|---|---|
| GCC, Clang, Arm Compiler 6 | `__attribute__((section("name")))` |
| Clang | also `#pragma clang section bss="name"` for a range |
| Green Hills | `#pragma ghs section bss=".x"` |
| IAR | `#pragma location="name"` or `@ "name"` |
| Zephyr | macros such as `__noinit`, `__ramfunc` over the GCC attribute |

C23 has standard attribute syntax `[[…]]`, but section placement stays vendor-specific
(`[[gnu::section("name")]]`).

**Related**
- [04 Macro layers and compiler abstraction](04_macro_layers_and_compiler_abstraction.md) · [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md)
- [Linker and linker scripts](../../../05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md)

### Summary Section
(I write this part myself, from memory, after practising.)
