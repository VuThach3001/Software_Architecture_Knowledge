---
id: ar-ecu-configuration-n-04-variants-in-configuration
title: Variants in configuration
kind: concept
packages: [NeoGConf, NeoConf, NeoComVeh]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3.4.1, 2.3.4.3.3, 2.4.4.2, 2.4.7, 3.3.3, 3.3.4, 4.5" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.1, 7.1.6" }
  code:
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_AR/neogconf_sy_ar_con.arxml" }
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_AR/neogconf_sy_ar_val.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecucpartition_ecucvalues.arxml" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx/neocomscl_netmtrx_signal_mapping_ecucvalues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Variants in configuration

### Cue Column
- What is a variation point, and what decides whether it is "in" or "out"?
- Which binding times exist, and which ones can configuration values use?
- What do system constants, value sets and predefined variants each contribute?
- How does the EcuC module tell the tools which variant to build?
- What changes when variation points are bound post-build?
- Which definition attributes allow a value or a count to differ per post-build variant?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    SC["System constants (SwSystemconst)"] --> VS["Value set (SwSystemconstantValueSet)"]
    CR["Post-build criterion"] --> CVS["Criterion value set"]
    VS --> PV["PredefinedVariant"]
    CVS --> PV
    PV --> RES["EcuC: EcucVariationResolver / EcucPostBuildVariants"]
    VP1["Variation point: SwSysCond (formula on system constants)"] -.->|"evaluated with"| VS
    VP2["Variation point: PostBuildVariantCondition"] -.->|"evaluated with"| CVS
    RES --> GEN["Tools and generators: resolve or emit one set per variant"]
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    class SC,VS,CR,CVS,PV,VP1,VP2,GEN gen
    class RES srv
```
*Two kinds of condition, two kinds of value collection, one predefined variant that bundles them, and EcuC that names which variants the build uses.*

This note covers how variants are *modelled* in the configuration. What a variant means
for a module's code — and why it differs from a configuration class — is in
[Configuration classes](../../05_BSW-General/01_learning/08_config_classes_precompile_link_postbuild.md);
it is not repeated here.

**Variation points** (TPS_GenericStructureTemplate 7.1). AUTOSAR describes variants in
one *variant-rich* model: an element marked `atpVariation` may carry a **variation
point** with a condition. The element exists — or the value applies — only when the
condition holds. Two kinds of condition exist:

- **`SwSysCond`** — a formula over **system constants** (`SwSystemconst`), for example
  `TrailerHitch == 1 && Market != 3`. Its `bindingTime` says when it is decided.
- **`PostBuildVariantCondition`** — a test of a **post-build variant criterion**
  against a value; it is decided only at post-build time (TPS_ECUC 2.4.7).

**Binding times** (GST 7.1.6). The full scale, earliest first, is blueprint
derivation, system design, code generation, pre-compile, link, post-build. A `SwSysCond`
in a model names one of the middle four (`BindingTimeEnum`); blueprint derivation and
post-build only appear as the meta-model's upper limits (`AdditionalBindingTimeEnum`),
and post-build variation is written with `PostBuildVariantCondition` instead. The
binding time is the *latest* moment: a variation point may be bound earlier, as soon as
all its system constants have values (TPS_GST_00190). A bound-early point disappears
from the generated code (the tool simply drops the element); a pre-compile point becomes
an `#if`; a post-build point produces one data set per variant.

**What can vary in ECU configuration** (2.3.4.1, 2.4.4.2). Containers, parameter values
and reference values can carry variation points, so both *existence* and *values* may
vary. Only numerical parameter values can hold variant-dependent values; for textual ones
(enumerations, strings) the *existence* of alternative value elements is made variant
instead — one value element per variant, each under its own condition (2.4.4.1).

**Collections that fix the variant** (3.3.4, 3.3.3):

