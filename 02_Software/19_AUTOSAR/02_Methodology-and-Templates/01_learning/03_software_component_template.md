---
id: ar-methodology-and-templates-n-03-software-component-template
title: Software component template
kind: concept
packages: [NeoConf, NeoComServices, NeoComPtc]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "1.3, 1.4, 3.2.3, 3.3, 3.3.3, 4.2.2, 4.2.3, 4.2.4, 4.2.5, 4.2.6, 4.3, 5.2.2, 5.2.4, 5.2.5, 6.1, 7.2, 7.3, 8" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "3.4" }
  code:
    - { package: NeoComServices, path: "NeoComServices/ComM/ComM_SWCD.arxml" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagLib/neo_DiagLib_Cfg_SWCD.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Software component template

### Cue Column
- On which three levels is a software component described, and why are they separate?
- Which kinds of atomic component exist, and which kind cannot have behaviour?
- What is the difference between a component *type* and a component *prototype*?
- Which six kinds of port interface does the template define?
- Why are there application data types *and* implementation data types?
- Why does a BSW module such as ComM also have a component description?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph VFB["Level 1: VFB view - SwComponentType"]
        P["Ports typed by port interfaces"] --- DT["Data types"]
    end
    subgraph BEH["Level 2: SwcInternalBehavior"]
        R["Runnable entities"] --- EV["RTE events: timing, data received, operation invoked"]
    end
    subgraph IMP["Level 3: SwcImplementation"]
        C["Code: source or object, language, memory sections, resources"]
    end
    VFB -->|"0..1, splitable"| BEH
    BEH -->|"1..* implementations"| IMP
    classDef app fill:#cfe8ff,stroke:#4a7db5
    classDef rte fill:#ffe4b3,stroke:#b07a1a
    classDef os fill:#e0e0e0,stroke:#666
    class P,DT app
    class R,EV rte
    class C os
```
*One type, at most one behaviour, any number of implementations: each lower level can be added later and by someone else.*

**Three levels.** The Software Component Template (SWCT) describes a component on three
levels (TPS_SoftwareComponentTemplate 1.4). The **VFB level** is the component type with
its ports, port interfaces and data types — everything a neighbour needs to know. The
**behaviour level** (`SwcInternalBehavior`, chapter 7) splits the component into
*runnable entities* — the schedulable C functions — and says which **RTE event** starts
each one: a timing event, data received, an operation invoked, a mode switch (7.2, 7.3).
The **implementation level** (`SwcImplementation`, chapter 8) names the code: language,
source or object code, compiler, memory sections and resource consumption. A type has at
most one behaviour, and the aggregation is *splitable*, so the VFB view can be finished
first and the behaviour added in a later step or another file (TPS_SWCT_01109). Several
implementations may refer to the same behaviour, for example one per compiler.

The SWCT is only one package of the meta-model; it imports common classes from the
Generic Structure and the Common Structure, where implementation and resource
consumption now live because the BSW template uses them too (1.3).

**Component kinds** (3.2.3). All of them derive from `SwComponentType`:

| Kind | Purpose | Behaviour? |
|---|---|---|
| `ApplicationSwComponentType` | Hardware-independent application software | yes |
| `SensorActuatorSwComponentType` | Turns electrical values into physical ones for one sensor or actuator | yes |
| `EcuAbstractionSwComponentType` | Exposes ECU I/O through AUTOSAR interfaces | yes |
| `ComplexDeviceDriverSwComponentType` | Complex driver with AUTOSAR ports | yes |
| `ServiceSwComponentType` | AUTOSAR service (NvM, ComM, Dem, …) seen from the RTE | yes |
| `ServiceProxySwComponentType`, `NvBlockSwComponentType` | Proxy for remote services; RTE-side NV block handling | yes |
| `ParameterSwComponentType` | Provides calibration parameters only | **no** |
| `CompositionSwComponentType` | Groups prototypes of other types | no (structure only) |

**Types and prototypes** (3.3). A composition does not contain components; it contains
**prototypes** — named uses of a type, like variables of a class. Prototypes are wired by
**connectors**: an *assembly* connector joins a provided and a required port of two
prototypes; a *delegation* connector forwards a port of an inner prototype to the
composition's outer port (3.3.3). One type can therefore appear several times in a
system, say a door controller used four times.

**Port interfaces** (4.2). A port is provided (P), required (R) or both (PR), and is
typed by one interface:

```mermaid
flowchart LR
    PI["PortInterface"] --> SR["Sender-receiver: data elements (4.2.2)"]
    PI --> CS["Client-server: operations (4.2.3)"]
    PI --> TR["Trigger (4.2.4)"]
    PI --> MS["Mode switch (4.2.5)"]
    PI --> PA["Parameter (4.2.6)"]
    PI --> NV["NV data"]
    classDef app fill:#cfe8ff,stroke:#4a7db5
    class PI,SR,CS,TR,MS,PA,NV app
```
*Six interface kinds; sender-receiver and client-server carry most of the traffic.*

**Compatibility** (chapter 6). A connector is only legal between compatible ports. The
template defines compatibility bottom-up: first for data types (ranges, sizes,
computation methods), then for each interface kind. Two interface elements match when
their short names match and their attributes pass the rules; where the names differ —
typical when components from two suppliers meet — a **port interface mapping** declares
the pairs explicitly and may add a data conversion (6.1, 4.3). This is what lets a
system designer connect components that were specified independently, and what the RTE
generator re-checks before it writes a single line of code.

**Data types on three levels** (5.2). An **application data type** describes the
physical meaning — range, unit, a computation method from raw to physical. An
**implementation data type** describes the C representation — `uint16`, a struct, an
array. A **data type mapping set** binds the two (5.2.2, 5.2.4, 5.2.5); base types at the
bottom give size and encoding. This lets a component be designed in physical terms
first and given a C type later.

**BSW seen as components.** A BSW module that offers AUTOSAR interfaces to applications
— a service, an ECU abstraction or a complex driver — needs an SWCT description
(atomic component type plus internal behaviour) *in addition* to its BSW module
description, because the RTE generator needs ports and runnables
(TPS_BSWModuleDescriptionTemplate 3.4, TPS_BSWMDT_04000).

#### 2. In the Reference Package
Outside its `_`-prefixed build folders the reference package's ARXML declares 68
application (43 of them in `NeoDELib`), 21 complex-driver and 15 service component types,
26 compositions and 85 component implementations; 403 sender-receiver and 163
client-server interfaces; 500 runnable entities; 704 assembly and 197 delegation
connectors. Some names occur in more than one file. Examples:

- `NeoComServices/ComM/ComM_SWCD.arxml` — ComM's delivered AUTOSAR interfaces: four
  client-server interfaces, a mode-switch interface, the mode declaration group and data
  types, but no component type. The `ServiceSwComponentType` itself is generated per ECU
  during the build into `_neoout/ComM_Cfg_SWCD.arxml`, exactly as BSWMDT 3.4 expects for
  services whose ports depend on the ECU configuration.
- `NeoComPtc/neo_DiagLib/neo_DiagLib_Cfg_SWCD.arxml` — a service component with its
  internal behaviour and implementation: vendor id, code descriptor, memory section and
  resource consumption.
- `NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml` — the top-level composition that
  the System Extract uses as its root; the ECU Extract uses the flat view instead
  ([note 04](04_system_template_and_ecu_extract.md)).

Much of the application software is described in other formats and converted; see
[Parameter variable description](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/02_parameter_variable_description.md).

#### 4. Elsewhere

| Concept | AUTOSAR Classic SWCT | AUTOSAR Adaptive | ROS 2 | Simulink |
|---|---|---|---|---|
| Unit | Atomic component type | Adaptive application / executable | Node | Model / subsystem |
| Interface | Port interfaces (S/R, C/S, …) | Service interfaces (events, methods, fields) | Topics, services, actions (IDL messages) | Inports, outports, function-call ports |
| Scheduling unit | Runnable + RTE event | Threads chosen by the app | Callbacks in executors | Sample times, function-call triggers |
| Wiring | Connectors, fixed before build | Service discovery at run time | Topic names at run time | Signal lines |

The Classic model fixes everything before the build, which is what lets the RTE be
generated as plain, static C.

**Related**
- General: [Software components and VFB](../../03_Software-Components-and-VFB/README.md) ·
  [RTE](../../04_RTE/README.md)
- [05 BSW module description template](05_bsw_module_description_template.md) ·
  [04 System template and ECU extract](04_system_template_and_ecu_extract.md)
- Specific: [Component config data and labels](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/03_component_config_data_and_labels.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
