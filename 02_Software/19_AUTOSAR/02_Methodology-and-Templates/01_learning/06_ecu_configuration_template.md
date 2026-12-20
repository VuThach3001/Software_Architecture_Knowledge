---
id: ar-methodology-and-templates-n-06-ecu-configuration-template
title: ECU configuration template
kind: concept
packages: [NeoCanStack, NeoConf]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.1, 2.2, 2.3.1, 2.4.1, 2.4.2, 2.4.2.1, 4.2, 4.3, 4.5, A.1.1, A.1.2" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.2.2.2, 2.7.3, 2.7.4, 2.7.7" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Prot_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoCanStack/CanIf/canif_ecucvalues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: ECU configuration template

### Cue Column
- Why does AUTOSAR use one generic language for all module configurations?
- What is the difference between an ECU configuration parameter *definition* and an ECU configuration *value*?
- Where do standardized definitions live, and where do vendor definitions live?
- What does an `EcucValueCollection` point to?
- Why may one module's values be split across several files?
- Which jobs do editors and generators each have, and what must a generator check?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph DEF["Definition side (M1, written once per implementation)"]
        DC["EcucDefinitionCollection"] --> MD["EcucModuleDef"]
        MD --> CD["Container definitions"]
        CD --> PD["Parameter and reference definitions"]
    end
    subgraph VAL["Value side (M1, written per ECU)"]
        VC["EcucValueCollection"] --> MV["EcucModuleConfigurationValues"]
        MV --> CV["Container values"]
        CV --> PV["Parameter and reference values"]
    end
    MV -.->|"DEFINITION-REF"| MD
    CV -.->|"DEFINITION-REF"| CD
    PV -.->|"DEFINITION-REF"| PD
    VC -.->|"ecuExtract"| EX["ECU Extract"]
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef app fill:#cfe8ff,stroke:#4a7db5
    class DC,MD,CD,PD gen
    class VC,MV,CV,PV,EX app
```
*Two parallel trees: every value element names, by path, the definition element it instantiates.*

**One language for everything.** BSW modules have thousands of parameters, and each
vendor adds its own. Instead of a schema per module, AUTOSAR defines a single, generic
*configuration language* made of **containers** (groups) and **parameters** (values),
plus references (TPS_ECUConfiguration 2.1). Standardized and vendor-specific parameters
are expressed with the same elements, so one generic editor can handle any module, and
a vendor parameter can later be standardized without changing the format.

**Definition and values** (2.1, 2.2). The language has two halves:

- the **ECU Configuration Parameter Definition** says *what may be configured*: which
  containers exist, which parameters each holds, their type, range, default and
  multiplicity, and at which time they may be fixed;
- the **ECU Configuration Values** say *what is configured on this ECU*: one value tree
  per module, each element pointing at its definition.

Both are ARXML (M1). The definition is a model *about* configuration — a
template-of-a-template — which is why the TPS calls itself a "configuration metamodel":
it defines the M2 classes (`EcucModuleDef`, `EcucParamConfContainerDef`,
`EcucIntegerParamDef`, … and their value counterparts), and each module's definition is
an M1 instance of them (2.2). An editor can either interpret the definition file at run
time or have the structure hard-coded; interpretation picks up vendor changes at once.

**Who writes what.**

| Artefact | Written by | Where | Detail |
|---|---|---|---|
| Standardized Module Definition (StMD) | AUTOSAR | package `/AUTOSAR/EcucDefs/` (TPS_ECUC_02130), published as `MOD_ECUConfigurationParameters` | [note on definitions](../../06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md) |
| Vendor Specific Module Definition (VSMD) | Module vendor | vendor's own package, referenced from the BSWMD | [vendor definitions](../../06_ECU-Configuration/01_learning/03_vendor_specific_module_definitions.md) |
| Preconfigured / recommended values | Module vendor | delivered bundle | [note 05](05_bsw_module_description_template.md) |
| ECU Configuration Values | Integrator, editors, tools | project | this note |

**Top-level value structure** (2.4.1, 2.4.2). An `EcucValueCollection` is the anchor: it
references the **ECU Extract** that defines the ECU's environment and all
`EcucModuleConfigurationValues` of that ECU. Each module configuration references its
definition and the `BswImplementation` it configures, and states the configuration
variant chosen for this implementation (pre-compile, link time or post-build).

**Splitting** (2.4.2.1). The container content of a module configuration is
*splitable*, so one module's values may be spread over many files — for example values
fixed at pre-compile time in one file and post-build values in another, produced in
different process steps. Tools merge files whose containers have the same paths into one
model. Each split part must be identifiable, by short name or by definition reference.

**Editors, generators and rules** (4.2–4.5, A.1). The standard lays down rules rather
than tools:

1. **Base configuration** (4.2): create at least `lowerMultiplicity` instances of every
   mandatory container, parameter and reference, none of the optional ones, and fill
   initial values from four sources in falling priority — values *fixed* by the
   vendor's preconfigured configuration, values derived from the ECU Extract (bus speed,
   frames, signals), the vendor's *recommended* values, the definition's defaults. An
   existing configuration is merged, not overwritten.
2. **Editors** (4.3): merge value descriptions, let the user work on a subset such as
   only the post-build parameters, import and export single module configurations, and
   accept any package structure.
3. **Generators** read only their module's values (TR_Methodology 2.7.7), translate them
   into implementation-specific C structures and are expected to check error,
   consistency and completeness of what they need.
4. **Post-build consistency** (4.5): post-build data generated separately must still fit
   the code that was compiled against it.

Editors may be custom per module, generic (driven by the definition) or plug-ins of a
common tool framework; generation may be one tool per module or one tool for all (A.1.1,
A.1.2).

```mermaid
sequenceDiagram
    participant D as Definitions (VSMD)
    participant E as Editor
    participant V as Values (ARXML)
    participant G as Module generator
    participant C as C sources
    D->>E: structure, types, ranges, multiplicities
    E->>V: write values, each with DEFINITION-REF
    V->>G: module's own values (merged from all files)
    D->>G: definitions for checks
    G->>G: error, consistency, completeness checks
    G->>C: Xxx_Cfg.h, Xxx_PBcfg.c, ...