| Element | Holds | Resolves |
|---|---|---|
| `SwSystemconstantValueSet` | A value for each system constant | `SwSysCond` formulas |
| `PostBuildVariantCriterionValueSet` | A value for each post-build criterion | `PostBuildVariantCondition`s |
| `PredefinedVariant` | References to value sets of both kinds | One complete, named variant |
| EcuC `EcucVariationResolver` | References to the predefined variants that apply | What the tools evaluate |
| EcuC `EcucPostBuildVariants` | References to the predefined variants built as post-build sets | Which sets the generators emit |

**Post-build variants** (2.4.7, 3.3.3). With post-build variants, one ECU configuration
yields several configuration sets in one image, and startup chooses one. Every
post-build-capable module must be configured for every referenced variant. The
definition decides what may differ between them: `postBuildVariantValue` (may the value
differ?) and `postBuildVariantMultiplicity` (may the number of instances differ?)
(2.3.4.3.3); a module opts in with `postBuildVariantSupport`. Generated structures are
named after the module prefix and, when there are several, the predefined variant's
short name (TPS_ECUC_08011). Section 4.5 adds a consistency requirement: at
initialisation the module must be able to tell whether a post-build set matches the
pre-compile and link-time configuration it was built with, for example by comparing a
checksum stored on both sides.

> [!TIP]
> Before reading a value, check whether it sits under a variation point. A value can
> look set yet apply to no variant in your build.

#### 2. In the Reference Package
- Variation points are common — about 6,800 in the package's ARXML — and every one uses
  `SwSysCond`; there is no post-build variant condition, no post-build criterion and no
  module with `postBuildVariantUsed` set. Most conditions are bound at code-generation
  time (5,689), a few dozen at pre-compile and link time, 11 at system-design time.
- The largest single user is `NeoComVeh/NeoComScl_NetMtrx/neocomscl_netmtrx_signal_mapping_ecucvalues.arxml`
  with about 3,000 variation points on the signal mapping.
- System constants: `NeoGConf/NeoGConf_AR/neogconf_sy_ar_con.arxml` declares 3,965 of them, and
  `neogconf_sy_ar_val.arxml` gives a value for each one in a value set with its own predefined
  variant. The package holds ten value sets and ten predefined variants in all.
- EcuC's `EcucVariationResolver` in `NeoConf/__CONFIG/config_ecucpartition_ecucvalues.arxml`
  references three predefined variants (two from the NeoESC area, one for adjustable
  system constants); there is no `EcucPostBuildVariants` container.
- On the definition side 3,742 elements allow a post-build-variant value and 1,982 a
  post-build-variant multiplicity; 99 modules declare `postBuildVariantSupport = true`.
  The capability exists; this build does not use it.

How system constants are named and grouped, and how switches become code, is the
subject of the planned notes
[System constants and conditions](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/04_system_constants_and_conditions.md),
[System constants](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants/01_learning/04_system_constants.md) and
[Software switches](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants/01_learning/05_software_switches.md).

#### 4. Elsewhere

| Need | AUTOSAR | Elsewhere |
|---|---|---|
| Feature flags | System constants and `SwSysCond` | Kconfig symbols; product-line `#ifdef` |
| Named product variants | `PredefinedVariant` | Kconfig `defconfig` files; Yocto `MACHINE` / `DISTRO` |
| Decide at boot | Post-build variants chosen by EcuM | Device-tree selected by the bootloader |
| Formal model | Variation points in one variant-rich model | Feature models (FODA), pure::variants (to verify) |

**Related**
- [01 Parameter definitions and values](01_parameter_definition_and_values.md) ·
  [02 Containers, references and multiplicity](02_containers_references_multiplicity.md)
- General: [Configuration classes](../../05_BSW-General/01_learning/08_config_classes_precompile_link_postbuild.md) ·
  [ARXML and the meta-model](../../02_Methodology-and-Templates/01_learning/02_arxml_and_meta_model.md)
- Specific: [Device variants](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants/01_learning/06_device_variants.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
