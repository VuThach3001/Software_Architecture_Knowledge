---
id: ar-methodology-and-templates-n-02-arxml-and-meta-model
title: ARXML and the meta-model
kind: concept
packages: [NeoConf, NeoCanStack]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "2.2, 2.3, 3, 4.2, 4.3, 4.3.1, 7.1.1" }
    - { release: R19-11, document: TPS_XMLSchemaProductionRules, section: "3.6, 3.8, 3.9, 3.10, 4.2.3" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.2" }
    - { release: R19-11, document: TR_ClassicPlatformReleaseOverview, section: "1.3.5, 1.3.6" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml" }
    - { package: NeoConf, path: "NeoConf/NeoCanStack/CanIf/canif_ecucvalues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: ARXML and the meta-model

### Cue Column
- What lives on M0, M1, M2 and M3, and on which level is an ARXML file?
- How does a UML class name become an XML tag name?
- How does one ARXML element point at another, and why must short names be unique?
- Why may one model be spread over many files, and what merges them?
- What does the namespace `http://autosar.org/schema/r4.0` tell you, and what does it not?
- Why are almost all ARXML elements optional in the schema?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    M3["M3: UML + AUTOSAR template profile"] -->|"instance of"| M2["M2: AUTOSAR meta-model (classes: SwComponentType, EcucModuleDef, ...)"]
    M2 -->|"XML schema production rules"| XSD["AUTOSAR_xxxxx.xsd"]
    M2 -->|"instance of"| M1["M1: your model, e.g. component Wiper, CanIf values"]
    XSD -.->|"validates"| ARXML["ARXML files"]
    M1 -->|"serialised as"| ARXML
    M1 -->|"instantiated in a vehicle"| M0["M0: the running ECU"]
    classDef meta fill:#e0e0e0,stroke:#666
    classDef model fill:#cfe8ff,stroke:#4a7db5
    class M3,M2,XSD meta
    class M1,ARXML,M0 model
```
*Every ARXML file is an M1 model; the schema that checks it is generated from the M2 meta-model, never written by hand.*

**Meta levels.** AUTOSAR templates are defined in a stack of meta levels
(TPS_GenericStructureTemplate 2.2). **M2**, the *meta-model*, is the vocabulary: it says
that there is such a thing as a software component type and that it aggregates ports.
**M1** holds the *models* that developers write with this vocabulary — a component
called "wiper" with a set of ports, or the CanIf configuration of one ECU. **M0** is the
real thing: an ECU running the software built from that model. **M3** is UML plus an
AUTOSAR-specific UML profile in which M2 itself is drawn (above it sits OMG's MOF). An
M1 model "instantiates" M2; turning it into XML, C or a PDF is a "transformation".
Keep the levels apart and many confusions disappear: an `EcucModuleDef` is an M2 class,
*the* CanIf parameter definition is an M1 instance of it.

**From UML to schema.** The meta-model is published as a UML model
(`AUTOSAR_MMOD_MetaModel`) and the XML schema (`AUTOSAR_MMOD_XMLSchema`) is generated
from it by fixed production rules (TPS_XMLSchemaProductionRules). Four rules explain
most of what you see in an ARXML file:

| Rule | Section | Effect |
|---|---|---|
| XML names | 3.6 | UML names are split into tokens at capitals and digits, upper-cased and joined with hyphens: `shortName` → `SHORT-NAME`, `EcucModuleDef` → `ECUC-MODULE-DEF` |
| Linking | 3.8, 4.2.3 | A reference between classes becomes an element ending in `-REF` (or `-TREF` for type references) whose text is the target's path; a `DEST` attribute names the target's class |
| Incomplete data | 3.9 | By default every element is optional, so half-finished descriptions can be exchanged; completeness is checked by tools and constraints, not by the schema |
| Version | 3.10 | The namespace carries only `r<major>.<minor>`; release 4.x and all Ryy-mm releases use `http://autosar.org/schema/r4.0` |

Because the namespace stayed at `r4.0`, the actual release is visible only in the
schema file name: release-named files such as `AUTOSAR_4-2-2.xsd` up to R4.3.0, then numbered schemas such as
`AUTOSAR_00048.xsd` for R19-11 (Release Overview 1.3.5–1.3.6, and [note 07](07_release_history_4_0_to_r25.md)).

**Top-level structure.** Every ARXML file has the same skeleton (GST 3, 4.2): an
`AUTOSAR` root, a tree of `AR-PACKAGE`s and, inside each package, `ELEMENTS` — the
*ARElements* such as component types, interfaces, systems, module definitions or value
collections.

**Names and references.** Most elements are *Identifiable*: they carry a `SHORT-NAME`
that must be unique inside its namespace, usually the enclosing package or element
(GST 4.3, 4.3.1). The absolute path of short names — `/Pkg/Sub/Element` — is the
element's identity, and every reference uses that path. Renaming a package therefore
breaks every reference into it; no file-name or position-based link exists.

```xml
<AR-PACKAGE><SHORT-NAME>Demo</SHORT-NAME>
  <ELEMENTS>
    <ECUC-MODULE-CONFIGURATION-VALUES><SHORT-NAME>CanIf</SHORT-NAME>
      <DEFINITION-REF DEST="ECUC-MODULE-DEF">/Vendor/EcucModuleDefs/CanIf</DEFINITION-REF>
    </ECUC-MODULE-CONFIGURATION-VALUES>
  </ELEMENTS>
</AR-PACKAGE>
```
*Self-written sketch: a values element in package `/Demo` refers by path to its definition in another package (and, typically, another file).*

**Splitting and merging.** Where the meta-model marks a relation `atpSplitable`, its
content may be distributed over several files (GST 2.3, TPS_GST_00027). Tools read all
files of a description and merge them virtually into one model (TPS_ECUConfiguration
2.2). This is how a definition in a supplier file, values in a project file and a
generated fragment can form one ECU configuration.

**Variation points.** Relations marked `atpVariation` may carry conditions, so one
*variant-rich* M1 model can describe several products until the variants are bound
(GST 7.1.1); see [variants in configuration](../../06_ECU-Configuration/01_learning/04_variants_in_configuration.md).

> [!TIP]
> When an ARXML tag puzzles you, undo the name rule: `SW-COMPONENT-PROTOTYPE` is the
> class `SwComponentPrototype`; search the template documents for that name.

#### 2. In the Reference Package
Outside its `_`-prefixed build folders the reference package holds 1,203 `.arxml` files;
1,201 are AUTOSAR files that declare a schema, all in the `r4.0` namespace, but with 19
different schema file names (the other two are older MSR-format files with the same
extension). The most common are `AUTOSAR_4-2-2.xsd` (561 files), `AUTOSAR_00047.xsd`
(154), `AUTOSAR_00048.xsd` (141), `AUTOSAR_4-0-2.xsd` (114) and `AUTOSAR_00051.xsd` (71). The
build tools read them together, which works because one namespace covers all of them.

References follow the path rule: the project file `NeoConf/NeoCanStack/CanIf/canif_ecucvalues.arxml`
points with `DEFINITION-REF` into the package `/AUTOSAR_CanIf/EcucModuleDefs/CanIf` of the
module's own `CanIf_EcucParamdef_confrules.arxml`. Which ARXML kinds exist and who reads
them is the subject of
[ARXML kinds in the package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/01_arxml_kinds_in_the_package.md).

#### 4. Elsewhere

| Format | Owner | Describes | Model behind it |
|---|---|---|---|
| ARXML | AUTOSAR | Components, systems, BSW, configuration | Published UML meta-model, generated XSD |
| FIBEX | ASAM | Bus communication (frames, signals) | XML schema; the System Template harmonised with it |
| DBC / LDF | Vector / LIN consortium | CAN / LIN communication matrix | Text formats, no public meta-model (to verify for DBC) |
| A2L (ASAP2) | ASAM | Measurement and calibration objects | Text format with its own grammar |
| EMF / Ecore models | Eclipse | Any domain | Ecore meta-model; many ARXML tools are built on EMF (to verify) |

The levels follow OMG's meta-object hierarchy, with one difference GST 2.2 points out:
AUTOSAR draws five levels instead of OMG's classic four, because MOF sits above the
UML-plus-profile level M3. What AUTOSAR adds is a domain profile and a fixed, versioned
serialisation.

**Related**
- [01 Methodology steps](01_methodology_steps.md) · [06 ECU configuration template](06_ecu_configuration_template.md) ·
  [07 Release history](07_release_history_4_0_to_r25.md)
- Specific: [Description formats](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
