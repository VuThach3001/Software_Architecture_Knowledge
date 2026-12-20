---
id: ecu-configuration-process-n-01-parameter-definitions-and-rules
title: Parameter definitions and rules
kind: concept
packages: [Mem, NeoComServices, NeoTOOLCONF]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.2, 2.3.2, 2.3.4.3, 2.3.9, 4.1" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "7.2" }
  code:
    - { package: Mem, path: "Mem/NvM/NvM_EcucParamDef_confrules.arxml" }
    - { package: Mem, path: "Mem/NvM/NvM_EcucParamDef.policy" }
    - { package: NeoComServices, path: "NeoComServices/ComM/ComM_EcucParamDef_confrules.arxml" }
    - { package: NeoComServices, path: "NeoComServices/Com" }
status: reviewed
---

# Cornell Notes

## Topic: Parameter definitions and rules

### Cue Column
- What does a parameter definition fix, and what does it leave to the project?
- Where does each module of the reference package keep its definition, and what is it called?
- What makes a definition "vendor-specific", and how does it point back to the standard?
- Which configuration class do the NvM parameters have, and what does that mean for the build?
- AUTOSAR offers validation conditions inside the definition. Where do the reference package's rules live instead?
- What are the `.policy` files and the older `*_confrules.xml` files for?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    ST["Standardized module definition<br/>AUTOSAR, per SWS"] -->|"refined by"| VS["Vendor-specific module definition<br/>shipped with the module"]
    VS --> EDIT["Configuration editor<br/>shows only defined parameters"]
    VS --> VAL["Values of the project"]
    RULES["Rules<br/>multiplicity, range, class, checks"] -.-> VAL
```
*A definition is the schema of a module's configuration; the values are filled in per project and checked against it.*

AUTOSAR separates **what can be configured** from **what is configured**. The parameter
definition (`EcucModuleDef`) says which containers, parameters and references a module
has, their types, ranges, defaults and multiplicities; the configuration values
(`EcucModuleConfigurationValues`) hold one project's choices (TPS_ECUConfiguration 2.2).
Each parameter and reference also carries a **configuration class** per configuration
variant — pre-compile, link or post-build — that tells when its value may still change
(2.3.4.3). A supplier never ships the standardized definition as is: it ships a
**vendor-specific** module definition (category `VENDOR_SPECIFIC_MODULE_DEFINITION`) that
keeps the standard elements it supports, may drop optional ones, adds its own, and points to
the standardized one with `refinedModuleDef` (2.3.2, 4.1). The module's BSW description
links its implementation to that definition (TPS_BSWModuleDescriptionTemplate 7.2).
Beyond structure, the standard allows **validation conditions** — formulas over queries
into the configuration that must evaluate to true (2.3.9). The general picture is in
[Parameter definition and values](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md),
[Containers, references, multiplicity](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/02_containers_references_multiplicity.md)
and [Vendor-specific module definitions](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/03_vendor_specific_module_definitions.md).

#### 2. In the Reference Package

```mermaid
flowchart TB
    subgraph MOD["Module folder, e.g. Mem/NvM"]
        direction LR
        DEF["NvM_EcucParamDef_confrules.arxml<br/>structure, types, classes"]
        POL["NvM_EcucParamDef.policy<br/>editor grouping"]
        CHK["Validator code<br/>Java class or .chk rules"]
    end
    DEF --> TOOL["Configuration tool loads<br/>the definitions"]
    POL --> TOOL
    TOOL --> VAL["Project values in NeoConf/…"]
    CHK -->|"Validate action"| VAL
