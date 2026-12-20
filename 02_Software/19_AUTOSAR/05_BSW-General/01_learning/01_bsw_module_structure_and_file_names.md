---
id: ar-bsw-general-n-01-bsw-module-structure-and-file-names
title: BSW module structure and file names
kind: concept
packages: [NeoCanStack, NeoCel, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.1, 5.1.2, 5.1.3, 5.1.4, 5.1.5, 5.1.6, 5.1.7" }
    - { release: R4.2.2, document: SWS_BSWGeneral, section: "5.1.2, 5.1.7.3, 5.1.7.5, 5.1.7.6, 5.1.7.7" }
    - { release: R19-11, document: SWS_StandardTypes, section: "5.2.1" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf", symbols: [CanIf.h, CanIf_Cbk.h, CanIf_Prv.h, CanIf_Transmit.c] }
    - { package: configuration_output, path: "_neoout", symbols: [CanIf_Cfg.h, CanIf_PBcfg.c, CanIf_PBcfg.h] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap", symbols: [CanIf_MemMap.h] }
status: reviewed
---

# Cornell Notes

## Topic: BSW module structure and file names

### Cue Column
- What is the difference between the module abbreviation `<Ma>` and the module implementation prefix `<Mip>`?
- How is `Eep_21_LDExt` built, and when are vendor id and API infix needed?
- Which two files must every BSW module have, and which are conditional?
- Which files does an implementation source *have* to include?
- Why does every header have an include guard — except the memory-mapping header?
- What did R19-11 drop from the file table compared with R4.2.2?
- Where do the files of one module end up in a real workspace: package, `_neoout`, `_neogen`?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph SRC["Delivered with the module"]
        C["Xxx.c, Xxx_Ie.c: implementation"]
        H["Xxx.h: API declarations"]
        CB["Xxx_Cbk.h: callbacks"]
        IRQ["Xxx_Irq.c: interrupt frames"]
        BSWMD["BSW module description (ARXML)"]
    end
    subgraph GEN["Generated from the configuration"]
        CFG["Xxx_Cfg.h: pre-compile switches"]
        LC["Xxx_Lcfg.c: link-time constants"]
        PB["Xxx_PBcfg.c: post-build structures"]
    end
    subgraph INT["Provided by the integration"]
        MM["Xxx_MemMap.h: sections"]
        SCHM["SchM_Xxx.h: BSW scheduler API"]
        RTEH["Rte_Xxx.h: for AUTOSAR Services"]
    end
    C --> H
    C --> MM
    C --> SCHM
    C -.-> RTEH
    H --> CFG
    H --> CB
    IRQ --> H
    BSWMD -. "describes" .-> C
    classDef src fill:#cfe8ff,stroke:#4a78a8
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef int fill:#ffd6d6,stroke:#b35050
    class C,H,CB,IRQ,BSWMD src
    class CFG,LC,PB gen
    class MM,SCHM,RTEH int
```
*`Xxx` stands for the module implementation prefix. Blue files come with the module, yellow ones are generated from the ECU configuration, red ones are produced for the whole ECU at integration.*

**Names first.** Every BSW module has a *module abbreviation* `<Ma>` from the AUTOSAR list
of modules — `EcuM`, `CanIf`, `Com` — and its upper-case form `<MA>` (SWS_BSWGeneral 5.1.1,
SWS_BSW_00101). Identifiers, file names and APIs use the *module implementation prefix*
`<Mip>`, which is `<Ma>` optionally followed by `_<vendorId>_<vendorApiInfix>`
(SWS_BSW_00102). `Eep_21_LDExt` is an EEPROM driver from vendor 21 with the infix `LDExt`;
the extension is what lets two EEPROM drivers live in one image, so it matters most for
multiply instantiated drivers. For complex drivers the prefix comes from their
`apiServicePrefix`.

Every file of the implementation is named `<Mip>[_<Ie>]*.*`, where `<Ie>` is an optional
implementation-specific extension such as `CanIf_MainFncs.c` (SWS_BSW_00103). File names are
case sensitive whatever the file system, and two files may not differ only by case
(SWS_BSW_00170, SWS_BSW_00171).

**The file set.** R19-11 lists the files per module in Table 1 of 5.1.2:

| File | Status | Example | Holds |
|---|---|---|---|
| Module documentation | mandatory | — | Overview, files, deviations, resources, integration, configuration (5.1.5) |
| BSW module description | mandatory | ARXML | Formal description per the BSW Module Description Template, e.g. schedulable entities and AUTOSAR Interfaces (5.1.4, 5.1.6.1, 7.1.14) |
| Implementation source | mandatory | `Com.c` | The code (5.1.6.1) |
| Implementation header | mandatory | `Com.h` | API declarations, at least `<Mip>.h` (5.1.7.1) |
| Link-time configuration source | conditional | `Com_Lcfg.c` | Link-time constants; `<Mip>_Cfg.c` is the other allowed name (5.1.6.2, SWS_BSW_00013) |
| Post-build configuration source | conditional | `Com_PBcfg.c` | Post-build structures (5.1.6.3) |
| Interrupt frame source | conditional | `Gpt_Irq.c` | Interrupt frames, separate from the service routines (5.1.6.4) |

<details><summary>What R4.2.2 listed in addition</summary>

R4.2.2 had six header types in its table: besides the implementation header also the
callback header `<Mip>_Cbk.h`, the debugging header `_Dbg.h` (already obsolete), the
pre-compile configuration header `_Cfg.h`, and the link-time and post-build configuration
headers `_Lcfg.h` and `_PBcfg.h` (R4.2.2 SWS_BSWGeneral 5.1.2 and 5.1.7.3–5.1.7.7). R19-11
removed them from the table and from 5.1.7, yet still refers to the pre-compile configuration
header (SWS_BSW_00031) and the link-time and post-build headers (SWS_BSW_00033, 00035) in its
chapter 10. In practice every stack still uses these names.

</details>

**What a source file must include** (5.1.6.1): its own implementation header, so the
compiler checks declarations against definitions (SWS_BSW_00005); its memory-mapping header
`<Mip>_MemMap.h` (SWS_BSW_00006); the module interlink header `SchM_<Mip>.h` if it uses the
BSW scheduler or has schedulable entities such as main functions (SWS_BSW_00007); `Dem.h` if
it reports production errors (SWS_BSW_00008); and the callback headers it implements or calls
(SWS_BSW_00009, 00010). The implementation header includes `Std_Types.h` when the module uses
standard types (SWS_BSW_00024) and, for an AUTOSAR Service, its RTE application types header
(SWS_BSW_00023). Communication modules take their types through `ComStack_Types.h`, which
includes the standard types (SWS_StandardTypes 5.2.1). Both directions are kept narrow: import
only what is needed, export only what others need (SWS_BSW_00104, 00105).

**Include guards** protect every header against double inclusion, with nothing but comments
outside the `#ifndef … #endif` bracket — except memory-mapping headers (SWS_BSW_00249). Those
are *meant* to be included many times, once per section switch (note 04).

```mermaid
flowchart TB
    SRC["Xxx.c"] --> OWN["Xxx.h"]
    SRC --> MM["Xxx_MemMap.h"]
    OWN --> CFG["Xxx_Cfg.h"]
    OWN --> STD["Std_Types.h"]
    CST["ComStack_Types.h (communication modules)"] --> STD
    STD --> PT["Platform_Types.h"]
    STD --> CMP["Compiler.h"]
    CMP --> CC["Compiler_Cfg.h"]
    MM --> PRAG["compiler pragma: section switch"]
    classDef src fill:#cfe8ff,stroke:#4a78a8
    classDef base fill:#e0e0e0,stroke:#666
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef mm fill:#ffd6d6,stroke:#b35050
    class SRC,OWN src
    class STD,PT,CMP,CC,CST base
    class CFG gen
    class MM,PRAG mm
```
*How `Compiler.h`, `MemMap.h` and `Std_Types.h` relate: the standard types header is the single door to integer types and compiler macros; the memory-mapping header is included by the source directly and only produces section pragmas.*

#### 2. In the Reference Package
A module's files are spread over three places:

| Place | CanIf example | Role |
|---|---|---|
| Package folder `NeoCanStack/CanIf` (75 files) | `CanIf.h`, `CanIf_Cbk.h`, `CanIf_Types.h`, `CanIf_Prv.h`, one source per function group (`CanIf_Transmit.c`, `CanIf_RxIndication.c`, `CanIf_Init.c` …), `CanIf_BSWMD.arxml`, generator templates `*.xpt` | Delivered module |
| `_neoout` | `CanIf_Cfg.h`, `CanIf_PBcfg.c`, `CanIf_PBcfg.h`, `CanIf_cfg.c` | Generated by the configuration process |
| `_neogen/neobuild/filegroup/includes/armemmap` | `CanIf_MemMap.h` | Generated during the build (build action `rtegen.codegen.armemmap`) |

Across the whole `_neoout` folder there are 194 `*_Cfg.h`, 72 `*_PBcfg.c`, 58 `*_PBcfg.h`, 21
`*_Cbk.h` and only 3 `*_Lcfg.c` files, but 105 `*_Cfg.c` and 24 lower-case `*_cfg.c` files —
the other name SWS_BSW_00013 allows for a link-time configuration source; there are 269 module
memory-mapping headers in `armemmap`.
The base headers (`Std_Types.h`, `Platform_Types.h`, `Compiler.h`) are generated from the
`NeoCel` package into `_neoout`.

> [!WARNING]
> Case is not consistent everywhere: `_neoout` has `CanIf_cfg.c` next to `CanIf_Cfg.h`, and the
> project's `NeoConf/NeoCel_NeoConf/compiler_cfg.h` (copied to `_neogen/neobuild/filegroup/includes/project`)
> is included by `_neoout/Compiler.h` as `Compiler_Cfg.h`. The build only finds it because Windows
> file names are case insensitive; SWS_BSW_00170 treats names as case sensitive, and a
> case-sensitive build host would not find that header.

The anatomy of a module in the package is the planned note
[Anatomy of a BSW module](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/06_anatomy_of_a_bsw_module.md);
suffixes and prefixes in [Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md)
and [Naming and prefixes](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/10_naming_and_prefixes.md).

#### 3. Worked Example
Follow `NeoCanStack/CanIf/CanIf_Transmit.c` through the preprocessor. It includes `CanIf_Prv.h`,
which includes `CanIf.h`; that header pulls in `CanIf_Types.h` → `ComStack_Types.h` →
`Std_Types.h` → `Platform_Types.h` and `Compiler.h`, then the generated `CanIf_Cfg.h` and
`CanIf_PBcfg.h`. Before the first function the file defines `CANIF_START_SEC_CODE` and
includes `CanIf_MemMap.h`; after the last one it defines the matching STOP symbol and
includes it again.

![The include chain of CanIf_Transmit.c lights up as it compiles](assets/01_bsw_module_structure_and_file_names-include-chain.svg)

*Eight steps from source file to object file. Colours show who owns each file: module, base package, configuration generator, memory-mapping generator.*

#### 4. Elsewhere

| | AUTOSAR BSW module | Zephyr driver | Linux kernel module |
|---|---|---|---|
| Public API | `<Mip>.h` | `include/zephyr/drivers/<class>.h` (one API per class) | Exported symbols, headers in `include/linux` |
| Implementation | `<Mip>[_<Ie>].c` | `drivers/<class>/<vendor>_<name>.c` | `drivers/<subsystem>/*.c` |
| Configuration | Generated `_Cfg.h`, `_PBcfg.c` | Kconfig (`autoconf.h`) and devicetree (`devicetree_generated.h`) | Kconfig, device tree, module parameters |
| Description | BSW module description (ARXML) | Devicetree binding (YAML) | `MODULE_*` macros |

Zephyr is close in spirit: configuration becomes generated headers the driver includes, and
the build fails early if a binding and the driver disagree. It has no rule like the AUTOSAR
prefix, but drivers are named by vendor and device class.

**Related**
- Next in this topic: [02 Standard and platform types](02_standard_and_platform_types.md) ·
  [03 Compiler abstraction](03_compiler_abstraction.md) · [04 Memory mapping](04_memory_mapping.md) ·
  [08 Configuration classes](08_config_classes_precompile_link_postbuild.md)
- Compile pipeline: [The compile pipeline](../../../05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md)
- Specific side: [Anatomy of a BSW module](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/06_anatomy_of_a_bsw_module.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