```
*The definition is read twice: by the editor to offer the right fields, by the generator to check what it receives.*

#### 2. In the Reference Package
- 369 definition files (most named `*_EcucParamDef_confrules.arxml`) hold 371 module
  definitions; 217 carry the vendor-specific category, the other 154 no category, and
  none is a standardized definition — the StMDs are not part of the package.
- 419 value files hold 788 module configurations; 58 files also carry an
  `EcucValueCollection` that lists their module configurations.
- CanIf shows the split: definition `NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml`,
  vendor-delivered values for a helper module in `NeoCanStack/CanIf/CanIf_Prot_EcucValues.arxml`,
  and the project's one-parameter file `NeoConf/NeoCanStack/CanIf/canif_ecucvalues.arxml`.

How definitions, rules and values flow through the build is described in
[Parameter definitions and rules](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/01_parameter_definitions_and_rules.md)
and [Project values per module](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/02_project_values_per_module.md).

#### 4. Elsewhere

| Concept | AUTOSAR ECUC | Linux / Zephyr Kconfig | Devicetree |
|---|---|---|---|
| Schema | Module definition (ARXML) | `Kconfig` files: symbols, types, ranges, `depends on` | Bindings (YAML) |
| Values | ECU Configuration Values | `.config` / `prj.conf` | `.dts` / overlays |
| Grouping | Containers with multiplicity | Menus, choices | Nodes |
| Output | Generated `_Cfg.h`, `_PBcfg.c` | `autoconf.h` | Generated macros (Zephyr), blob (Linux) |
| Vendor extension | VSMD refines StMD | Out-of-tree Kconfig | Vendor bindings |

Kconfig is the closest relative: a typed, dependent schema and a flat value file. ECUC
adds instances (containers with multiplicity), references between modules and binding
times.

**Related**
- Topic: [ECU configuration](../../06_ECU-Configuration/README.md)
- [01 Methodology steps](01_methodology_steps.md) · [02 ARXML and the meta-model](02_arxml_and_meta_model.md)
- General: [Configuration classes](../../05_BSW-General/01_learning/08_config_classes_precompile_link_postbuild.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