```
*Each module brings three kinds of rule: the definition (structure), an optional policy (presentation) and validator code (consistency).*

##### The definition files
Every BSW module folder holds one definition named
`<Module>_EcucParamDef_confrules.arxml` — 187 files with exactly this spelling, next to the C
sources (for example `Mem/NvM`, `NeoComServices/ComM`, `NeoCanStack/CanNm`). A few modules use a
slightly different spelling (`CanIf_EcucParamdef_confrules.arxml`) or ship a template
from which the definition is produced (`Can_EcucParamDef.arxml_tpl`). Other spellings add
171 more — a few BSW modules, but mostly application-side packages in lower case
(`<package>_<item>_ecucparamdef_confrules.arxml`, 125 of them in `NeoDELib`) — so the workspace
holds 358 definition files in all. Of the 187 BSW
files, 179 declare their module as vendor-specific (181 module definitions: one file,
`neo_BswLibAdapt`, defines three); 71 carry an explicit reference to the standardized
definition they refine. Each element has an **origin** tag: either the AUTOSAR standard, or
the supplier's own mark with the module version and date in which the element was added —
a quick way to tell a standard parameter from an extension.

| | NvM | ComM |
|---|---:|---:|
| Lines | 6,152 | 2,038 |
| Containers (+ choice) | 18 (+1) | 8 |
| Boolean / integer / enum | 73 / 44 / 9 | 21 / 4 / 5 |
| Function-name / string / float | 32 / 9 / 1 | 0 / 1 / 6 |
| References (symbolic-name / plain) | 22 / 0 | 0 / 10 |
| Supported variant | pre-compile | pre-compile |

*Counts of definition elements, own tally of the two files.*

In NvM, 111 short names start with the vendor prefix `NvMRb…`: switches the standard
does not have, such as the one that lets the NvM forwarder turn software-component needs
into blocks ([note 05](05_forwarding_values_between_modules.md)). All 355
configuration-class entries in the NvM definition say **pre-compile**: every NvM value
ends up in generated C that is compiled with the module. ComM's definition also lists
classes for a post-build variant (6 post-build and 2 link-time entries) although it declares
only pre-compile as supported; its generator still writes a `ComM_PBcfg.c`
([note 08](08_generated_configuration_code_and_reports.md)): constant tables of channels,
users and partial-network clusters and a root `ComM_Config` structure, the last one placed
in a post-build data section.

##### Where the rules are
No definition file in the workspace uses AUTOSAR's validation conditions (no
`ECUC-VALIDATION-COND` element in any of the 358). The rules beyond structure are
**code**, run as `Validate` actions of the configuration process
([note 04](04_action_phases_register_to_generate.md)):

- **Java validators**, for example `NeoComServices/ComM/comm/ComMValidator.java` or
  `Mem/NvM/nvm/validateSw/NvMValidateSw.java`;
- **Check rules** of the openArchitectureWare toolkit, 127 `.chk` files: `NeoComServices/Com`
  has one per container kind (signals, I-PDUs, I-PDU groups, gateway mappings), each rule
  naming a context, a condition and an error message, run for every post-build variant;
- **Perl checks** in the older core configuration scripts.

So "confrules" in the file name means *configuration rules* in the broad sense; the
definition supplies the static ones (type, range, multiplicity, class), the validators
the cross-parameter and cross-module ones.

##### Two companions
- **Policies.** 48 modules ship a policy file (43 named `<Module>_EcucParamDef.policy`, the
  rest with lower-case or slightly different names), a small text file that
  groups parameters for the editor ("general features", "queue sizes", "notifications" in
  NvM; mandatory versus optional partial-networking parameters in CanNm). It changes
  presentation, not validity (own reading).
- **Legacy rule files.** 65 `*_confrules.xml` files in an older MSR format describe the
  configuration of application-software packages; they predate the ARXML definitions. In
  this run the Perl core log `_neolog/bsw/ConfProcessLog.txt` shows only three of them being
  read, all by the device-encapsulation library's scripts (`NeoDELib_StdSens`, `NeoDELib_ElecActr`,
  `NeoDELib_StdActr`).

#### 3. Worked Example
**Reading one parameter.** In `NvM_EcucParamDef_confrules.arxml`, the block length
parameter of a block descriptor is an integer with lower multiplicity 0 and upper 1, a
range, an origin tag of the standard and a value configuration class "pre-compile" for
the pre-compile variant. From this alone you can predict four things before opening any
values file: the editor offers it once per block, may leave it empty, rejects values outside
the range, and a change to it requires regenerating and recompiling NvM's configuration
code. Whether an empty value is acceptable is decided later, by code: another module's
forwarder may fill it — ComM's forwarder writes the length of ComM's NvM block when ComM
references one ([note 05](05_forwarding_values_between_modules.md)) — and the NvM code
generator (`Mem/NvM/nvm/codegen/NvMBlock.java`) reports a block that still has no length
as an error (`NVM_BLK_VERIFY_NVBLOCKLENGTH_MISSING`, text in `NvM_Errors.ftl`). The range in
the definition is 1 to 65,407 bytes.

#### 4. Elsewhere
| Rule kind | AUTOSAR mechanism | Reference package | Open alternative |
|---|---|---|---|
| Structure, type, range | Parameter definition (2.3) | `*_EcucParamDef_confrules.arxml` | JSON Schema, Kconfig |
| When a value may change | Configuration class (2.3.4.3) | per element, mostly pre-compile | build-time vs run-time tables |
| Cross-parameter checks | Validation condition (2.3.9) | Java validators, `.chk`, Perl | Python checks, Kconfig `depends on` |
| Presentation | (not standardized) | `.policy` files | UI hints in the schema |

**Related**
- General: [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md)
- Next: [Project values per module](02_project_values_per_module.md) · [Build action manifests](03_build_action_manifests.md)
- [Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md) — where this process sits in the whole build

### Summary Section
<!-- Written by me, from memory, after practising. -->
