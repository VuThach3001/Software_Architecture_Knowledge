---
id: ar-bsw-general-n-07-version-checks
title: Version checks
kind: concept
packages: [NeoBSMM, NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.8, 8.3.4, 10.3" }
    - { release: R19-11, document: SWS_StandardTypes, section: "8.1.2" }
    - { release: R19-11, document: SRS_BSWGeneral, section: "5.1.6.7" }
    - { release: R19-11, document: TR_ClassicPlatformReleaseOverview, section: "1.3.1, 1.3.2, 1.3.5" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM.c, BswM_CanSM.h] }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf", symbols: [CanIf.h, CANIF_AR_RELEASE_MAJOR_VERSION] }
    - { package: configuration_output, path: "_neoout", symbols: [Compiler.h, COMPILER_AR_RELEASE_MINOR_VERSION] }
status: reviewed
---

# Cornell Notes

## Topic: Version checks

### Cue Column
- Which eight "published information" defines does every BSW module provide?
- Which AUTOSAR release numbers belong to R19-11?
- What exactly does an inter-module check compare, and what does it ignore?
- Why are the vendor's own SW version numbers not checked across modules?
- When does the vendor increase major, minor or patch version?
- What does `<Mip>_GetVersionInfo` return, when is it available, and when may it be called?
- What does a commented-out version check tell an integrator?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph B["Module B: B.h (published information)"]
        BV["B_VENDOR_ID, B_MODULE_ID"]
        BAR["B_AR_RELEASE_MAJOR / MINOR / REVISION_VERSION"]
        BSW["B_SW_MAJOR / MINOR / PATCH_VERSION"]
    end
    subgraph A["Module A: A.c"]
        INC["#include B.h"]
        CHK{"B AR major and minor equal to what A expects?"}
    end
    BAR --> CHK
    INC --> CHK
    CHK -- "yes" --> OK["compile continues"]
    CHK -- "no" --> ERR["#error: incompatible AUTOSAR release"]
    APP["Tester or SWC"] -- "B_GetVersionInfo(&info)" --> RT["Std_VersionInfoType: vendorID, moduleID, sw_major/minor/patch"]
    BV -.-> RT
    BSW -.-> RT
    classDef src fill:#cfe8ff,stroke:#4a78a8
    classDef base fill:#e0e0e0,stroke:#666
    classDef err fill:#ffd6d6,stroke:#b35050
    class BV,BAR,BSW,INC,CHK src
    class OK,RT,APP base
    class ERR err
```
*Two uses of the same defines: at compile time a module checks the AUTOSAR release of every foreign header it includes; at run time anyone may ask a module for its identity and SW version.*

**Published information.** Every module states who made it and which specification it
implements, as plain `#define`s in its headers, named `<MIP>_<PI>` and protected against
double definition (SWS_BSW_00059, SWS_BSWGeneral 10.3):

| Define | Type | Meaning |
|---|---|---|
| `<MIP>_VENDOR_ID` | uint16 | Vendor id from the AUTOSAR vendor list |
| `<MIP>_MODULE_ID` | uint16 | Module id from the AUTOSAR list of BSW modules |
| `<MIP>_AR_RELEASE_MAJOR_VERSION` | uint8 | AUTOSAR release the implementation is based on: major … |
| `<MIP>_AR_RELEASE_MINOR_VERSION` | uint8 | … minor … |
| `<MIP>_AR_RELEASE_REVISION_VERSION` | uint8 | … revision |
| `<MIP>_SW_MAJOR_VERSION` | uint8 | Vendor's own version: incompatible change |
| `<MIP>_SW_MINOR_VERSION` | uint8 | Compatible extension |
| `<MIP>_SW_PATCH_VERSION` | uint8 | Bug fix, compatible both ways |

The vendor id is written without a cast so the preprocessor can compare it
(SWS_BSW_00161). The vendor numbering follows SWS_BSW_00162: a change that breaks the API
raises major, a downward-compatible addition raises minor, a fix raises patch, and raising
a digit resets the less significant ones.

**Which release numbers?** Since 2019 AUTOSAR names releases by year and month, `Ryy-mm`,
but the modules still carry the old three-part numbers: R19-11 corresponds to 4.5.0
(TR_ClassicPlatformReleaseOverview 1.3.1, 1.3.2, 1.3.5). A module written against R19-11 therefore
publishes AR release 4.5.0.

