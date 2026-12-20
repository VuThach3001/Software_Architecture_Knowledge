---
id: ar-methodology-and-templates-n-05-bsw-module-description-template
title: BSW module description template
kind: concept
packages: [NeoCanStack, NeoComServices, NeoBswLib]
sources:
  spec:
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "3.2, 3.3, 3.4, 4, 5.1, 5.4, 6.2, 6.5, 6.7, 7.1, 7.2, 8.9" }
    - { release: R19-11, document: TR_Methodology, section: "2.6, 2.7.3" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_BSWMD.arxml" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_EOC.arxml" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main/neo_Main_BSWMD.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: BSW module description template

### Cue Column
- What are the three layers of a BSW module description, and what does each one say?
- What is a BSW module entry, and how does it differ from a module entity?
- Which tools read the BSWMD, and what does each take from it?
- How can two implementations of the same module live on one ECU?
- How does a BSWMD bring its vendor-specific parameter definition into the configuration?
- When does a BSW module need a component description as well?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph L1["BswModuleDescription: what the module offers and needs"]
        E["Provided / required module entries (C API)"] --- D["Dependencies, mode and trigger declarations"]
    end
    subgraph L2["BswInternalBehavior: how it is scheduled"]
        EN["Called, schedulable and interrupt entities"] --- EV["BSW events, exclusive areas"]
    end
    subgraph L3["BswImplementation: one concrete code delivery"]
        V["AR release, vendor id, API infix"] --- C["Code, resources, VSMD and preset values"]
    end
    L1 -->|"splitable"| L2
    L3 -->|"refers to"| L2
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef os fill:#e0e0e0,stroke:#666
    classDef mcal fill:#ffd6d6,stroke:#b05050
    class E,D srv
    class EN,EV os
    class V,C mcal
```
*Same three layers as for components: interface, scheduling behaviour, implementation; the lower layers can be added later and in separate files.*

**Purpose.** The BSW Module Description Template (BSWMDT) is to BSW modules what the
SWCT is to application components: a formal ARXML description that a module vendor
delivers with the code, so that integration tools need not read the C sources
(TPS_BSWModuleDescriptionTemplate 4). The methodology bundles it with the code, the
vendor-specific parameter definition and preset values into the **BSW Module Delivered
Bundle**, the input of *Prepare ECU Configuration* (TR_Methodology 2.6, 2.7.3).

**Three layers** (3.2):

1. **`BswModuleDescription`** — the module's interface: the C functions it *provides*
   and *requires*, each described by a **`BswModuleEntry`** (name, service id,
   arguments, reentrancy, synchronous or not, call type) (5.1); its dependencies on
   other modules (5.4); mode and trigger declarations.
2. **`BswInternalBehavior`** — only the *scheduling* behaviour, not the algorithm
   (3.2, chapter 6). It lists **module entities**: *called* entities (ordinary API
   functions), *schedulable* entities (main functions started by the BSW scheduler)
   and *interrupt* entities (6.2). **BSW events** say what starts a schedulable entity
   — typically a timing event with a period (6.7) — and **exclusive areas** name the
   critical sections the scheduler must protect (6.5). From this the RTE/BSW scheduler
   generator derives the `SchM_` API and the OS task mapping.
3. **`BswImplementation`** — one concrete delivery (7.1): the AUTOSAR release it is
   based on (`arReleaseVersion`), vendor id, software version, the
   **`vendorApiInfix`**, code descriptors, resource consumption and, optionally, a build
   action manifest that tells the integrator's build system how to generate and compile
   the module (8.9).

**Entry versus entity.** The *entry* is the C function's signature, seen from outside;
the *entity* is the schedulable or callable unit inside the behaviour that implements
one or more entries. A main function is both: an entry (its prototype) and a schedulable
entity (when and how it runs).

**Several implementations** (3.3). Description and behaviour describe a module *type*;
different implementations may share them. If two implementations of the same module run
on one ECU — say an on-chip and an external CAN driver — their global symbols would
clash. Each then gets its own `BswImplementation` with a **vendor API infix**, which is
inserted into every global name (`Can_<infix>_Write`); the infix is mandatory for
modules that support multiple instantiation (constr_4099), and module implementation
prefixes must be unique on an ECU (constr_4100). See
[file names](../../05_BSW-General/01_learning/01_bsw_module_structure_and_file_names.md)
for the naming pattern.

**The link to configuration** (7.2). A `BswImplementation` refers to

- its **vendor-specific module definition** (an `EcucModuleDef`, see
  [vendor-specific module definitions](../../06_ECU-Configuration/01_learning/03_vendor_specific_module_definitions.md))
  — the exact list of parameters this implementation understands (TPS_BSWMDT_04033);
- **preconfigured** values (fixed by the vendor) and **recommended** values (a
  suggested start) as `EcucModuleConfigurationValues` (TPS_BSWMDT_04034).

That is how the base ECU configuration knows which definition to use for each module.

```mermaid
sequenceDiagram
    participant B as BSWMD (vendor)
    participant P as Prepare ECU config
    participant R as RTE / SchM generator
    participant O as OS configuration
    B->>P: BswImplementation: VSMD, preset values
    P->>P: create base ECUC values per module
    B->>R: BswInternalBehavior: entities, events, exclusive areas
    R->>O: main functions to tasks, periods, locks
    Note over R: emits SchM_ APIs and task bodies
```
*Two consumers of one description: configuration takes the implementation layer, scheduling takes the behaviour layer.*

**BSW with AUTOSAR interfaces** (3.4). Services, ECU abstraction and complex drivers that
applications call through the RTE need, in addition, a component type and internal
behaviour written with the SWCT (TPS_BSWMDT_04000) — see
[note 03](03_software_component_template.md).

#### 2. In the Reference Package
120 BSWMD files (`*_BSWMD.arxml`) declare 98 module descriptions, 89 internal behaviours
and 80 implementations, with 1,327 module entries, 272 called and 38 schedulable entities,
9 timing events and 8 interrupt entities. The implementations state their AUTOSAR base:
50 say 4.2.2, 12 say 4.5.0 (that is R19-11), 16 other 4.x releases from 4.0.2 to 4.3.0,
and two give none. 27 BSWMDs
refer to a vendor-specific module definition, for example `NeoBswLib/neo_Main/neo_Main_BSWMD.arxml`.

- `NeoCanStack/CanIf/CanIf_BSWMD.arxml` — 39 module entries but no implementation part.
  The template beside it (`CanIf_BSWMD_Create.ext`) is executed by the code generator
  during the build (the BSW generation log names `templates::BSWMD::CanIf_BSWMD_Create`)
  and writes `_neoout/CanIf_Cfg_BSWMD.arxml` with the `BswImplementation`
  (`arReleaseVersion` 4.5.0); `_neoout` holds 93 such `*_Cfg_BSWMD.arxml` files.
- `NeoCanStack/CanIf/CanIf_EOC.arxml` — a small BSW module timing with one execution-order
  constraint for CanIf's entities.
- Build action manifests (`*.neobam`, `*_NEOBAM.arxml`) drive the configuration framework:
  [Build action manifests](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/03_build_action_manifests.md),
  and module metadata in
  [Templates and module metadata](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/07_templates_and_module_metadata.md).

#### 4. Elsewhere

| Need | AUTOSAR BSWMD | Linux kernel module | Zephyr module |
|---|---|---|---|
| API description | Module entries in ARXML | Exported symbols, headers | Headers, devicetree bindings |
| Scheduling needs | Schedulable entities, BSW events | Work queues, interrupts in code | Threads, work queues in code |
| Version / vendor | `arReleaseVersion`, vendor id | `MODULE_VERSION`, `MODULE_AUTHOR` | `module.yml`, west manifest |
| Configuration schema | Vendor-specific module definition | Kconfig entries, module parameters | Kconfig, devicetree bindings (YAML) |

The difference: in AUTOSAR an integration tool can schedule and configure a module from
its description alone, without parsing code.

**Related**
- [03 Software component template](03_software_component_template.md) ·
  [06 ECU configuration template](06_ecu_configuration_template.md)
- General: [Main functions and init](../../05_BSW-General/01_learning/05_main_functions_and_init.md) ·
  [BSW scheduler](../../04_RTE/README.md)
- Specific: [Configuration process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
