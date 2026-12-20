---
id: ar-bsw-general-n-08-config-classes-precompile-link-postbuild
title: Configuration classes - pre-compile, link time, post-build
kind: concept
packages: [configuration_output, NeoCanStack, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.6.2, 5.1.6.3, 7.1.5, 8.3.2, 10.1.5, 10.2.3, 10.2.4, 10.2.5, 10.2.6" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "9000a, 9000b, 9000e, y000h, y000m, y000n, axcvb" }
    - { release: R19-11, document: SRS_BSWGeneral, section: "5.1.1.22, 5.1.1.23, 5.1.1.26" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [CanIf_Cfg.h, CANIF_CONFIGURATION_VARIANT, CanIf_PBcfg.c, EcuM_PBcfg.c, EcuM_Lcfg.c, E2EXf_Lcfg.c] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap", symbols: [CanIf_MemMap.h, CANIF_START_SEC_CONFIG_DATA_UNSPECIFIED] }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf", symbols: [CanIf_Init.c] }
status: reviewed
---

# Cornell Notes

## Topic: Configuration classes - pre-compile, link time, post-build

### Cue Column
- At which three points in the build can a configuration value be fixed?
- What does each class cost in flexibility, code size and run-time overhead?
- Why are optional features switched with `STD_ON`/`STD_OFF` and compared with `==`?
- What is link-time configuration good for, and why is it rare?
- How does a module find its post-build data, and who passes the pointer?
- What is the difference between a configuration *class* and a configuration *variant*?
- What must be known about the memory layout to reflash only the post-build data?

### Notes Section

#### 1. Essence

```mermaid
gantt
    title When a configuration value is bound
    dateFormat X
    axisFormat %s
    section Build
    Generate Xxx_Cfg.h and Xxx_PBcfg.c :g, 0, 2s
    Pre-compile binding in the preprocessor :crit, p, after g, 2s
    Compile to object code            :c, after p, 2s
    Link-time binding of Xxx_Lcfg.o :crit, l, after c, 2s
    section Later
    Post-build binding by flashing new data :crit, pb, after l, 2s
    Xxx_Init gets the selected set :r, after pb, 2s
```
*The three binding points on one line: the later a value is fixed, the more can change without recompiling the module — at the price of memory and indirection.*

**Three classes.** Every configuration parameter of a BSW module belongs to one of three
configuration classes, and each module specification marks per parameter which classes are
allowed (SWS_BSWGeneral 10.1.5). The layered-architecture document explains the trade-off
(pages 9000a–y000k):

| Class | Fixed | Lives in | Strength | Cost |
|---|---|---|---|---|
| Pre-compile time | Before compilation | `<Mip>_Cfg.h` (and `<Mip>_Cfg.c`) as `#define`s | Smallest, fastest code; unused features removed | Recompile the module for each change; source code needed |
| Link time | After compilation, before linking | `<Mip>_Lcfg.c` constants, read directly or through a pointer | Module delivered as object code; configuration compiled separately | Rebuild and relink the image; data in ROM |
| Post-build | After linking, even after flashing | `<Mip>_PBcfg.c` structures in their own segment | Change or select data without rebuilding the code | Indirection at run time; fixed data layout; more ROM |

**Pre-compile time.** Values are set at source level and seen by the preprocessor
(SWS_BSW_00183, from SRS_BSW_00397). Optional functionality is switched on or off by a
pre-compile parameter with `STD_ON`/`STD_OFF` (SWS_BSW_00029), so disabled code never reaches
the object file. A switch is always *compared* — `#if (XXX_FEATURE == STD_ON)` — and never
tested with `#ifdef` (SWS_BSW_00123): with `#ifdef`, a switch defined as `STD_OFF` would still
enable the code.

**Link time.** Used when a module is available only as object code, for example for IP
protection or warranty reasons (EXP page 9000e). The configuration is compiled on its own into
`<Mip>_Lcfg.c` and linked with the module (SWS_BSW_00184, from SRS_BSW_00398). The module reads
it through a read-only reference to an external configuration instance (SWS_BSW_00056); with a
single set the layered-architecture document also allows direct access to the external
constants. A change still needs a relink of the whole image.

**Post-build.** Configuration data is collected in one structure per module, the post-build
configuration data structure (SWS_BSW_00057), defined in `<Mip>_PBcfg.c` and located in its
own memory segment so that it can be loaded independently of the code — the classic example
is a loadable CAN configuration (10.2.5). The module receives a const pointer to it through
`<Mip>_Init` (SWS_BSW_00160). Only EcuM holds pointers for modules that must start before
BswM; BswM initialises the rest (SWS_BSW_00158). Because the code is not rebuilt, the layout
must be agreed in advance: an index known to EcuM gives each module's start address, and each
module alone knows the layout of its own data (EXP pages y000n, axcvb).

```mermaid
flowchart LR
    VP["Variation point in the configuration"] --> PRE["bound at pre-compile: #if on variant symbol"]
    VP --> LNK["bound at link time: choose which Lcfg object"]
    VP --> PB["bound at post-build: several PBcfg sets in flash"]
    PB --> SEL["EcuM_DeterminePbConfiguration() picks a set at startup"]
    SEL --> INIT["EcuM / BswM call Xxx_Init(&set_n)"]
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef gen fill:#fff3b0,stroke:#a89120
    class VP,PRE,LNK,PB gen
    class SEL,INIT srv
```
*Variants are orthogonal to classes: a variation point can be bound at any of the three times; only post-build binding lets one image serve several vehicles.*

**Classes versus variants.** A *configuration variant* lets one ECU serve different roles —
another vehicle line, another equipment level. Variants exist independently of the classes;
their variation points can be bound at pre-compile, link or post-build time (SWS_BSW_00226).
If they are bound post-build, one set per variant is generated and flashed, and the variant is
chosen without reprogramming (SWS_BSW_00227): EcuM calls `EcuM_DeterminePbConfiguration()` at
startup and passes each module the pointer into the chosen set (SWS_BSW_00228). This is the
case where the init pointer must not be `NULL` (note 05). Do not confuse these with the
implementation variants VARIANT-PRE-COMPILE, VARIANT-LINK-TIME and VARIANT-POST-BUILD (EXP page
y000m): those state which classes a module implementation allows for its parameters.

> [!TIP]
> A module's generated files hint at its class: only a `_Cfg.h` suggests pre-compile, an
> `_Lcfg.c` link time, a `_PBcfg.c` post-build. The file name is not proof — check the module's
> variant switch and whether `<Mip>_Init` actually uses its pointer (CanIf below).

#### 2. In the Reference Package
- `_neoout` holds 194 `*_Cfg.h`, 105 `*_Cfg.c`, 72 `*_PBcfg.c`, 58 `*_PBcfg.h` and only three
  `*_Lcfg.c` (`EcuM_Lcfg.c`, `E2EXf_Lcfg.c` and one gateway router) — link time is as rare as
  the theory predicts.
- CanIf has a `_neoout/CanIf_PBcfg.c` with its `CanIf_Config` structure, but it is configured as
  pre-compile: `CANIF_CONFIGURATION_VARIANT` is `CANIF_CFG_VAR_PC` in `_neoout/CanIf_Cfg.h`, so
  `CanIf_Init` ignores its parameter and uses `&CanIf_Config`, and EcuM's table passes
  `NULL_PTR` for CanIf (note 05). The structure sits in `CANIF_START_SEC_CONFIG_DATA_UNSPECIFIED`;
  `CanIf_MemMap.h` also offers `..._CONFIG_DATA_POSTBUILD_*` keywords, but no CanIf source uses
  them. Its optional features are pre-compile switches in `_neoout/CanIf_Cfg.h`.
- There is one EcuM configuration set: the array of sets in `_neoout/EcuM_PBcfg.c` has a single
  entry (`ECUM_NO_OF_ECUMCONFIGSETS` is 1). Hardware and vehicle variants are handled
  elsewhere — see the planned note
  [Device variants](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants/01_learning/06_device_variants.md).
- No separate post-build segment exists in this build: 34 `*_PBcfg.c` files use
  `..._CONFIG_DATA_POSTBUILD_*` or `..._VAR_CLEARED_POSTBUILD_*` keywords, but every
  post-build branch in the generated memory-mapping headers selects the default read-only
  section, so the data is linked with the ordinary constants.
- Where generated files come from: planned notes
  [Where configuration lives](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/09_where_configuration_lives.md)
  and [Generated configuration code and reports](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/08_generated_configuration_code_and_reports.md).

#### 4. Elsewhere

| Binding time | AUTOSAR Classic | Zephyr | Linux |
|---|---|---|---|
| Before compile | Pre-compile `_Cfg.h` | Kconfig → `autoconf.h`; devicetree → generated macros | Kconfig → `autoconf.h` |
| At link | Link-time `_Lcfg.c` | Linker-section iterables (`STRUCT_SECTION_ITERABLE`) | Built-in vs module objects |
| After build | Post-build `_PBcfg` set | Settings subsystem, runtime devicetree overlays are rare | Device tree blob passed by the bootloader; module parameters; sysfs |
| Variant selection | `EcuM_DeterminePbConfiguration` | Board revision, one image per board | Device-tree compatible match at boot |

Linux's device tree blob is the strongest post-build mechanism: one kernel image, the hardware
description chosen and loaded by the bootloader. Classic AUTOSAR's post-build sets are the
same idea with a fixed C structure instead of a parsed tree. Adaptive AUTOSAR moves most
configuration to deployment manifests read at run time (to verify).

**Related**
- [01 BSW module structure and file names](01_bsw_module_structure_and_file_names.md) ·
  [05 Main functions and init](05_main_functions_and_init.md) · [04 Memory mapping](04_memory_mapping.md)
- Topic: [ECU configuration](../../06_ECU-Configuration/README.md) ·
  [Methodology and templates](../../02_Methodology-and-Templates/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
