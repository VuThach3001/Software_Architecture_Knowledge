---
id: ar-ecu-configuration-n-01-parameter-definition-and-values
title: Parameter definitions and parameter values
kind: concept
packages: [NeoCanStack, NeoConf]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3.4.2, 2.3.4.3.1, 2.3.4.3.2, 2.3.5, 2.3.5.1, 2.3.5.2, 2.3.5.3, 2.3.5.4, 2.3.5.5, 2.3.5.6, 2.3.5.7, 2.3.5.9, 2.3.7, 2.3.9, 2.4.4, 2.4.4.1, 2.4.4.2, 2.4.5.2" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.2.7.2" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoCanStack/CanIf/canif_ecucvalues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Parameter definitions and parameter values

### Cue Column
- Which parameter types can a module definition declare, and which value element stores each?
- Why are booleans and integers stored differently from enumerations and strings?
- What do `origin`, `scope` and the configuration classes say about a parameter?
- What is a symbolic name value, and how does it turn into a C identifier?
- What is a derived parameter, and what is a validation condition?
- How does a value find "its" definition?

### Notes Section

#### 1. Essence

![From standardized definition to generated code, step by step](assets/01_parameter_definition_and_values-definition-to-code.svg)
*Six steps from AUTOSAR's definition to the generated header: the definition is refined once, then read by every tool along the way.*

**Two halves again.** A *parameter definition* (`EcucParameterDef`, M2 class; one M1
instance per parameter in a module definition) says what may be set; a *parameter value*
(`EcucParameterValue`) holds what is set, and names its definition by path in
`DEFINITION-REF` (TPS_ECUConfiguration 2.3.5, 2.4.4). The value must conform to that
definition — type, range, number of instances — and is otherwise free.

**Parameter types** (2.3.5). Every definition is one of a small set of types, and the
type decides which value element stores it:

| Definition | Holds | Typical attributes | Stored as |
|---|---|---|---|
| `EcucBooleanParamDef` (2.3.5.1) | true / false | default | `ECUC-NUMERICAL-PARAM-VALUE` |
| `EcucIntegerParamDef` (2.3.5.2) | whole number | min, max, default | numerical |
| `EcucFloatParamDef` (2.3.5.3) | real number, e.g. a period in seconds | min, max, default | numerical |
| `EcucStringParamDef`, multi-line string (2.3.5.4) | free text | length, regular expression | `ECUC-TEXTUAL-PARAM-VALUE` |
| `EcucLinkerSymbolDef` (2.3.5.5) | a C symbol resolved by the linker | C-identifier rules | textual |
| `EcucFunctionNameDef` (2.3.5.6) | name of a C function, e.g. a callback | C-identifier rules | textual |
| `EcucEnumerationParamDef` (2.3.5.7) | one literal from a list | literals, default | textual |
| `EcucAddInfoParamDef` (2.3.5.9) | formatted documentation | — | add-info value |

The split between *numerical* and *textual* values is not cosmetic: only
`EcucNumericalParamValue.value` is marked `atpVariation`, so only booleans, integers and
floats can carry different values in different variants. For enumerations and strings
the value itself cannot vary; instead several alternative textual value elements are
written, each existing only in its variant (2.4.4.1, 2.4.4.2).

```mermaid
flowchart LR
    PD["EcucParameterDef"] --> NUM["Boolean, Integer, Float"]
    PD --> TXT["String, LinkerSymbol, FunctionName, Enumeration"]
    PD --> ADD["AddInfo"]
    NUM --> NV["EcucNumericalParamValue (variant-capable)"]
    TXT --> TV["EcucTextualParamValue (no variation)"]
    ADD --> AV["EcucAddInfoParamValue"]
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef app fill:#cfe8ff,stroke:#4a7db5
    class PD,NUM,TXT,ADD gen
    class NV,TV,AV app
```
*Definition types on the left, the value element each one is written to on the right.*

**Attributes every parameter shares** (2.3.4.2, 2.3.4.3):

- **Multiplicity** — `lowerMultiplicity`, `upperMultiplicity` (or "infinite"): 0..1
  makes a parameter optional, 1..1 mandatory. See [note 02](02_containers_references_multiplicity.md).