**The inter-module check.** Mixing headers of different AUTOSAR releases can compile and
still be wrong — a renamed type, a changed parameter. So every module checks, for each header
it includes that belongs to *another* module, that the major and minor AUTOSAR release
numbers are exactly the ones it expects, and fails the build otherwise (SWS_BSW_00036,
SWS_BSWGeneral 5.1.8; from SRS_BSW_00004). The revision is left out because AUTOSAR intends
revisions of one major/minor release to stay compatible (note to SWS_BSW_00036); the vendor's
SW numbers are each vendor's own counting. Section 5.1.8 adds a second line of defence: a
configuration tool checks that all integrated modules belong to the same major/minor release.

```c
/* In a self-written MyMod.c, after #include "Det.h" */
#if ((DET_AR_RELEASE_MAJOR_VERSION != MYMOD_AR_RELEASE_MAJOR_VERSION) || \
     (DET_AR_RELEASE_MINOR_VERSION != MYMOD_AR_RELEASE_MINOR_VERSION))
#error "MyMod: AUTOSAR release of Det.h does not match"
#endif
```

> [!WARNING]
> The check only compares numbers. Two modules can both claim 4.5 and still disagree because
> one vendor implemented a different revision of an interface; and a matching *mismatch*
> may be harmless. The check is a tripwire, not a proof.

**Version at run time.** The optional service `<Mip>_GetVersionInfo` returns the vendor id,
module id and SW version through one pointer parameter of type `Std_VersionInfoType`
(SWS_BSW_00052; SWS_StandardTypes 8.1.2). It is synchronous and reentrant
(SWS_BSW_00064), may be called at any time — even before init (SWS_BSW_00164) — and exists
only if the pre-compile switch `<Ma>VersionInfoApi` is on, which is off by default
(SWS_BSW_00051, 00236). The AUTOSAR release numbers are not in the structure; they exist only
at compile time.

**Why two mechanisms.** The compile-time check protects the integrator: a mismatch stops the
build before anything is flashed. The run-time query serves the people who meet the ECU later
— a tester, a diagnostic service or a logging component that wants to record exactly which
module versions are running in a vehicle. Both read the same published defines, so there is
one source of truth per module.

#### 2. In the Reference Package
- The published information is present throughout: about 101 module definitions declare AUTOSAR
  minor version 5 (R19-11), about 14 still declare minor 2 (for example `PduR.h`, the Nm and
  FlexRay state-manager configuration headers, `NeoConf/BswPfAdp/SchM.h` and several supplier
  `neo_*` libraries), two declare 0. The generated base headers `Std_Types.h` and `Compiler.h`
  both declare 4.5.0.
- 183 C sources and headers in the package folders contain an AUTOSAR-release comparison; in
  88 of them every such check is commented out — for example the CanSM check in
  `NeoBSMM/BswM/BswM_CanSM.h`, the Det check in `NeoBSMM/BswM/BswM.c` and the checks for the upper
  modules in `NeoCanStack/CanIf/CanIf_Prv.h`. The mixed minor versions above are a likely reason
  (to verify against the package's integration documentation).
- `BswM_Init` (in `BswM.c`) makes a different check at run time: it accepts the post-build
  configuration only if the module id, vendor id and SW major/minor version stored in it match
  BswM's own published information — a guard against configuration data generated for
  another BswM version.
- The Det configuration switches `GetVersionInfo` off (`_neoout/Det_Cfg.h`), in line with the default.
- Related planned notes: [Anatomy of a BSW module](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/06_anatomy_of_a_bsw_module.md),
  [Project values per module](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/02_project_values_per_module.md).

#### 4. Elsewhere

| | AUTOSAR Classic | Linux kernel | Zephyr / Linux user space |
|---|---|---|---|
| Interface compatibility | Preprocessor check of AR major/minor per foreign header | `vermagic` string; modules for another kernel refuse to load | Semantic versioning of the SDK; `KERNEL_VERSION_*` macros |
| Implementation version | `<MIP>_SW_*` defines | `MODULE_VERSION()` | `sys/version.h`, `pkg-config --modversion` |
| Run-time query | `<Mip>_GetVersionInfo` | `modinfo`, `/sys/module/*/version` | `sys_kernel_version_get()` |
| Shared libraries | — (static linking) | — | ELF soname major version, symbol versioning |

The Linux `vermagic` check is the closest relative: compare a few numbers early and refuse to
combine parts that were built against different interfaces.

**Related**
- [01 BSW module structure and file names](01_bsw_module_structure_and_file_names.md) ·
  [02 Standard and platform types](02_standard_and_platform_types.md) ·
  [06 Development and production errors](06_development_and_production_errors.md)
- Release history: [Classic versus Adaptive](../../01_Layered-Architecture/01_learning/04_classic_vs_adaptive.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
