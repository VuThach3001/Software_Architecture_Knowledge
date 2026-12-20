---
id: ar-bsw-general-n-03-compiler-abstraction
title: Compiler abstraction
kind: concept
packages: [NeoCel, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.4 (SWS_BSW_00119, 00121, 00178)" }
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "5.1, 7.1.1, 7.1.2, 7.1.3, 7.1.4, 7.1.5, 8.2" }
    - { release: R19-11, document: SRS_BSWGeneral, section: "5.2.3.4.3, 5.2.3.5.5, 5.2.3.6.5" }
  code:
    - { package: NeoCel, path: "NeoCel/Compiler", symbols: [Compiler_h.xpt, Compiler_Cfg.h_tpl] }
    - { package: configuration_output, path: "_neoout", symbols: [Compiler.h, FUNC, P2VAR, LOCAL_INLINE] }
    - { package: NeoConf, path: "NeoConf/NeoCel_NeoConf", symbols: [compiler_cfg.h] }
status: reviewed
---

# Cornell Notes

## Topic: Compiler abstraction

### Cue Column
- Which BSW modules are allowed to be platform dependent, and which must compile unchanged everywhere?
- Why is `FUNC(rettype, memclass)` a function-like macro and not a simple keyword macro?
- What goes into `Compiler.h`, and what into `Compiler_Cfg.h`?
- What is a memory class, what is a pointer class, and why is `AUTOMATIC` used for local pointers?
- How do compiler abstraction, memory mapping and the linker file divide the work?
- On a flat 32-bit address space, what do most of these macros expand to?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SRC["Module source: FUNC(Std_ReturnType, EEP_CODE) Eep_Read(…, P2VAR(uint8, AUTOMATIC, EEP_APPL_DATA) buf)"]
    subgraph CA["Compiler abstraction"]
        CH["Compiler.h: how each macro expands for this compiler"]
        CFG["Compiler_Cfg.h: value of each memory and pointer class"]
    end
    OUT1["Banked 16-bit target: … @far uint8 * buf"]
    OUT2["Flat 32-bit target: … uint8 * buf"]
    SRC --> CH
    CH --> CFG
    CFG --> OUT1
    CFG --> OUT2
    classDef src fill:#cfe8ff,stroke:#4a78a8
    classDef base fill:#e0e0e0,stroke:#666
    classDef out fill:#d9f2d9,stroke:#4c8a4c
    class SRC src
    class CH,CFG base
    class OUT1,OUT2 out
