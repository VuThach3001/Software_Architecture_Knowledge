---
id: ar-bsw-general-n-02-standard-and-platform-types
title: Standard and platform types
kind: concept
packages: [NeoCel, configuration_output, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.18.1, 7.1.18.2, 7.1.18.2.1" }
    - { release: R19-11, document: SWS_PlatformTypes, section: "5.1.2, 7.1, 7.2, 7.3, 7.4, 7.5, 8.2" }
    - { release: R19-11, document: SWS_StandardTypes, section: "5.2, 7.1, 8.1.1, 8.1.2, 8.2" }
    - { release: R19-11, document: SRS_BSWGeneral, section: "5.2.3.4.1, 5.2.3.6.3" }
  code:
    - { package: NeoCel, path: "NeoCel/Platform", symbols: [Platform_AddOn_Types.h, Platform_Types_h.xpt] }
    - { package: NeoCel, path: "NeoCel/Standard", symbols: [Std_Types_h.xpt] }
    - { package: configuration_output, path: "_neoout", symbols: [Std_Types.h, Platform_Types.h, CPU_TYPE, CPU_BYTE_ORDER] }
    - { package: NeoConf, path: "NeoConf/NeoCel_NeoConf", symbols: [platform_types_cfg.h] }
status: reviewed
---

# Cornell Notes

## Topic: Standard and platform types

### Cue Column
- Why may a BSW module not write `int` or `unsigned char`?
- Which file holds the integer types, and which file includes it?
- What does `Std_Types.h` define on its own, and what may never be added to it?
- What are the `_least` types for, and why are they not allowed in APIs?
- How may an AUTOSAR `boolean` be assigned and compared?
- What do `CPU_TYPE`, `CPU_BIT_ORDER` and `CPU_BYTE_ORDER` tell portable code?
- Which values of `Std_ReturnType` are free for a module's own errors?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    MOD["Any BSW module or SWC"] --> STD
    COMM["Communication module"] --> CST["ComStack_Types.h: PduIdType, PduInfoType …"]
    CST --> STD
    subgraph STD["Std_Types.h (standard, no extensions)"]
        S1["Std_ReturnType, E_OK, E_NOT_OK"]
        S2["STD_ON/OFF, STD_HIGH/LOW, STD_ACTIVE/IDLE"]
        S3["Std_VersionInfoType"]
    end
    STD --> PT
    STD --> CMP["Compiler.h: FUNC, P2VAR, NULL_PTR …"]
    subgraph PT["Platform_Types.h (one per platform)"]
        P1["uint8 … uint64, sint8 … sint64"]
        P2["uint8_least … sint32_least"]
        P3["float32, float64, boolean"]
        P4["CPU_TYPE, CPU_BIT_ORDER, CPU_BYTE_ORDER"]
    end
    classDef base fill:#e0e0e0,stroke:#666
    classDef src fill:#cfe8ff,stroke:#4a78a8
    class MOD,COMM src
    class CST,CMP,S1,S2,S3,P1,P2,P3,P4 base
```
*One entry point: modules include `Std_Types.h` (communication modules via `ComStack_Types.h`) and get the platform types and the compiler abstraction through it.*

**Why own types.** Native C types like `int` or `long` change size from one compiler and
CPU to the next, so code that uses them is not portable. The general BSW specification
forbids them: modules use the AUTOSAR integer types from `Platform_Types.h`
(SWS_BSWGeneral 7.1.18.2.1, SWS_BSW_00120, from SRS_BSW_00304). Everything target- and
compiler-specific about types is kept in that one file, so a change of microcontroller or
compiler touches as few files as possible (7.1.18.2). The file is reached through
`Std_Types.h`, which includes `Platform_Types.h` and `Compiler.h` and adds the few
definitions every module shares (7.1.18.1, SWS_BSW_00024).

| Type | Size guarantee | Range | Use |
|---|---|---|---|
| `uint8`, `uint16`, `uint32`, `uint64` | Exact | 0 … 2^n − 1 | Everything, including APIs |
| `sint8`, `sint16`, `sint32`, `sint64` | Exact, two's complement | −2^(n−1) … 2^(n−1) − 1 | Everything, including APIs |
| `uint8_least` … `sint32_least` | *At least* n bits; the platform picks the fastest | At least the n-bit range | Module-internal only, e.g. loop counters |
| `float32`, `float64` | IEEE 754 binary32 and binary64 (8.2.16, 8.2.17) | — | Floating-point values |
| `boolean` | Shortest native unsigned integer, usually 8 bits | `FALSE` 0, `TRUE` 1 | Flags |

The `_least` types may be compiled as 32 bits on a 32-bit CPU even for `uint8_least`, which is
why they are forbidden in API parameters: caller and callee could see different sizes
(SWS_BSWGeneral 7.1.18.2.1; SWS_PlatformTypes 7.4). Only two's complement arithmetic is
supported for signed types (SWS_Platform_00061).

**`boolean` has rules.** It is an unsigned integer of the shortest native width
(SWS_Platform_00027), used only with `TRUE` and `FALSE`: assign a literal, a comparison or a
logical expression; compare with `== TRUE`, `== FALSE` or use it directly — never arithmetic
or bitwise operators on it (SWS_Platform_00034).

```c
boolean isValid = FALSE;              /* allowed: literal              */
isValid = (raw_u16 < LIMIT_U16);      /* allowed: comparison           */
if (isValid) { count_u8++; }          /* allowed: direct test          */
/* isValid = isValid & other;   not allowed: bitwise operator on boolean */
```

**Describing the CPU.** `Platform_Types.h` also states the register width (`CPU_TYPE` =
`CPU_TYPE_8/16/32/64`), the bit order (`CPU_BIT_ORDER` = `MSB_FIRST` or `LSB_FIRST`) and the
byte order (`CPU_BYTE_ORDER` = `HIGH_BYTE_FIRST` for big endian, `LOW_BYTE_FIRST` for little
endian) (SWS_PlatformTypes 7.2, 7.3). Portable code that packs bytes into a frame tests these
symbols instead of guessing.

**What `Std_Types.h` adds.** `Std_ReturnType` is a `uint8` with `E_OK` = 0 and
`E_NOT_OK` = 1; values 0x02–0x3F are free for module-specific errors, named with the module
prefix, and the two upper bits are reserved by the RTE (SWS_StandardTypes 8.1.1,
SWS_Std_00005, SWS_Std_00011). `Std_VersionInfoType` carries vendor id, module id and the three
software version numbers returned by `<Mip>_GetVersionInfo` (8.1.2; note 07). The symbols
`STD_ON`/`STD_OFF` switch optional features at pre-compile time (8.2.4; note 08).

> [!WARNING]
> Both headers are closed: no project or supplier extension may be added to `Std_Types.h`
> (SWS_Std_00004) or to `Platform_Types.h` (SWS_Platform_00002); an extension invalidates
> conformity. Project-specific types belong in separate headers.

One cross-reference is stale in R19-11: SWS_PlatformTypes 7.4 points to "7.1.19.2.1" of the
general BSW specification, but the integer-type section is numbered 7.1.18.2.1 there.

#### 2. In the Reference Package
- The base headers are generated from the `NeoCel` package (templates in `NeoCel/Standard` and
  `NeoCel/Platform`) into `_neoout`. The generated `Std_Types.h` declares AUTOSAR release 4.5.0.
- `_neoout/Platform_Types.h` describes a 32-bit little-endian target: `CPU_TYPE` is
  `CPU_TYPE_32`, `CPU_BIT_ORDER` is `LSB_FIRST`, `CPU_BYTE_ORDER` is `LOW_BYTE_FIRST`. `uint32`
  is `unsigned long`, the 64-bit types are `long long`, and every `_least` type is a 32-bit
  `long` — exactly the "fastest type" freedom the specification allows.
- `boolean` is defined in several variants, chosen by preprocessor switches for the virtual-ECU
  and SIL builds and for C versus C++: `_Bool`, `unsigned char` or C++ `bool`. `TRUE` and
  `FALSE` are defined as `(1 != 0)` and `(0 != 0)`, unless a project header defined them first.
- Two extension points exist that the standard headers do not foresee: `Platform_Types.h`
  includes a project header `Platform_Types_Cfg.h` (on disk `NeoConf/NeoCel_NeoConf/platform_types_cfg.h`;
  its comment says it lets a project override defaults such as `TRUE`/`FALSE`), and
  `Std_Types.h` includes `Platform_AddOn_Types.h` from `NeoCel/Platform`, which adds a
  pointer-sized integer type `neo_uintptr_tuo`. Both go beyond SWS_Platform_00002 and
  SWS_Std_00004, which allow no extension of these headers.
- The package page: planned note [NeoCel](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/01_learning/05_NeoCel.md).

#### 4. Elsewhere

| AUTOSAR | C99 / C11 | Linux kernel | Zephyr |
|---|---|---|---|
| `uint8`, `sint32` | `uint8_t`, `int32_t` (`stdint.h`) | `u8`, `s32` | `uint8_t` (C99 types) |
| `uint8_least` | `uint_fast8_t` is the closer match; `uint_least8_t` is the *smallest* type ≥ 8 bits | — | `uint_fast8_t` |
| `boolean`, `TRUE` | `bool`, `true` (`stdbool.h`) | `bool` | `bool` |
| `Std_ReturnType` | — | `int`, negative errno | `int`, negative errno |
| `CPU_BYTE_ORDER` | — | `__le32`, `cpu_to_le32()` | `sys_cpu_to_le32()` |

Note the naming trap: AUTOSAR's `_least` means "at least n bits, fastest", which C calls
`_fast`; C's `_least` means "at least n bits, smallest". MISRA C:2012 Directive 4.6 asks for
size-indicating typedefs, which both families satisfy.

**Related**
- [01 BSW module structure and file names](01_bsw_module_structure_and_file_names.md) ·
  [03 Compiler abstraction](03_compiler_abstraction.md) · [07 Version checks](07_version_checks.md)
- C language basics: [Programming languages](../../../01_Programming-Languages/README.md)
- Specific side: [NeoCel package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/01_learning/05_NeoCel.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
