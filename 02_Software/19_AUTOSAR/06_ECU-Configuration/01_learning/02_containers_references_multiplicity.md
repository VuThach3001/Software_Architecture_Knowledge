---
id: ar-ecu-configuration-n-02-containers-references-multiplicity
title: Containers, references and multiplicity
kind: concept
packages: [NeoCanStack]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3.3, 2.3.3.1, 2.3.4.2, 2.3.4.3.2, 2.3.6, 2.3.6.1, 2.3.6.2, 2.3.6.3, 2.3.6.4, 2.3.6.5, 2.3.6.6, 2.3.8, 2.4.3, 2.4.3.1, 2.4.5, 4.2, 4.3" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Prot_EcucValues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Containers, references and multiplicity

### Cue Column
- What may a parameter container hold, and how does a choice container differ?
- What do `lowerMultiplicity` and `upperMultiplicity` express, and what is the default?
- When may the *number* of container instances still change after compilation?
- Which six kinds of reference definition exist, and what may each point to?
- Why do references point to containers and never to single parameters?
- How does a reference value look in the values file?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    MD["EcucModuleDef CanIf"] --> C1["Container CanIfInitCfg 1..1"]
    MD --> C2["Container CanIfCtrlDrvCfg 1..*"]
    C1 --> C3["Sub-container CanIfRxPduCfg 0..*"]
    C3 --> P1["Parameter: CAN id, DLC, ..."]
    C3 --> R1["Reference to a hardware receive object"]
    C2 --> C4["Sub-container CanIfCtrlCfg 1..*"]
    C4 --> R2["Reference to a Can controller"]
    CH["Choice container"] -->|"exactly one per instance"| A["Option A 0..1"]
    CH --> B["Option B 0..1"]
    classDef gen fill:#fff3b0,stroke:#a89120
    classDef ecu fill:#d9f2d9,stroke:#4f8f4f
    class MD,C1,C2,C3,C4,CH,A,B gen
    class P1,R1,R2 ecu
```
*A module definition is a tree of containers; parameters and references are the leaves, and every node carries a multiplicity.*

**Containers** (TPS_ECUConfiguration 2.3.3). A configuration is organised as a tree.
A **parameter container** (`EcucParamConfContainerDef`) groups parameters, references
and sub-containers; it is the main structuring element (TPS_ECUC_02007). Containers
usually stand for *things that can occur several times*: one container per CAN
controller, per received PDU, per NvM block. A **choice container**
(`EcucChoiceContainerDef`, 2.3.3.1) offers alternatives: each to-be-chosen container
has multiplicity 0..1, and every instance of the choice contains exactly one of them
(TPS_ECUC_02067, 02012) — for example a routing destination that is either a local
PDU or a gateway PDU.

**Multiplicity** (2.3.4.2). Every container, parameter and reference has
`lowerMultiplicity` and `upperMultiplicity`; `upperMultiplicityInfinite = true` replaces
the upper bound by "any number" (TPS_ECUC_06016). Without a multiplicity the element is
mandatory and occurs exactly once; `lowerMultiplicity = 0` makes it optional
(TPS_ECUC_02009). The base configuration creates the lower bound's number of instances
of every mandatory element and none of the optional ones ([methodology note 06](../../02_Methodology-and-Templates/01_learning/06_ecu_configuration_template.md)).

| Multiplicity | Meaning | Typical use |
|---|---|---|
| `1..1` (default) | Exactly once | General settings container |
| `0..1` | Optional | Feature switched on by its presence |
| `1..*` | At least one | Controllers, channels |
| `0..*` | Any number | Received PDUs, NvM blocks |
| `0..0` | Present in the definition but never used | A vendor disabling a standard feature (see [note 03](03_vendor_specific_module_definitions.md)) |

**When may the count change?** For elements whose upper bound exceeds the lower, a
`multiplicityConfigClass` says per configuration variant when the *number of instances*
is fixed at the latest — pre-compile, link time or post-build (TPS_ECUC_08000; class
details in [note 01](01_parameter_definition_and_values.md)). A post-build multiplicity
means a reflashed data set may contain more or fewer PDUs than the one compiled in, so
the code must iterate over a length from the data rather than over a `#define`.
`postBuildVariantMultiplicity` asks the related question for post-build *variants*
([note 04](04_variants_in_configuration.md)). Some elements also require an explicit
`index` in their values (`requiresIndex`, TPS_ECUC_06072) because their order matters.

