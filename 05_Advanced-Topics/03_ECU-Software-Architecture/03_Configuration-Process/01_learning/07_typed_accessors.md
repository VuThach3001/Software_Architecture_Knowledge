---
id: ecu-configuration-process-n-07-typed-accessors
title: Typed accessors
kind: concept
packages: [generator_classes_and_accessors, Mem]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.2, 2.4.7, 4.4" }
  code:
    - { package: generator_classes_and_accessors, path: ".accessors/ecucvalues" }
    - { package: generator_classes_and_accessors, path: ".accessors/ecucvalues/NvM.java" }
    - { package: Mem, path: "Mem/NvM/nvm/forward/NvMForwardServiceNeeds.java" }
status: reviewed
---

# Cornell Notes

## Topic: Typed accessors

### Cue Column
- What are the two ways a tool can know the structure of a module's configuration, according to TPS_ECUConfiguration?
- What is a typed accessor, and what does it buy a generator writer?
- How are the accessor classes of the reference package organised (root, module, container, parameter)?
- What three kinds of method exist per parameter?
- What do the product view, the product-line view and the post-build variant view show?
- Why do some generators still look values up by name strings?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    DEF["Parameter definitions<br/>(one per module)"] -->|"generate once"| ACC["Typed accessor classes<br/>one per module and container"]
    VAL["Merged configuration values"] --> RT["Model at run time"]
    ACC --> GEN["Generator code<br/>compile-time checked names and types"]
    RT --> ACC
    RT -->|"by name strings"| GENS["Generic access<br/>checked only at run time"]
```
*Two ways to read the same model: through classes generated from the definitions, or generically by definition names.*

A configuration tool can learn the structure of the configuration in two ways: interpret the
parameter definition files at run time, or have the structure **built in**. The first adapts
immediately to a changed definition; the second gives better user support
(TPS_ECUConfiguration 2.2, footnote to the editor approaches). For code that *reads*
configuration — generators, validators, forwarders — the same choice exists. **Generic
access** asks for "the container named `NvMCommon`, then the parameter named
`NvMDevErrorDetect`": flexible, but a typo or a wrong type is found only when the code runs.
**Typed accessors** are classes generated from the definitions: one class per module and
container, one method per parameter, returning a value of the right type. A misspelt name or
a wrong type is then a compile error. Whatever the access method, the input is the whole value
collection, however many files it came from (4.4, TPS_ECUC_06040), and variant handling
decides which elements are visible in a given variant (2.4.7).

#### 2. In the Reference Package
`.accessors/ecucvalues` holds **218 Java source files** (about 659,000 lines): 217, one per
module definition — `NvM.java`, `ComM.java`, `Os.java`, `neo_OsShell.java`, … — and the root
class `EcucValues.java`. All 218 carry the same time stamp, 13:14 on the day of the run: just
after the schedule converter (13:13) and before the configuration process starts, so they are
regenerated from the parameter definitions for each run, in the session of phase 1 before its first action.

```mermaid
flowchart TB
    R["EcucValues<br/>root: get / create per module"] --> M["NvM<br/>module class"]
    M --> C1["NvMCommon<br/>container class"]
    M --> C2["NvMBlockDescriptor<br/>container class"]
    C2 --> P1["integer parameter: block length"]
    C2 --> P2["boolean parameter: CRC use"]
    C2 --> P3["reference: callbacks, target block"]
```
*The accessor classes mirror the definition: module, containers as nested classes, one group of methods per parameter.*

##### The shape of one class
`NvM.java` (291 KB) extends a module base class of the tool's library and nests one static
class per container — 19 in NvM, 3,576 over all 218 files. Every class offers the same views
and navigation (own description, no code copied):

| Element | Methods (pattern) | Returns |
|---|---|---|
| Root `EcucValues` | `get<Module>()`, `create<Module>()` | the module object |
| Module or container | `get<Container>()` / list variant, `getParent()` | nested container objects |
| Parameter | `get<Param>s()` (all), `get<Param>()` (first or none), `create<Param>(value [, variation point])` | typed parameter: boolean, integer, string, enumeration, reference |
| Any element | `getProductView()`, `getProductLineView()`, `getPBSVariantView(name)` | the same element in another view |

The parameter getters return **typed parameter objects** (integer, boolean, string,
enumeration, reference interfaces), not raw values: in `NvM.java` alone, public method
signatures mention the boolean parameter type 438 times, integer 352, reference 183, string 181,
enumeration 54 and float 6 (own count of getters and creators). The `create…` methods are
what forwarders use to add values ([note 05](05_forwarding_values_between_modules.md)), with
an optional variation point when the value applies only in some variants.

##### Three views
- **Product view** (the default): system conditions are resolved, so only elements valid for
  this product are visible.
- **Product-line view**: conditions are not resolved; every element of every variant is
  visible — what a validator needs to check all variants at once.
- **Post-build selectable variant view**: only the elements active in one named post-build
  variant (with an "exclusive" form).

These match the binding times of AUTOSAR variant handling: pre-build conditions are resolved
before generation, post-build selectable variants coexist in the generated data
([Variants in configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/04_variants_in_configuration.md)).

##### Who uses them
828 of the 1,731 Java files in module folders import accessor classes; the most common import
is the root `EcucValues` (418 files). The generators of the description generator module
(`neo_ArxmlGen`), the ADC and port drivers are frequent users of deeper container classes.
Generic access survives next to it: `NvMForwardServiceNeeds.java` takes the root object but
then looks up the NvM module and its common container through a shared memory-stack helper by
**name strings** — convenient for code shared between several memory modules whose classes
differ. Both styles read the same merged model.

#### 3. Worked Example
**Same question, two styles** (self-written, illustrative names):

```java
// generic: names are strings, types are guessed
IContainer common = model.module("NvM").container("NvMCommon");
boolean det = (Boolean) common.param("NvMDevErrorDetct");   // typo: null at run time

// typed: names and types come from generated classes
NvM nvm = values.getNvM().getProductView();
boolean det2 = nvm.getNvMCommon().getNvMDevErrorDetect().getValue();
for (NvM.NvMBlockDescriptor b : nvm.getNvMBlockDescriptors()) {
    long len = b.getNvMNvBlockLength().getValue();   // typo here: compile error
}
```

The typed version cannot misspell a parameter without failing to compile, and the IDE can
list every parameter of a container. Its price: when a definition changes, the accessor
classes and every generator that uses them must be regenerated and recompiled — which is why
the reference package writes the accessors anew before the first action of phase 1. The compiled generators in
`.bin` come from the Java compiler of the workbench ([Generators and templates](06_generators_and_templates.md)).

#### 4. Elsewhere
| | Generic access | Typed accessors |
|---|---|---|
| Errors in names/types | at run time | at compile time |
| Definition changes | picked up at once | regenerate + recompile |
| Code sharing across modules | easy | needs common interfaces |
| Open-toolchain equivalent | `dict` lookups on parsed YAML/ARXML | dataclasses or pydantic models generated from a schema |

**Related**
- [Generators and templates](06_generators_and_templates.md) · [Forwarding values between modules](05_forwarding_values_between_modules.md) · [Parameter definitions and rules](01_parameter_definitions_and_rules.md)
- General: [Parameter definition and values](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md)
- [Workspace folders](../../02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md) — `.accessors` and `.bin`

### Summary Section
<!-- Written by me, from memory, after practising. -->
