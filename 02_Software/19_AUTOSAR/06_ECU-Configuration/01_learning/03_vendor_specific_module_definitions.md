---
id: ar-ecu-configuration-n-03-vendor-specific-module-definitions
title: Vendor-specific module definitions
kind: concept
packages: [NeoCanStack]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3.1, 2.3.2, 2.3.4.3.1, 4.1, 4.4" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "7.2" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EcucParamdef.policy" }
status: reviewed
---

# Cornell Notes

## Topic: Vendor-specific module definitions

### Cue Column
- Why does every module implementation ship its own module definition?
- How does a vendor definition point back to the standardized one?
- What may a vendor change — and what may it never change?
- Why must unsupported standard parameters stay in the vendor definition?
- How are vendor additions marked?
- What does a module without any standardized counterpart look like?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    STMD["StMD /AUTOSAR/EcucDefs/CanIf (category STANDARDIZED)"]
    VSMD["VSMD /Vendor/.../CanIf (category VENDOR_SPECIFIC)"]
    BSWMD["BSW module description (BswImplementation)"]
    VAL["CanIf values"]
    VSMD -->|"refinedModuleDef"| STMD
    BSWMD -->|"vendorSpecificModuleDef"| VSMD
    VAL -->|"DEFINITION-REF"| VSMD
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef ecu fill:#d9f2d9,stroke:#4f8f4f
    classDef app fill:#cfe8ff,stroke:#4a7db5
    class STMD,VSMD gen
    class BSWMD ecu
    class VAL app