```
*The module source never changes; `Compiler.h` decides the syntax for one compiler, `Compiler_Cfg.h` the qualifier for each class, and the result differs per target.*

**The problem.** Embedded compilers have non-standard keywords: near and far pointers on
banked architectures, memory-placement qualifiers, inline variants. The general BSW
specification splits modules into two groups (SWS_BSWGeneral 7.1.4). *Platform dependent*
modules — MCAL, complex drivers and the OS — may access hardware and be written for one
platform. All others are *platform independent*: written once and compilable for every
platform without change (SWS_BSW_00119). They may not use compiler keywords directly
(SWS_BSW_00121); every such keyword is mapped by a macro in the compiler-specific header
`Compiler.h` (SWS_BSW_00178).

**Why function-like macros.** Compilers disagree on *where* a keyword goes: one wants
`void __far__ f()`, another `__far__ void f()`. A plain keyword macro cannot cover both, so
AUTOSAR wraps the whole return type: `FUNC(void, memclass)` can put the keyword before or
after `void` depending on the compiler (SWS_BSWGeneral 7.1.4). The same idea gives
`P2VAR(type, memclass, ptrclass)` for a pointer to variable data, `P2CONST` for a pointer
to constant data, `CONSTP2VAR`/`CONSTP2CONST` for constant pointers, `P2FUNC` for function
pointers, and `VAR` and `CONST` for objects (SWS_CompilerAbstraction 8.2.2–8.2.5).

**Two files** (SWS_CompilerAbstraction 7.1.3, 7.1.4):

| `Compiler.h` | `Compiler_Cfg.h` |
|---|---|
| One per compiler and platform; fixed | Per project; lists module and component classes |
| Defines the macros: `FUNC`, `P2VAR`, `P2CONST`, `VAR`, `CONST`, … | Defines the class symbols: `EEP_CODE`, `EEP_APPL_DATA`, … |
| Defines `AUTOMATIC`, `TYPEDEF`, `NULL_PTR`, `INLINE`, `LOCAL_INLINE` | Module-specific entries carry the module abbreviation (SWS_COMPILER_00054) |
| Defines the compiler symbol `_<COMPILERNAME>_C_<PLATFORMNAME>_` (SWS_COMPILER_00010) and states vendor and version (00030) | Included by `Compiler.h` |
| Empty or neutral definitions where the compiler needs no keyword (00005) | May be empty on simple targets |

**Memory and pointer classes.** The second argument of each macro is a *memory class*: where
the object or code lives (for addressing). The third, for pointers, is a *pointer class*:
where the pointed-to data lives. Each module supports at least the classes of
SWS_COMPILER_00040, named `<PREFIX>_<NAME>`:

<details><summary>Class names of SWS_COMPILER_00040</summary>

| Kind | Classes |
|---|---|
| Code | `<PREFIX>_CODE[_<PERIOD>]`, `<PREFIX>_<CN>_CODE` (callouts), `_CODE_FAST`, `_CODE_SLOW` |
| Constants | `_CONST`, `_CALIB`, `_CONFIG_DATA`, `_CONST_SAVED_RECOVERY_ZONE<X>` |
| Pointers | `_APPL_DATA` (application data passed in), `_APPL_CONST`, `REGSPACE` (registers) |
| Variables | `_VAR_<INIT_POLICY>`, `_VAR_FAST_…`, `_VAR_SLOW_…`, `_INTERNAL_VAR_…`, `_VAR_SAVED_ZONE<X>` |
| Generic | `AUTOMATIC` (local variables), `TYPEDEF` (inside type definitions) |

`<INIT_POLICY>` is `NO_INIT`, `CLEARED`, `POWER_ON_CLEARED`, `INIT` or `POWER_ON_INIT` — the
same vocabulary the memory-mapping sections use (note 04).

</details>

The macro arguments must be these configured class names, never raw keywords, so changing a
storage class never touches the module (SWS_COMPILER_00035). Local pointers on the stack use
`AUTOMATIC`, because C forbids far/near qualifiers on automatic variables (00036).

**Who does what.** The specification draws the line itself (SWS_CompilerAbstraction 5.1):
compiler abstraction controls the *reachability* of elements (how they are addressed),
memory mapping controls the *sectioning* (which section an element goes to), and the linker
settings decide *where* each section is placed.

#### 2. In the Reference Package
- `_neoout/Compiler.h` is generated from `NeoCel/Compiler` (template `Compiler_h.xpt`). On this
  32-bit target with one flat address space the macros are neutral: `FUNC(rettype, memclass)`
  becomes `rettype`, `P2VAR(ptrtype, memclass, ptrclass)` becomes `ptrtype *`, `AUTOMATIC`
  is empty. `INLINE` is `inline`; `LOCAL_INLINE` is a forced static inline, or plain `static`
  when `SIL_BUILD_ENABLED` is set. `NULL_PTR` is not in `Compiler.h` here but in `Std_Types.h`.
- The project's `Compiler_Cfg.h` is `NeoConf/NeoCel_NeoConf/compiler_cfg.h` (193 lines). Apart from
  four empty classes (`OS_APPL_CODE`, `OS_CONST`, `RTE_DATA`, `REGSPACE`) it defines no memory
  or pointer classes — the macros drop them anyway — only helper macros: an unused-parameter
  macro, compile-time asserts, `NULL` mapped to `NULL_PTR`.
- No `_<COMPILERNAME>_C_<PLATFORMNAME>_` symbol (SWS_COMPILER_00010) is defined in
  `_neoout/Compiler.h`, in the project configuration, or on the compiler command line (the
  compile commands in `_neolog/neobuild/All_Commands.log` pass other `-D` symbols only). Nor does
  `Compiler.h` name the C compiler and its version (SWS_COMPILER_00030); it carries only its
  own module vendor id and version numbers.
- Placement therefore rests entirely on memory mapping and the linker file (note 04).

> [!NOTE]
> The ECU-side note [Compiler abstraction tool](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/04_compiler_abstraction_tool.md)
> is about something else: the wrapper that calls the compiler with the right options. Same
> words, different layer.

#### 3. Worked Example
One self-written declaration, preprocessed for two targets:

```c
/* Source, identical for every target */
FUNC(Std_ReturnType, MYMOD_CODE) MyMod_Read(P2VAR(uint8, AUTOMATIC, MYMOD_APPL_DATA) dst);

/* Banked 16-bit target: P2VAR puts ptrclass first, Compiler_Cfg.h has
   #define MYMOD_APPL_DATA  @far                                              */
Std_ReturnType MyMod_Read(@far uint8 * dst);

/* Flat 32-bit target (like the reference package): all classes empty */
Std_ReturnType MyMod_Read(uint8 * dst);
```

The comprehensive example of the specification shows the consequence on a banked target: if
the NVRAM manager's RAM blocks are in banked RAM, the pointer class of every module that passes
those pointers on — memory interface, EEPROM abstraction, driver — must be `far` as well
(SWS_CompilerAbstraction 7.1.5).

#### 4. Elsewhere

| Toolchain world | Its compiler abstraction |
|---|---|
| Arm CMSIS-Core | `cmsis_compiler.h` maps `__STATIC_INLINE`, `__WEAK`, `__PACKED`, `__ALIGNED` per compiler (Arm, GCC, IAR …) |
| Zephyr | `include/zephyr/toolchain.h` selects GCC or other toolchain headers: `ALWAYS_INLINE`, `__aligned`, `__packed` |
| Linux kernel | `compiler_attributes.h`, `compiler_types.h`: `__always_inline`, `__section()` |
| GCC directly | `__attribute__((section(".x"), aligned(4), always_inline))` |

All of them solve the same problem with macros; none needs pointer classes, because modern
32-bit targets have one flat address space — the situation the reference package is in.

**Related**
- [01 BSW module structure and file names](01_bsw_module_structure_and_file_names.md) ·
  [02 Standard and platform types](02_standard_and_platform_types.md) · [04 Memory mapping](04_memory_mapping.md)
- Compiler side: [The compile pipeline](../../../05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md)
- Specific side: [NeoCel package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/01_learning/05_NeoCel.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
