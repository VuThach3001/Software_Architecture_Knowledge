---
id: c-n-05-header-roles-and-include-hubs
title: Header roles and include hubs
kind: concept
packages: [NeoAirMod, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.3, 5.1.7.1" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.7, 6.10.2, 7.1.3", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GNU C Preprocessor manual", section: "Header Files; Once-Only Headers", url: "https://gcc.gnu.org/onlinedocs/cpp/Header-Files.html" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes" }
status: reviewed
---

# Cornell Notes

## Topic: Header roles and include hubs

### Cue Column
- What belongs in a header, and what must never be there?
- Why should a `.c` file include its own header, and why first?
- What does an include guard prevent, and what does it not prevent?
- Which guard names are reserved for the implementation?
- What is an include hub, and what does it cost?
- How do you let two structures point at each other without a circular include?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph P["Public"]
        H["motor.h<br/>types and prototypes"]
    end
    subgraph I["Private"]
        PR["motor_priv.h<br/>shared by motor_*.c"]
        C1["motor.c"]
        C2["motor_diag.c"]
    end
    APP["app.c"] --> H
    C1 --> H
    C1 --> PR
    C2 --> PR
    PR --> H
```
*Users see one header. What several files of the module share goes into a private header; what one file needs stays `static` in that file.*

**The compiler sees one file at a time.** It knows only what the `.c` file and its headers declare. A
header is therefore the *contract* between files: if two files declare the same function or structure
differently, the program has undefined behaviour (6.2.7), and neither the compiler nor, usually, the
linker notices. Keeping one declaration, in one header, that both sides include, removes the problem.

| In a header | Not in a header |
|---|---|
| Types, `enum`s, macros that users need | Definitions of variables: each includer would define one |
| Function prototypes | Function bodies, except `static inline` |
| `extern` declarations (few) | `static` variables: each file would get its own copy |
| Include guard, and the includes this header itself needs | Includes that only the `.c` file needs |

**Two simple habits.**

1. *A `.c` file includes its own header, first.* The compiler then checks prototype against definition,
   and a header that forgot one of its own includes fails at once.
2. *A header is self-contained:* including it alone compiles.

![main.c reaches motor.h twice. The second time MOTOR_H is already defined and the content is skipped.](assets/05_header_roles_and_include_hubs-guard.svg)
*The second visit finds `MOTOR_H` defined and skips the whole content.*

**Include guards.** A header reached by two routes would define its types twice, which is an error. A guard makes the
second copy empty:

```c
#ifndef MOTOR_H
#define MOTOR_H

#include <stdint.h>
typedef struct { int16_t speed_rpm; uint8_t state; } Motor_Status;
void Motor_GetStatus(Motor_Status *out);

#endif /* MOTOR_H */
```

The name must be unique in the project: two headers with the same guard make one of them vanish. Names
that start with `__` or with `_` and a capital letter are reserved for the implementation (7.1.3), so `_MOTOR_H` is not
yours to use. `#pragma once` does the same with less text; it is not standard, and can be fooled by copies of
a file. A guard works *per translation unit*: it does not stop two `.c` files from both defining the same
variable. That is a linker matter.

**Quotes or angle brackets.** Where each form searches is implementation-defined (6.10.2). In practice `"x.h"`
looks beside the including file first, then in the `-I` folders; `<x.h>` skips the first step.

**Forward declarations.** A pointer needs only the *name* of a structure. `struct Motor;` in the header lets two
headers refer to each other without including each other, and hides the members: an opaque type.

**Include hubs.** A hub is a header that mostly includes others (`common.h`). It is convenient, but every file
now depends on everything, one edit rebuilds the whole project, and missing includes stay hidden. A hub is sound
when it is one module's *own import list*, not everybody's.

#### 2. In the Reference Package
Header names carry their role as a suffix, because thousands of headers are copied into one flat include folder:

| Role | Legacy application | BSW modules |
|---|---|---|
| Public | `_pub.h`, collected by `<name>.h` | `<Mip>.h` |
| Import list (hub for one component) | `_inf.h` | ordinary includes |
| Shared inside | `_prot.h` | `_Prv.h`, `_Types.h`, `_Inl.h` |
| File-private | `_priv.h`, included once per code section | — |
| Generated | `_dat.h`, `_msg.h` | `_Cfg.h`, `SchM_<Mip>.h` |

Two headers deliberately break the guard rule: `_priv.h`, included several times with a different
`CODE_SECTION`, and `<Mip>_MemMap.h`. AUTOSAR's principle behind all of it is to import only what is needed
and export only what others need (SWS_BSWGeneral 5.1.3). Counts, examples and the generated families are in
[Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md).

#### 3. Worked Example
**A crash without a compiler warning.** A type changes in one place only:

```c
/* sensor.c */
float Sensor_Read(void) { return 21.5f; }

/* app.c, no include, declared by hand */
extern int Sensor_Read(void);
int t = 0;
void App_Run(void) { t = Sensor_Read(); }
```

Both files compile and link, since the linker compares names, not types. With a hard-float ABI the function
returns its result in a floating-point register, while the caller reads an integer register: `t` is garbage. Move the prototype to `sensor.h`,
include it in both files, and `sensor.c` compiles only if prototype and definition agree. GCC helps with
`-Wmissing-prototypes`, and `-flto` with `-Wlto-type-mismatch` compares across files.

#### 4. Elsewhere

| Language or project | Instead of headers with guards |
|---|---|
| C++20 | Modules: `import motor;` (headers still dominate) |
| Rust, Go | No headers; visibility is a keyword or a capital letter |
| Linux kernel | `include/linux` for the public API, local headers beside the driver |
| Tool: include-what-you-use | Suggests which includes to add and to drop |

MISRA C:2012 requires protection against repeated inclusion (Directive 4.10).

**Related**
- [09 Multi-file programs and make](09_multi_file_programs_and_make.md) · [10 Storage classes and linkage](10_storage_classes_and_linkage.md) · [07 Inline and static functions](07_inline_and_static_functions.md)
- [BSW module structure and file names](../../../19_AUTOSAR/05_BSW-General/01_learning/01_bsw_module_structure_and_file_names.md)

### Summary Section
(I write this part myself, from memory, after practising.)