**References** (2.3.6). Modules depend on each other's configuration — CanIf must know
which Can controller a channel uses, PduR which Com PDU a route ends in. Six kinds of
reference definition express this:

| Definition | Points to | Example use |
|---|---|---|
| `EcucReferenceDef` (2.3.6.1) | One container of a given definition in the same ECU configuration | CanIf controller → Can controller |
| `EcucChoiceReferenceDef` (2.3.6.2) | A container of one of several definitions | A PDU that may live in Com or in another user |
| `EcucForeignReferenceDef` (2.3.6.3) | An element of another template, by `destinationType` | Frame, ISignal, implementation data type |
| `EcucInstanceReferenceDef` (2.3.6.4) | An element *in the context* of a prototype (instance ref) | A port of one component prototype |
| Symbolic name reference (2.3.6.5) | A container whose short name becomes a symbol | Handle-id users |
| `EcucUriReferenceDef` (2.3.6.6) | Any container definition with a matching destination URI | Extensible "plug-in" relations |

References target **containers**, never single parameters (TPS_ECUC_02038): a container
is the unit with identity, and a parameter is read through the container that holds it.
On the value side, an `ECUC-REFERENCE-VALUE` holds a `VALUE-REF` to the *path of the
target container value*; a reference to a container of the same module must stay inside
the same module configuration (TPS_ECUC_06047, 4.3).

```mermaid
sequenceDiagram
    participant V as CanIf values
    participant C as Can values
    participant G as CanIf generator
    V->>C: VALUE-REF /Pkg/Can/CanConfigSet/Controller_0
    G->>V: read channel container
    G->>C: follow reference, read controller id
    Note over G: emits the controller index into CanIf_Cfg/PBcfg
```
*A reference is resolved by the generator at build time; in C it becomes an index or pointer, never a run-time lookup.*

**Existence dependence** (2.3.8). Containers, parameters and even enumeration literals
can be declared to exist only when other values have a given setting — the definition
of a feature's details may appear only when the feature is switched on. Editors use
this to hide what does not apply, and validators to flag values that should not exist.

#### 2. In the Reference Package
Across its 371 module definitions the package declares 3,632 parameter containers and
83 choice containers; 2,022 elements have an unbounded upper multiplicity. References:
1,010 ordinary, 220 symbolic-name, 176 foreign, 72 choice, 20 instance and 18 URI
references. The values contain about 84,000 container values and 29,000 reference
values.

CanIf's vendor definition (`NeoCanStack/CanIf/CanIf_EcucParamdef_confrules.arxml`) shows the
pattern: `CanIfCtrlDrvCfg 1..*` with `CanIfCtrlCfg 1..*` inside, `CanIfInitCfg 1..1` with
`CanIfRxPduCfg 0..*` and `CanIfTxPduCfg 0..*`, and the time-triggered containers kept at
`0..0`. The helper values in `NeoCanStack/CanIf/CanIf_Prot_EcucValues.arxml` use foreign
references to data types, units and computation methods.

#### 4. Elsewhere

| Need | AUTOSAR ECUC | Devicetree | Kconfig |
|---|---|---|---|
| Repeated objects | Container with multiplicity `0..*` | Child nodes | Not native; fixed symbol lists |
| Cross-module link | Reference / symbolic name reference | `phandle` to another node | `depends on` / `select` between symbols |
| Alternatives | Choice container | `compatible` selects a binding | `choice … endchoice` |
| Link to the system model | Foreign / instance reference | None | None |

**Related**
- [01 Parameter definitions and values](01_parameter_definition_and_values.md) ·
  [03 Vendor-specific module definitions](03_vendor_specific_module_definitions.md)
- General: [ARXML and the meta-model](../../02_Methodology-and-Templates/01_learning/02_arxml_and_meta_model.md)
- Specific: [Forwarding values between modules](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
