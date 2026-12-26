---
id: atlas-system-services-n-03-neodiabas
title: "NeoDiaBas — OBD service handlers and the lists behind diagnosis"
kind: package
packages: [NeoDiaBas, NeoDiaSrv, NeoDiaApl, NeoComDia, NeoComPtc, NeoDSMBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.3" }
  code:
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_Std" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoSignals_Std" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoATS_Std" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoAVS_Std" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoETC_Std" }
    - { package: NeoConf, path: "NeoConf/NeoDiaBas" }
    - { package: configuration_output, path: "_neoout/neosignals_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDiaBas — OBD service handlers and the lists behind diagnosis

### Cue Column
- Which two very different things does this package hold?
- What do the four short names Signals, ATS, AVS and ETC stand for?
- Why does a component add an entry to a list and not write tester code?
- When do you open `NeoDiaSrv` next?

### Notes Section

#### 1. Essence
**On-board diagnosis** (OBD) has its own small set of services, for example "read current data" or "read stored trouble
codes". AUTOSAR places them in Dcm (SWS Dcm 7.5.3). A tester also needs access to values, actuators and tests of the
product. General topic: [UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDiaBas` is the generic base of diagnosis. It holds two things: handlers for the OBD services, and four central **lists**
that components fill and testers use. Its code is the same in every project. The project part is in `NeoDiaSrv`.

##### Position
Cluster *System Services*. Requests arrive from Dcm through an adapter, or as function calls from other packages.

```mermaid
flowchart TB
  DCM["Dcm in NeoComDia"] --> AD["neo_DiagAdapt<br/>in NeoComPtc"]
  AD --> OBD["NeoI15031_*<br/>OBD services"]
  APL["NeoDiaApl"] --> LST["Signals, ATS, AVS, ETC<br/>four lists"]
  EOL["NeoComEOL"] --> LST
  OBD --> LST
  OBD --> DSM["NeoDSMBas, NeoDSMApl<br/>fault data"]
  OBD --> EXT["NeoDiaSrv<br/>project part"]
  LST --> EXT
  CMP["Components<br/>*_confdata.xml"] -.->|"entries"| LST
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  class DCM srv
  class AD,OBD,LST,EXT,DSM cdd
  class APL,EOL,CMP app
```
*Two entrances: the adapter leads to the OBD services, function calls lead to the lists. Both use `NeoDiaSrv` for the project part.*

##### Folder tree
| Module folder | Role |
|---|---|
| `NeoI15031_srv1` to `NeoI15031_srv9` | Folders of the OBD services. The handler of `02` is in `NeoDiaSrv`. The services `03`, `07` and `0A` all read trouble codes and share the folder `NeoI15031_srv37` |
| `NeoI15031_Std` | Shared part of the OBD services: common functions and cyclic processes |
| `NeoSignals_Std` | **Signals**: list of values that a tester can read, with conversion |
| `NeoATS_Std` | **ATS**, actuator values: a tester or a test replaces a value for a short time |
| `NeoAVS_Std` | **AVS**, adjustment values: stored corrections that a workshop can change |
| `NeoETC_Std` | **ETC**, engine tests: starts and stops a test and keeps its result |
| `NeoDiaBas_BufAcs` | Safe writing into the response buffer |
| `__NeoDiaBas`, `__NeoATS`, `__NeoI15031` | Headers, generators and rules of the package |
| `__NeoDiaXDI` | Export of descriptions for the tester side |

##### Files by role
- **Static C**: service handlers and access functions of the lists.
- **Generators**: Perl modules (`.pm`) with own templates (`.ct` for C, `.ht` for headers, `.xt` for XML).
- **Rules**: `*_confrules.xml` define what an entry of a list may contain.
- **Entries**: *not here*. They are in the `*_confdata.xml` files of the components.

> [!NOTE]
> A component describes its value once, in its own folder. The generator then creates the table, the report and the export for
> the tester. So a new readable value needs an entry and no new service code.

##### Configuration and generated output
Project values are in `NeoConf/NeoDiaBas`: `*_confdata.xml` files for lists and OBD services, and ECUC files that connect the
services with Dcm.

| Generated in `_neoout` | Content |
|---|---|
| `neosignals_auto_conf.c`, `neoats_auto_conf.c`, `neoavs_auto_conf.c`, `neoetc_auto_conf.c` | Tables of the four lists |
| `neoi15031_srv1_auto_conf.c` and others | Tables of the OBD services |
| `neosignals_report.txt`, `neoats_report.txt`, `neoavs_report.txt`, `neoetc_report.txt` | The same lists as readable text |
| `neosignals_export.xml` | Export of the signal list |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `neo_DiagAdapt` | An OBD request with its buffer |
| In | `NeoDiaApl`, `NeoComEOL` | Read a signal, set an actuator value, start a test |
| In | Application packages | Ask for the replaced or adjusted value |
| Out | `NeoDSMBas`, `NeoDSMApl` | Fault data for the OBD services |
| Out | `NeoDiaSrv` | Hooks and extensions of the project |

##### Scheduling
Service handlers run in the context of Dcm. The lists run in the context of their caller. Cyclic parts are mostly in a slow
task and in the background.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| OBD services of Dcm (7.5.3) | `NeoI15031_*`; the alternative place is `NeoComDia` |
| Signals, ATS, AVS, ETC | No standard module |

##### Related topics
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): the two places for OBD services
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md): where the fault data come from
- [Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

#### 4. Elsewhere
In a pure AUTOSAR project, Dcm holds the OBD services and each component offers its values through ports, so a central list
of signals does not exist as a module.

### Summary Section
<!-- Written by me, from memory, after practising. -->
