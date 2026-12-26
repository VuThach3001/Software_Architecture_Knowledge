---
id: atlas-communication-stack-n-03-neocomdia
title: "NeoComDia — the diagnostic communication manager"
kind: package
packages: [NeoComDia, NeoComPtc, NeoComEOL, NeoDiaApl, NeoDiaBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.2.1, 7.3, 7.4, 7.5" }
  code:
    - { package: NeoComDia, path: "NeoComDia" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_General_MainFunction.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd_Appl" }
    - { package: NeoComDia, path: "NeoComDia/NeoODXCore" }
    - { package: NeoConf, path: "NeoConf/NeoComDia" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsd.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoComDia — the diagnostic communication manager

### Cue Column
- Which folder holds sessions and dispatch, and which the single UDS services?
- Where does the project change the behaviour of Dcm without touching its core?
- In which two places can OBD services live?
- What does the generator of this package write for the tester side?

### Notes Section

#### 1. Essence
The Diagnostic Communication Manager (Dcm) answers a tester. It has three parts: DSL watches sessions and timing, DSD
finds the service, and DSP processes it (SWS 7.2.1). Dcm knows the protocol but not the product. General topics:
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) and
[UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoComDia` holds Dcm: its core, one folder per UDS service, the callouts of the project, the generator and tools for
documentation and tester data. Fault codes are stored elsewhere, in `NeoDSMBas`. The values and routines of the product
are mostly in `NeoDiaApl`.

##### Position
Cluster *Communication Stack*, layer services. Requests come from the transport layers in `NeoComPtc` through PduR.

```mermaid
flowchart TB
  TP["NeoComPtc<br/>CanTp, FrArTp"] --- PR["PduR"]
  PR --- CORE["DcmCore_DslDsd<br/>session, dispatch"]
  CORE --> UDS["DcmDspUDS_*<br/>UDS services"]
  CORE --> CB["DcmCore_DslDsd_Appl<br/>callouts"]
  UDS --> APL["NeoDiaApl<br/>data and routines"]
  CORE -->|"external handlers"| AD["neo_DiagAdapt<br/>in NeoComPtc"]
  AD --> BAS["NeoDiaBas<br/>OBD services"]
  APL --> EOL["NeoComEOL<br/>test sequences"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  class TP,PR,CORE,UDS srv
  class CB,AD,BAS cdd
  class APL,EOL app
```
*The core has three exits: UDS services inside the package, callouts of the project, and the adapter to the OBD services.*

##### Folder tree
The package has more than 40 folders. They form a few groups:

| Group | Role |
|---|---|
| `DcmCore_DslDsd` | DSL and DSD: reception, session, timing, service checks, response |
| `DcmCore_DslDsd_Appl` | Callouts filled by the project. Two more files make this ECU a diagnostic client of nodes on the CAN and LIN sub-buses |
| `DcmDspUDS_*` | One folder per UDS service, for example `DcmDspUDS_RDBI` (read data), `DcmDspUDS_RC` (routines), `DcmDspUDS_RDTC` (fault codes) |
| `DcmDspUDS_UDS`, `DcmDspUDS_DID` | Code and data identifiers shared by the services |
| `DcmDspOBD_*` | OBD services as a part of Dcm |
| `__Dcm` | Generator of Dcm, parameter definition, templates for the callouts |
| `neo_DcmCore_If` | Generates documentation tables and a description of the scheduling |
| `NeoODXCore`, `NeoODXAppl` | Export of data for the tester description (ODX) |
| `NeoI14229*`, `NeoUAcc*`, `NeoBasUtil` | Older service layer and its helper functions |
| `__NeoComDia` | Package level: base values of Dcm, headers, scheduling of the main function |

> [!NOTE]
> OBD services can live in **two places**: inside Dcm (`DcmDspOBD_*`), or outside in `NeoDiaBas`, behind the adapter
> `neo_DiagAdapt`. The generated service table of Dcm names the handler of each service, so it shows which way a project takes.
> The topic [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md) explains both.

##### Files by role
- **Static C**: the core and the services. File names follow `Dcm_Dsl_*`, `Dcm_Dsd_*` and `DcmDspUds_*`.
- **Callouts**: templates (`*.c_tpl`) in `__Dcm`, the filled versions in `DcmCore_DslDsd_Appl`.
- **Generators**: Xpand (`.xpt`, `.ext`, `.chk`) for Dcm. The older layers use Perl modules (`.pm`) with their own templates.
- **Descriptions**: `*.neobam`, `Dcm_EcucParamDef.arxml`, and variable descriptions in XML.

##### Configuration and generated output
The configuration has several owners, and the generator merges all of it:

| Values | Where |
|---|---|
| Base: protocols, sessions, services | `NeoComDia/__NeoComDia` |
| Data identifiers and routines of the product | small files next to the code in `NeoDiaApl` |
| Additions of the project | `NeoConf/NeoComDia` |

`NeoConf/NeoComDia` also holds the project's list of end-of-line tests, although the code is in `NeoComEOL`.

| Generated in `_neoout` | Content |
|---|---|
| `Dcm_Lcfg_Dsl.c` | Protocols, connections, sessions |
| `Dcm_Lcfg_Dsd.c` | Table of services with their handlers |
| `Dcm_Lcfg_DspUds.c` | Data identifiers, routines and their functions |
| `odxinformation.xml` | Data for the author of the tester description |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `PduR` | Start of a request, pieces of data, end of the request |
| Out | `PduR` | Response |
| Out | `NeoDiaApl` | Read, write and routine functions |
| Out | `NeoDSMBas` | Questions about fault codes |
| Out | `neo_DiagAdapt` | OBD requests for services outside Dcm |
| Out | `ComM`, `BswM` | "Diagnosis is active", mode changes |

##### Scheduling
`Dcm_MainFunction` is a cyclic function in a communication task. The transport layers deliver the bytes earlier, in
their own context.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| DSL (7.3), DSD (7.4) | `DcmCore_DslDsd` |
| DSP, UDS services (7.5.2) | `DcmDspUDS_*` |
| DSP, OBD services (7.5.3) | `DcmDspOBD_*`, or `NeoDiaBas` through `neo_DiagAdapt` |
| Dem | not here: `NeoDSMBas` |

##### Related topics
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md)
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md)
- [End-to-End Flows](../../../13_End-to-End-Flows/README.md): a diagnostic request from the bus to the response

#### 4. Elsewhere
Open UDS server libraries exist in C, for example `iso14229`. The library handles the protocol and reports each request to a
callback of the application. This is the same split between protocol and product.

### Summary Section
<!-- Written by me, from memory, after practising. -->
