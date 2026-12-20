---
id: ar-layered-architecture-n-03-standardized-vs-abstract-interfaces
title: Standardized versus abstract interfaces
kind: concept
packages: [Rte, Mem, NeoDSMBas, NeoCanStack, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "1.6.1 (tz76a, 94ju5, a6ztr, 11122, 11123, q1123)" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.7.1 (SWS_BSW_00023), 5.1.7.2, 7.1.14, 8.4" }
    - { release: R19-11, document: RS_Features, section: "4.1.9, 4.1.14" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen", symbols: [Rte_NvM.h, Rte_NvM_Type.h, Rte_Det.h] }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf", symbols: [PduR_CanIf.h, CanIf_Cbk.h] }
status: reviewed
---

# Cornell Notes

## Topic: Standardized versus abstract interfaces

### Cue Column
- What are the three kinds of interface in AUTOSAR, and which one is written in C?
- Why can communication through a standardized interface never be routed over a network?
- What makes an AUTOSAR Interface "abstract"?
- What is an AUTOSAR *Service*, and which kind of interface describes it?
- Why does a BSW module that is an AUTOSAR Service include an `Rte_<swc>_Type.h` header?
- Under which conditions may a complex driver call into the layered BSW, and which modules are its usual entry points?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph APP["Application layer"]
        A1["Application SWC"]
        A2["Sensor/actuator SWC"]
    end
    RTE["RTE"]
    subgraph BSW["Basic software"]
        OS["Os"]
        SRV["Services, e.g. NvM, Dem, ComM"]
        IOH["ECU abstraction, e.g. I/O HW abstraction"]
        COM["Communication: Com, PduR, CanIf"]
        MC["MCAL drivers"]
    end
    CDD["Complex driver"]
    A1 -- "AUTOSAR Interface" --> RTE
    A2 -- "AUTOSAR Interface" --> RTE
    RTE -- "Standardized AUTOSAR Interface" --> SRV
    RTE -- "AUTOSAR Interface" --> IOH
    RTE -- "AUTOSAR Interface" --> CDD
    RTE -- "Standardized Interface (C)" --> OS & COM
    COM -- "Standardized Interface (C)" --> MC
    IOH -- "Standardized Interface (C)" --> MC
    classDef app fill:#cfe8ff,stroke:#4a78a8
    classDef rte fill:#ffe4b3,stroke:#b8862b
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef ecua fill:#d9f2d9,stroke:#4c8a4c
    classDef mcal fill:#ffd6d6,stroke:#b35050
    classDef cdd fill:#fff3b0,stroke:#a89120
    classDef os fill:#e0e0e0,stroke:#666
    class A1,A2 app
    class RTE rte
    class SRV,COM srv
    class IOH ecua
    class MC mcal
    class CDD cdd
    class OS os
```
*Above the RTE everything is an AUTOSAR Interface (ports); services offer standardized ones; below the RTE, modules call each other through plain C APIs that only work on the same ECU.*

**Three kinds of interface** (EXP_LayeredSoftwareArchitecture, page tz76a):

| Kind | Defined as | Language | Can cross a network? | Typical use |
|---|---|---|---|---|
| AUTOSAR Interface | Information exchanged by components (and BSW) through *ports*, described independent of language, ECU and network | None (described in ARXML, generated to C) | Yes: the RTE decides local call or bus | SWC to SWC, SWC to ECU abstraction or complex driver |
| Standardized AUTOSAR Interface | An AUTOSAR Interface whose syntax and semantics AUTOSAR fixes | Same | Yes | AUTOSAR Services offered by the BSW to components |
| Standardized Interface | An API fixed by AUTOSAR *without* the port technique | C | No | Between BSW modules on one ECU |

The topic's word "abstract" names the first two: an AUTOSAR Interface is an abstract
description — data elements or operations with types — that says nothing about how a call is
implemented. The layered-architecture document does not use "abstract interface" as a term;
it contrasts the AUTOSAR Interface with the C-level Standardized Interface. Because a
Standardized Interface is a C function call, the communication can never be routed through a
network any more (page tz76a). The feature list asks for both: standardized C APIs for BSW
modules (RS_Features 4.1.9) and interfaces in which applications express communication needs
abstractly, to be organised later by the configuration (4.1.14).

**Where each kind appears.** The components-and-interfaces view (page 94ju5) puts AUTOSAR
Interfaces on every port of an application or sensor/actuator component, Standardized AUTOSAR
Interfaces between the RTE and the AUTOSAR Services, AUTOSAR Interfaces towards the ECU
abstraction and complex drivers, and Standardized Interfaces
inside the BSW and between the RTE and the OS or communication services. The picture is
explicitly incomplete: interfaces between BSW modules that AUTOSAR does not specify may exist.

**AUTOSAR Services: two faces of one module.** A service module such as the NVRAM manager has
both. Components reach it through a port with a Standardized AUTOSAR Interface; other BSW
modules call its C API. To keep the types identical on both sides, the module's own header
includes its *application types header* `Rte_<swc>_Type.h`, which pulls in the RTE's
`Rte_Type.h` (SWS_BSWGeneral 5.1.7.1, SWS_BSW_00023, with the example of
`NvM_GetErrorStatus` and the `GetErrorStatus` operation sharing `NvM_RequestResultType`).
Files that use RTE APIs include the *application header* `Rte_<swc>.h`, but never in a header
that other modules include (5.1.7.2, SWS_BSW_00025 and SWS_BSW_00069). The interfaces of a
service are documented in its BSW module description (7.1.14, SWS_BSW_00040), and callbacks
routed through the RTE follow the RTE's client-server signature (8.4, SWS_BSW_00180).

```mermaid
sequenceDiagram
    participant SWC as Application SWC
    participant RTE as RTE
    participant NvM as NvM (service)
    participant Dem as Dem
    SWC->>RTE: Rte_Call_NvMBlock_GetErrorStatus(&result)
    RTE->>NvM: NvM_GetErrorStatus(blockId, &result)
    Note over RTE,NvM: port defined by a Standardized AUTOSAR Interface,<br/>block id added by the RTE from the port
    NvM-->>RTE: E_OK, result
    RTE-->>SWC: RTE_E_OK, result
    Dem->>NvM: NvM_WriteBlock(blockId, ptr)
    Note over Dem,NvM: BSW to BSW: Standardized Interface,<br/>a plain C call on the same ECU
```
*The same function is reached twice: through a port, where the RTE adds the block id, and as a direct C call between services.*

**Complex drivers** sit outside the strict layering, so the document gives them rules
(pages 11122, 11123). A layered module may call a complex driver only if the complex driver
offers an interface the module can configure generically — a complex driver acting as a bus
interface below PduR is the example. A complex driver may call layered modules only through
interfaces prepared for it: re-entrant, with configurable callback names, and with no upper
module managing the state it would change behind its back. The usual entry points are the
SPI and GPT drivers, NvM for memory, WdgM for the watchdog, PduR or the bus interfaces for
communication, ComM and BswM for state, and Det, Dem and Dlt. On multi-core ECUs a complex
driver that needs a standardized interface must run on the same core, or go through the RTE
or a satellite (page q1123).

> [!TIP]
> Quick test: if you can draw the interaction as a port in a component diagram, it is an
> AUTOSAR Interface; if you find it as a function prototype in a module's `.h`, it is a
> Standardized Interface.

#### 2. In the Reference Package
- The RTE generation writes one application header and one application types header per
  component *and per service module*: `Rte_NvM.h`, `Rte_NvM_Type.h`, `Rte_Dem.h`,
  `Rte_Det.h`, `Rte_EcuM.h`, `Rte_WdgM.h` and others sit in
  `_neogen/neobuild/filegroup/includes/rtegen`. That is the service face of each module.
- The C face lives in the package sources: `NeoCanStack/CanIf/CanIf_Prv.h` includes
  `PduR_CanIf.h` (the bus-specific part of the PduR API) and the callback headers
  `CanNm_Cbk.h`, `CanTp_Cbk.h`, each under a switch that is on only when the upper module is
  configured — standardized interfaces, compiled into the same image.
- Large parts of the application exchange data through the legacy *message* mechanism rather
  than ports; how the two worlds meet is in the planned notes
  [Message based data exchange](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md)
  and [Native component vs legacy process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md).
- Header roles per suffix: planned note [Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md).

#### 4. Elsewhere

| Platform | "Abstract" interface | Concrete API |
|---|---|---|
| AUTOSAR Classic | Port interfaces in ARXML, mapped by the RTE | BSW C APIs |
| AUTOSAR Adaptive | Service interfaces (methods, events, fields) bound to SOME/IP or local IPC (to verify) | Functional-cluster C++ APIs |
| Zephyr RTOS | Zbus channels, devicetree phandles | Driver API structs (`struct gpio_driver_api`) |
| ROS 2 | Topics and services described in `.msg`/`.srv` files | rclcpp / rclc client libraries |

The common idea: describe *what* is exchanged in a language-neutral file, generate the
glue, and keep the concrete call for code that is always local.

**Related**
- [02 Layers and module groups](02_layers_and_module_groups.md) · [04 Classic vs Adaptive](04_classic_vs_adaptive.md)
- Ports and the virtual functional bus: [Software components and VFB](../../03_Software-Components-and-VFB/README.md) · [RTE](../../04_RTE/README.md)
- Header and file rules: [BSW module structure and file names](../../05_BSW-General/01_learning/01_bsw_module_structure_and_file_names.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
