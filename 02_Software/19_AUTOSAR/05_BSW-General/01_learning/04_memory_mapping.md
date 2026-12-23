---
id: ar-bsw-general-n-04-memory-mapping
title: Memory mapping
kind: concept
packages: [NeoCanStack, NeoCel, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "1, 5.1.2, 7.1, 7.2.1, 7.2.1.3, 7.2.1.4, 7.2.2, 7.3" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.6.1 (SWS_BSW_00006), 5.1.7.1 (SWS_BSW_00249), 7.1.13" }
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "5.1" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap", symbols: [CanIf_MemMap.h, CANIF_START_SEC_CODE] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neortecfggen", symbols: ["<Component>_MemMap.h"] }
    - { package: NeoCel, path: "NeoCel/MemMap", symbols: [MemMap_ArTemplate.xpt, "MemMap_ArPragmaPf_<Device>.xpt"] }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf", symbols: [CanIf_Transmit.c] }
status: reviewed
---

# Cornell Notes

## Topic: Memory mapping

### Cue Column
- Why can a BSW module not write `#pragma section` itself?
- What are the five steps that wrap every block of code or data?
- How is a Memory Allocation Keyword built: prefix, section type, init policy, alignment?
- What do `NO_INIT`, `CLEARED` and `POWER_ON_INIT` promise after a reset?
- Why must `{Mip}_MemMap.h` have no include guard, and what does it check instead?
- What happens to an object that is not wrapped at all?
- Who writes the MemMap headers: the module supplier, the integrator or a generator?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    A["1. #define CANIF_START_SEC_CODE"] --> B["2. #include CanIf_MemMap.h"]
    B --> P1["header: keyword known? → emit pragma for project code section, #undef keyword"]
    P1 --> C["3. function definitions"]
    C --> D["4. #define CANIF_STOP_SEC_CODE"]
    D --> E["5. #include CanIf_MemMap.h"]
    E --> P2["header: restore default section, #undef keyword"]
    B -. "unknown keyword" .-> ERR["#error: wrong pragma command"]
    classDef src fill:#cfe8ff,stroke:#4a78a8
    classDef mm fill:#ffd6d6,stroke:#b35050
    classDef err fill:#e0e0e0,stroke:#666
    class A,C,D src
    class B,E,P1,P2 mm
    class ERR err
```
*The five steps of SWS_MemMap_00003 for one code block. The module only defines abstract keywords; the header turns them into whatever its compiler needs.*

**The problem.** Where an object lives matters: variables of mixed sizes leave alignment gaps
unless they are grouped by size, some RAM must not be initialised after a reset, bit-addressable
RAM makes bit access cheaper, often-called code belongs in fast internal flash, a bootloader
wants to reuse a module's code, and memory protection or partitioning needs each owner's data
in its own region (SWS_MemoryMapping 1). Placement is done with
compiler-specific pragmas or attributes — but platform-independent modules may not contain
those (note 03). Memory mapping solves this with one indirection: the module names a
*section*, and a per-module header that the integrator controls translates that name into
the compiler's syntax.

**The wrapping mechanism.** Every module and software component wraps declarations and
definitions of code, variables and constants in five steps: define a start symbol, include
the memory-mapping header, write the objects, define the matching stop symbol, include the
header again (SWS_MemMap_00003, in 7.2.1.4). Every C object must be assignable this way
(SWS_MemMap_00018), and the header may not be included inside a function body, because some
compilers do not accept pragmas there — a static variable that needs a special section moves
to file scope (SWS_MemMap_00023).

**Keyword names.** The defines follow `<PREFIX>_START_SEC_<NAME>` and
`<PREFIX>_STOP_SEC_<NAME>` (SWS_MemMap_00022). The prefix is the upper-case module
abbreviation, plus vendor id and API infix for multiple instances, or the component type
name for SWCs. The name follows the recommended section types of SWS_MemMap_00038:

| Section type | Pattern (simplified) | Typical content |
|---|---|---|
| `CODE`, `CODE_FAST`, `CODE_SLOW`, `CALLOUT_CODE` | `…_SEC_CODE[_<period>]` | Functions; fast for hot paths; callouts in the caller's section |
| `VAR`, `VAR_FAST`, `VAR_SLOW`, `INTERNAL_VAR` | `…_SEC_VAR_<INIT_POLICY>_<ALIGNMENT>` | Module variables |
| `VAR_SAVED_ZONE`, `CONST_SAVED_RECOVERY_ZONE` | `…_SEC_VAR_SAVED_ZONE<X>` | Data kept across resets, its recovery copy |
| `CONST`, `CALIB`, `CONFIG_DATA` | `…_SEC_CONST_<ALIGNMENT>` | Constants, calibration, post-build configuration |

`<INIT_POLICY>` says what happens to a variable after reset: `NO_INIT` (never touched),
`CLEARED` (zeroed after every reset), `POWER_ON_CLEARED` (zeroed only after power-on), `INIT`
(set to its initial value after every reset), `POWER_ON_INIT` (only after power-on).
`<ALIGNMENT>` is `BOOLEAN`, `8`, `16`, `32`, `PTR` or `UNSPECIFIED`; grouping variables by size
avoids alignment gaps (7.2.1.3). Optional tags add an ASIL level (SWS_MemMap_00037) and a
core scope `GLOBAL` or `LOCAL` for multi-core ECUs (SWS_MemMap_00039).

> [!WARNING]
> `NO_INIT` and the power-on policies do not work in RAM that hardware initialises: RAM with
> error-correction codes is rewritten after an undervoltage, and memory built-in self-tests
> overwrite their test area (7.2.1.3, notes 1 and 2). Choosing a policy is a hardware
> question too.

**The header.** One header per module, `{Mip}_MemMap.h`, and one per component type,
`{componentTypeName}_MemMap.h`, is provided by the memory mapping — normally generated from
the module descriptions (SWS_MemoryMapping 5.1.2, SWS_MemMap_00032). Its job, from 7.2.2:

```mermaid
flowchart LR
    K["Keyword defined by the source"] --> CH{"which keyword?"}
    CH -- "module section" --> MAP["map to a project section (several module sections may share one)"]
    MAP --> PR["emit the compiler's pragma for that section"]
    CH -- "none matched" --> E["#error"]
    PR --> U["#undef the keyword and the error flag"]
    classDef mm fill:#ffd6d6,stroke:#b35050
    classDef err fill:#e0e0e0,stroke:#666
    class K,CH,MAP,PR,U mm
    class E err