- **Origin** — who defined it: `AUTOSAR_ECUC` for standard parameters, a vendor tag
  with version otherwise (2.3.4.3.1).
- **Scope** — `local` (only this module uses it) or `ECU` (other modules may depend on
  it) (2.3.4.2).
- **Configuration classes** — for each configuration variant the module supports
  (`VariantPreCompile`, `VariantLinkTime`, `VariantPostBuild`), the latest time at which
  the *value* and the *number of instances* may change: `PreCompile`, `Link`,
  `PostBuild`, or `PublishedInformation` for facts fixed even before compilation
  (2.3.4.3.2). Which variant a project uses is chosen once per module, in its values. The
  general idea is in [configuration classes](../../05_BSW-General/01_learning/08_config_classes_precompile_link_postbuild.md);
  here it is just data attached to each parameter.
- **`symbolicNameValue`** — the parameter is a handle id whose *name* matters to other
  modules (below). **`withAuto`** — the tool may compute the value automatically.

**Symbolic names** (2.4.5.2). Many parameters are ids — a PDU handle, a channel
number. Other modules must not hard-code the number; they refer to the container that
owns it. The generator of the owning module then publishes a C symbol named after the
container's short name with the assigned number (TPS_ECUC_03037), and assigned values
must be written back into the values file (TPS_ECUC_02107). This is where
`#define`s such as `ComConf_ComIPdu_<name>` come from: SWS BSW General names them
`<Module>NeoConf_<container definition>_<short name>` (SWS_BSW_00200, 7.2.7.2).

**Derived parameters and validation** (2.3.7, 2.3.9). A definition can say how a value
is *calculated* from other values or from other templates — a derived parameter with a
calculation formula, so the editor fills it in rather than the user. And any definition
element may carry **validation conditions**: formulas over other values that must
evaluate to true for the configuration to be valid.

> [!TIP]
> A value tells you little on its own. Open its `DEFINITION-REF` path in the module's
> definition file to see type, range, default, origin and configuration class.

#### 2. In the Reference Package
The 371 module definitions (all vendor-delivered) declare 3,081 enumeration, 2,785
integer, 2,565 boolean, 2,462 string, 389 float, 239 function-name and 25 linker-symbol
parameters (plus 255 add-info and 12 multi-line strings). Their configuration-class
entries are mostly `PRE-COMPILE` (25,527), then `POST-BUILD` (3,073), `LINK` (1,721) and
`PUBLISHED-INFORMATION` (1,632); 925 elements allow automatic values and 190 are
symbolic-name values.

On the value side, textual values (about 123,000) far outnumber numerical ones (about
30,000). CanIf's definition `NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml` mixes 159
`AUTOSAR_ECUC` elements with 39 vendor-tagged ones; the project file
`NeoConf/NeoCanStack/CanIf/canif_ecucvalues.arxml` sets a single boolean in `CanIfPublicCfg` and
selects `VARIANT-PRE-COMPILE`. How the remaining CanIf values are produced is the topic of
[Project values per module](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/02_project_values_per_module.md).

#### 4. Elsewhere

| Concept | AUTOSAR ECUC | Kconfig (Linux, Zephyr) | Devicetree bindings |
|---|---|---|---|
| Types | Boolean, integer, float, string, enum, function / linker symbol | `bool`, `tristate`, `int`, `hex`, `string` | Typed properties (`int`, `string`, `phandle`, arrays) |
| Range, default | `min`, `max`, `defaultValue` | `range`, `default` | `enum`, `default` in the binding (to verify) |
| Cross-checks | Validation conditions, derived parameters | `depends on`, `select`, `imply` | Schema checks by `dtschema` |
| Binding time | Per parameter and variant | Build time only | Build time (Zephyr) or boot time (Linux) |

**Related**
- [02 Containers, references and multiplicity](02_containers_references_multiplicity.md) ·
  [03 Vendor-specific module definitions](03_vendor_specific_module_definitions.md) ·
  [04 Variants in configuration](04_variants_in_configuration.md)
- General: [ECU configuration template](../../02_Methodology-and-Templates/01_learning/06_ecu_configuration_template.md)
- Specific: [Parameter definitions and rules](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/01_parameter_definitions_and_rules.md) ·
  [Typed accessors](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/07_typed_accessors.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