```
*The vendor definition refines the standard one, is named by the implementation's description, and is what the values point to.*

**Two kinds of module definition** (TPS_ECUConfiguration 2.3.2). AUTOSAR publishes one
**standardized module definition (StMD)** per module, in the package `/AUTOSAR/EcucDefs/`
(TPS_ECUC_02130). A real implementation never supports exactly that: some optional
features are missing, some ranges are narrower, and the vendor needs extra settings. So
each implementation ships a **vendor-specific module definition (VSMD)**. The
`category` tells them apart — `STANDARDIZED_MODULE_DEFINITION` or
`VENDOR_SPECIFIC_MODULE_DEFINITION`, and nothing else (TPS_ECUC_06043, constr_3022).
The VSMD points to the StMD it refines with `refinedModuleDef`; that reference is
mandatory whenever a standard module is refined (TPS_ECUC_02095, 06076). The
implementation's BSW module description names the VSMD it was built for (BSWMD
template 7.2, see [methodology note 05](../../02_Methodology-and-Templates/01_learning/05_bsw_module_description_template.md)).

**Refinement rules** (4.1). Deriving a VSMD is constrained so that any configuration
valid for the VSMD is also meaningful for the StMD:

| Aspect | Rule | Spec item |
|---|---|---|
| Module name | Same short name as the StMD | TPS_ECUC_06001 |
| Package | Must differ from `/AUTOSAR/EcucDefs/` | TPS_ECUC_06003 |
| Standard elements | All kept, never omitted — even when set to `0..0` | TPS_ECUC_06007 |
| Short names | Kept exactly; the short name identifies the element | TPS_ECUC_01034 |
| Multiplicity | Lower may rise, upper may fall: never wider than the StMD | TPS_ECUC_06008 |
| min / max | May only narrow | TPS_ECUC_01007 |
| Default value | May change or be added | TPS_ECUC_01006 |
| Origin | Unchanged for standard elements; vendor name for added ones | TPS_ECUC_01005, 01015 |
| Configuration variants | Restricted to those really supported (a subset) | TPS_ECUC_06049 |
| Additions | New containers, parameters, references, choices, enumeration literals (local scope only) | TPS_ECUC_01011, 01013, 01014, 02084 |
| Missing classes | Configuration classes the StMD leaves open must be filled in | TPS_ECUC_08005, 08036 |

Why keep unsupported elements at `0..0` rather than delete them? Because tools and the
values refer to them by their standard path: keeping the element shows explicitly that
the implementation knows the feature and does not offer it, and a value set for it can
be detected and ignored (TPS_ECUC_06009).

**Which paths point where.** A module's values name the VSMD in their `DEFINITION-REF`,
and a configuration tool works only on module configurations whose definition equals
the `vendorSpecificModuleDef` of its BSW implementation (TPS_ECUC_06042, 4.4). That is
how two CAN drivers from different vendors can be configured side by side, each by its
own tool. *Across* modules the standard path is kept: a VSMD reference definition whose
StMD counterpart exists still names the destination as `/AUTOSAR/EcucDefs/...`
(TPS_ECUC_06015), so a CanIf from one vendor can reference a Can driver from another.

**Modules without a standard.** Complex drivers, libraries and vendor helper modules
have no StMD at all. Their definition is entirely vendor-defined, with no
`refinedModuleDef`; for a complex driver even the configuration classes and variants are
the implementer's choice (TPS_ECUC_02139, 02144).

> [!NOTE]
> The VSMD is part of the *delivery* of a module, not of the project. Upgrading a
> module version can change its VSMD — and then existing values may suddenly be
> invalid. Diffing the old and new VSMD is a quick upgrade impact check.

#### 2. In the Reference Package
None of the 371 module definitions is a standardized one: 217 are categorised as vendor
specific, the other 154 carry no category. 94 refine a standardized module with
`refinedModuleDef`, 270 are pure vendor modules with neither a refinement nor a single
`AUTOSAR_ECUC` element (complex drivers, libraries, helpers), and 7 use some standard
elements without naming a refined module. 566 elements are kept with an upper
multiplicity of 0, 432 of them with the standard origin. Element origins: about 5,400
`AUTOSAR_ECUC` against roughly 24,100 with the vendor's tag (name, version and date);
a few hundred carry the tags of the RTE and OS suppliers.

CanIf's definition (`NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml`) lives in its own
`AUTOSAR_CanIf/EcucModuleDefs` package, refines `/AUTOSAR/EcucDefs/CanIf`, keeps the
time-triggered containers at `0..0`, and adds a vendor container for multicore
operation. Next to it, `CanIf_EcucParamdef.policy` groups CanIf's parameters into
supported standard, vendor-specific and unsupported standard ones for the
configuration tool — how such rule files are applied is covered in
[Parameter definitions and rules](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/01_parameter_definitions_and_rules.md).

#### 3. Worked Example
A made-up module `Xyz` has a standard parameter `XyzMaxChannels` with range 1..255 and
multiplicity 1..1. Vendor V supports at most 16 channels and needs one extra switch. In
the VSMD the parameter keeps its short name and its `AUTOSAR_ECUC` origin, but `max`
drops to 16; the new switch carries V's own origin. Self-written, shortened:

```xml
<ECUC-INTEGER-PARAM-DEF>
  <SHORT-NAME>XyzMaxChannels</SHORT-NAME>
  <ORIGIN>AUTOSAR_ECUC</ORIGIN>            <!-- unchanged -->
  <MAX>16</MAX>                            <!-- StMD: 255, may only narrow -->
  <MIN>1</MIN>
</ECUC-INTEGER-PARAM-DEF>
<ECUC-BOOLEAN-PARAM-DEF>
  <SHORT-NAME>XyzVendorFastPath</SHORT-NAME>
  <ORIGIN>VendorV:1.2.0</ORIGIN>           <!-- vendor addition -->
</ECUC-BOOLEAN-PARAM-DEF>
```

A configuration with 20 channels is valid against the StMD but rejected by V's tool — the
error message names the VSMD limit, not the standard one.

#### 4. Elsewhere

| Situation | AUTOSAR | Elsewhere |
|---|---|---|
| Standard schema, vendor extensions | StMD refined by VSMD | Devicetree: generic binding plus vendor-prefixed properties (`vendor,prop`) |
| Narrowing a standard | Multiplicity and range may only narrow | XML Schema restriction (`xs:restriction`) |
| Marking ownership | `origin` per element | YANG: `deviation` statements for unsupported parts of a standard model |
| Mixing vendors | Cross-module references keep standard destination paths | Devicetree: `compatible` lists let one node match several drivers |

**Related**
- [01 Parameter definitions and values](01_parameter_definition_and_values.md) ·
  [02 Containers, references and multiplicity](02_containers_references_multiplicity.md)
- General: [BSW module description template](../../02_Methodology-and-Templates/01_learning/05_bsw_module_description_template.md)
- Specific: [Templates and module metadata](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/07_templates_and_module_metadata.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