```
*Inside a MemMap header: one `#if … #elif` chain maps each module section to a project section and emits one pragma; anything unknown stops the build.*

It selects a section when it sees a start keyword (SWS_MemMap_00005, 00015), deselects on a
stop keyword so that stray objects land in a section that collects unhandled objects, usually
set up to provoke linker errors (SWS_MemMap_00006; a module may not rely on default sections,
application hint to 00003), checks the sequence — no START after START, no STOP without START
(SWS_MemMap_00007) —, undefines the keyword (SWS_MemMap_00011) and uses an if-else chain to
keep preprocessing cheap (SWS_MemMap_00013). One selection changes only one of code,
variables or constants (SWS_MemMap_00016). A compiler that needs no pragmas may leave the
keywords without effect (SWS_MemMap_00010); one that cannot support a required section type
must raise an error (SWS_MemMap_00036). Because it is included repeatedly, the header has no
include guard (SWS_BSW_00249).

#### 2. In the Reference Package
- There are 1,383 `*_MemMap.h` files: 1,072 for components in
  `_neogen/neobuild/filegroup/includes/neortecfggen` and 269 for BSW modules in
  `_neogen/neobuild/filegroup/includes/armemmap`, both sets generated during the build; the other 42
  are 14 headers each in the `project` and `rtaos` include folders and 14 in package folders. The component
  headers come from the RTE configuration generator (build action `rtegen.conf.neortecfggen`).
  The module headers come from the build action `rtegen.codegen.armemmap`, which uses the
  `NeoCel/MemMap` templates (`MemMap_ArTemplate.xpt` and a pragma profile per device such as
  `MemMap_ArPragmaPf_ST.xpt`) plus platform and project pragma configurations.
- `armemmap/CanIf_MemMap.h` (122 lines) handles 17 start and 17 stop keywords — code, fast
  code, post-build configuration, constants and cleared variables by alignment — in one
  `#if defined … #elif` chain. Each branch emits a Green Hills `#pragma ghs section` and
  undefines the keyword; the last branch is an `#error`. No include guard, as required.
- Every CanIf branch selects the compiler's *default* section (`text=default`,
  `rodata=default`, `bss=default`): the integrator maps CanIf into the ordinary sections, so
  the wrapping costs nothing here. 200 of the 269 module headers in `armemmap` select only
  default sections; the others name dedicated sections.
- Section names seen across the headers carry the reset class and the alignment, for example
  `.bss.PORST.a1`, `.bss.TRAPRST.a4` or `.rodata.caldata.a1`; the init-policy idea is mapped to
  reset classes of the target (to verify how each class is initialised in the startup code).
- Generation and section naming are the planned notes
  [Memory map header generation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/03_memory_map_header_generation.md)
  and [Section naming](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/08_section_naming_core_partition_init_class.md).

#### 3. Worked Example
A self-written module `MyMod` with one cleared 16-bit variable and its code:

```c
#define MYMOD_START_SEC_VAR_CLEARED_16
#include "MyMod_MemMap.h"
static uint16 MyMod_Counter_u16;
#define MYMOD_STOP_SEC_VAR_CLEARED_16
#include "MyMod_MemMap.h"

#define MYMOD_START_SEC_CODE
#include "MyMod_MemMap.h"
void MyMod_MainFunction(void) { MyMod_Counter_u16++; }
#define MYMOD_STOP_SEC_CODE
#include "MyMod_MemMap.h"
```

GCC has no section pragma, so on a GCC target the header cannot do this job alone. Two ways are
common: a `section` attribute at each object, hidden in a macro, or the option `-fdata-sections`,
which gives every object its own `.bss.<name>` input section. Clang offers a block pragma,
`#pragma clang section`. In all cases the linker script then gathers the `.bss.*` input sections
into a RAM region that the startup code zeroes.

#### 4. Elsewhere

| Environment | How code chooses its section |
|---|---|
| AUTOSAR Classic | Abstract keyword + generated `{Mip}_MemMap.h` → compiler pragma → linker file |
| GCC / Clang directly | `__attribute__((section(".fast_code")))`, collected by the linker script |
| Zephyr | Macros such as `__ramfunc`, `__noinit`, `__nocache`; linker-script snippets per board |
| Linux kernel | `__init`, `__initdata`, `__read_mostly`, `__section()` — freed or grouped by the kernel linker script |

Zephyr's `__noinit` is AUTOSAR's `NO_INIT`; Linux's `__init` is a section whose memory is
released after boot. AUTOSAR's extra step is the per-module header, which keeps compiler
syntax out of portable code entirely.

**Related**
- [01 BSW module structure and file names](01_bsw_module_structure_and_file_names.md) ·
  [03 Compiler abstraction](03_compiler_abstraction.md) ·
  [08 Configuration classes](08_config_classes_precompile_link_postbuild.md)
- Linker side: [Memory layout inventory to linker file](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/06_memory_layout_inventory_to_linker_file.md)
- Build: [From sources to a flashable image](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
