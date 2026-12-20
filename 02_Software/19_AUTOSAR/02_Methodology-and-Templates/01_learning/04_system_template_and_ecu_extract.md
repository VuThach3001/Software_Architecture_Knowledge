---
id: ar-methodology-and-templates-n-04-system-template-and-ecu-extract
title: System template and ECU extract
kind: concept
packages: [NeoConf, NeoComVeh]
sources:
  spec:
    - { release: R19-11, document: TPS_SystemTemplate, section: "1.8, 2 (Table 2.2, constr_3027), 3, 4, 5.1, 5.2, 6, 11, 12, 12.2.1, 12.6.1" }
    - { release: R19-11, document: TR_Methodology, section: "2.1.2.2, 2.5.3, 2.5.6, 2.7.2.2.1" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_sys_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_sys_hwtopo.arxml" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
status: reviewed
---

# Cornell Notes

## Topic: System template and ECU extract

### Cue Column
- Which five aspects does a `System` element tie together?
- What do the categories SYSTEM_DESCRIPTION, SYSTEM_EXTRACT and ECU_EXTRACT mean?
- How does a value written by a component end up in a CAN frame — which chain of elements?
- Why is the ECU Extract "fully decomposed", and what is a flat view?
- What in the ECU Extract must be agreed between ECUs, and what is left to ECU configuration?
- How do system constants enter the ECU Extract?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    S["System (category = role of the description)"]
    S --> TOP["Topology: ECU instances, clusters, channels (ch. 3)"]
    S --> SW["Root software composition (ch. 4)"]
    S --> MAP["System mapping (ch. 5): component to ECU, data to signal"]
    S --> COM["Communication (ch. 6): signals, PDUs, frames"]
    S --> FX["FIBEX elements referenced by the System"]
    MAP -.-> SW
    MAP -.-> TOP
    MAP -.-> COM
    classDef app fill:#cfe8ff,stroke:#4a7db5
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    class S,SW app
    class TOP,MAP,COM,FX srv
```
*The mapping is the glue: it places software on ECUs and data on signals; everything else is either software or network.*

**The System element.** The System Template (TPS_SystemTemplate) describes a whole
vehicle network — or a part of it — with one top-level element, `System`
(chapter 2). It aggregates the **root software composition** (chapter 4), the
**system mapping** (chapter 5) and references the **topology** and **communication**
elements, which are kept as reusable *FIBEX elements* — the name recalls the ASAM
FIBEX format the template was harmonised with (1.8). The topology (chapter 3) lists the
ECU instances, the communication clusters (CAN, LIN, FlexRay, Ethernet) and their
physical channels, and which ECU connects to which channel.

**One class, many roles.** The same `System` class serves different work products; its
`category` says which one (chapter 2, Table 2.2):

| Category | Role | Decomposed? |
|---|---|---|
| `ABSTRACT_SYSTEM_DESCRIPTION` | Functional, solution-independent design | — |
| `SYSTEM_CONSTRAINTS` | Input to the system design tool | — |
| `SYSTEM_DESCRIPTION` | Complete system configuration | No |
| `SYSTEM_EXTRACT` | View for one subsystem (one supplier's share) | No, compositions remain |
| `ECU_SYSTEM_DESCRIPTION` | Closed view of one ECU, derived or designed independently | No |
| `ECU_EXTRACT` | Input to the configuration of one ECU | **Yes**, atomic components only |
| `RPT_SYSTEM` | Rapid-prototyping algorithm | — |

Both extracts must carry an `ecuExtractVersion` (constr_3027). A box with two
microcontrollers means two ECU Extracts, because an AUTOSAR ECU is one microcontroller
running one AUTOSAR stack.

**From data element to frame** (chapters 5 and 6). The mapping connects the software
and the network views:

```mermaid
flowchart LR
    DE["Data element of a component port"] -->|"sender-receiver-to-signal mapping"| SS["System signal"]
    SS --> IS["ISignal (bus-specific instance)"]
    IS -->|"position in PDU"| PDU["I-PDU"]
    PDU -->|"position in frame"| FR["Frame"]
    FR -->|"frame triggering"| CH["Physical channel of a cluster"]
    classDef app fill:#cfe8ff,stroke:#4a7db5
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef mcal fill:#ffd6d6,stroke:#b05050
    class DE app
    class SS,IS,PDU srv
    class FR,CH mcal
```
*Each arrow is a separate ARXML element: that is why a communication matrix in ARXML is so large.*

The software-component mapping (5.1) assigns each component prototype to an ECU
instance; the data mapping (5.2) assigns data elements of ports that cross ECU
borders to system signals. Signals are packed into I-PDUs, PDUs into frames, and frames
are *triggered* on a channel with an identifier and timing (chapter 6). These are
exactly the objects that the communication stack later configures — Com, PduR, CanIf.

**System Extract** (chapter 11). In an OEM–supplier project the OEM cuts a System
Extract per subsystem: the supplier gets the compositions, the communication it must
send and receive, and the mapping of its components, but not the rest of the vehicle.
The methodology treats it as a *requirement* the supplier's design must meet
(TR_Methodology 2.1.2.2); generating it is the task of 2.5.3.

**ECU Extract** (chapter 12). From the system or the subsystem description, a tool
generates the ECU Extract for one ECU (TR_Methodology 2.5.6). Its top-level composition
is **flattened**: the hierarchy of compositions is dissolved into a flat list of atomic
component prototypes, the *ECU flat view* (12.2.1), with connectors re-drawn between
them. Communication is reduced to the frames, PDUs and signals this ECU sends, receives
or routes, following the chain from frame to PDU to signal; transport protocol and
network management add their own PDUs (12.3). Variant handling survives: system constants and their values can be part of the
extract (12.6.1).

The ECU Extract holds only what must be **agreed between ECUs**. How CanIf buffers a
frame, which task runs a runnable or how big the NvM blocks are is decided later, in the
ECU configuration (TR_Methodology 2.7.2.2.1, and [note 06](06_ecu_configuration_template.md)).

> [!NOTE]
> An ECU Extract is still a `System`, written with the System Template; only its
> category and its content differ. Tools that read one can read the other.

#### 2. In the Reference Package
`NeoConf/__CONFIG` holds the extracts and a hardware topology:

- `config_sys_extr.arxml` (SYSTEM_EXTRACT) and `config_ecu_extr.arxml` (ECU_EXTRACT),
  each with one component-to-ECU mapping, a root composition reference and many
  component-to-implementation mappings (78 and 68).
- `config_sys_hwtopo.arxml` holds the single ECU instance both extracts refer to.
- The roots differ exactly as chapter 12 describes: the System Extract's root is the
  top-level composition in `config_toplvlcomposition_swcd.arxml` (63 prototypes, 200
  assembly connectors); the ECU Extract's root is the ECU flat view in
  `config_ecu_flatview_swcd.arxml` (91 prototypes, 292 assembly connectors).
- `config_ecu_flatview_auto_dem_fim_swcd.arxml` declares the same flat-view composition
  once more with 15 assembly connectors between three application components and the
  Dem, FiM and NvM service components (9, 3 and 3); the tools merge it
  with the main flat view (a splitable aggregation). Its name suggests it is generated
  (to verify).
- Only the ECU Extract carries an `ecuExtractVersion`; the System Extract leaves it out,
  although constr_3027 asks for it in both.

The ECU Extract maps only three data elements to signals. The bus communication
matrix instead arrives as ready-made configuration values in `NeoComVeh/NeoComScl_NetMtrx`:
one `*_EcucValues.arxml` per bus (CAN, FlexRay, LIN) with Com, PduR, interface,
state-manager and network-management values, plus `General_*` files per stack. The
communication part of the methodology is therefore shortcut here (to verify how those
files are produced). See the [configuration process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/README.md)
for how the values are used.

#### 4. Elsewhere

| Need | AUTOSAR System Template | Classic tool chains without it | AUTOSAR Adaptive |
|---|---|---|---|
| Network matrix | ISignals, PDUs, frames in ARXML | DBC (CAN), LDF (LIN), FIBEX (FlexRay) | Service interfaces + SOME/IP deployment |
| Software placement | Component-to-ECU mapping | Spreadsheets, architecture tools | Machine manifests, deployment to machines |
| Hand-over OEM → supplier | System Extract / ECU Extract | DBC + requirement documents | Manifests and interface descriptions (to verify) |

Many OEMs still deliver a DBC or LDF file alongside or instead of an extract; ECU tools
import them into the same ARXML objects (to verify per tool).

**Related**
- [01 Methodology steps](01_methodology_steps.md) · [03 Software component template](03_software_component_template.md) ·
  [06 ECU configuration template](06_ecu_configuration_template.md)
- General: [Communication stack](../../08_Communication-Stack/README.md)
- Specific: [System constants and conditions](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/04_system_constants_and_conditions.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
