---
id: atlas-system-services-n-06-neodsmbas
title: "NeoDSMBas — the native fault manager and its AUTOSAR adapter"
kind: package
packages: [NeoDSMBas, NeoDSMApl, NeoDiaBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3, 7.7, 7.7.3, 7.9" }
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.2.2" }
    - { release: R19-11, document: SWS_DefaultErrorTracer, section: "7.2, 7.3" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR" }
    - { package: NeoDSMBas, path: "NeoDSMBas/Det" }
    - { package: NeoDSMBas, path: "NeoDSMBas/__NeoDSMBas" }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det" }
    - { package: configuration_output, path: "_neoout/neodsm_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDSMBas — the native fault manager and its AUTOSAR adapter

### Cue Column
- Which folder does a fault pass first, second and third?
- Which folder answers the question "may this function run?"
- How does an AUTOSAR module report to a manager with another interface?
- Where does a component describe its fault checks?

### Notes Section

#### 1. Essence
In AUTOSAR, the Diagnostic Event Manager (Dem) collects verdicts of monitors, filters them and stores faults (SWS Dem 7.3 and
7.7). The Function Inhibition Manager (FiM) tells a function whether it may run (SWS FiM 7.2.2). The Default Error Tracer (Det)
receives errors of developers. General topic:
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDSMBas` is the fault manager of the platform. It does the work of Dem and FiM with its own, older interface, and it offers
the standard interface through an adapter. The standard module Det is also stored here.

##### Position
Cluster *System Services*. Almost every package with a sensor, an actuator or a communication partner reports to it.

```mermaid
flowchart LR
  M["Native monitor"] --> DFC["NeoDFC<br/>fault check"]
  S["AUTOSAR module"] --> AD["NeoDSM2AUTOSAR<br/>adapter"]
  AD --> DFC
  DFC --> DEB["NeoDDRC<br/>debouncing"]
  DEB --> FES["NeoDFES<br/>event memory"]
  DEB --> INH["NeoDINH<br/>permission"]
  INH --> F["Function asks<br/>may I run?"]
  FES --> APL["NeoDSMApl<br/>project, Dcm interface"]
  FES --> OBD["NeoDiaBas<br/>OBD services"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  class S srv
  class M,F,APL app
  class AD,DFC,DEB,FES,INH,OBD cdd
```
*A report takes the same way, whether it comes from a native monitor or through the adapter.*

##### Folder tree
| Group | Module folders | Role |
|---|---|---|
| Report | `NeoDFC`, `NeoDDRC`, `NeoDem_Deb` | Fault checks and their debouncing. `NeoDem_Deb` holds the methods in the style of AUTOSAR |
| Memory | `NeoDFES`, `NeoDFP` | Event memory with stored data; fault paths, which are groups of checks of one part |
| Permission | `NeoDINH`, `NeoDSQ`, `NeoDINH_FIdView` | Permission of functions, signal quality as an input for it, view for calibration |
| Order of monitors | `NeoDSCHED_Eval`, `NeoDSCHED_Cal` | Decides which monitors may run together |
| Statistics for OBD | `NeoDIUMPR`, `NeoDSMRdy`, `NeoDTR` and activity counters | Data that OBD services report |
| Common data | `NeoDSMAux`, `NeoDSMDur` | Driving cycle, counters for time and distance |
| Lamps | two folders per lamp | One side forms the request, the other side serves the device |
| AUTOSAR | `NeoDSM2AUTOSAR`, `Det` | Adapter for Dem and FiM; the standard module Det |
| Package level | `__NeoDSMBas` | Generator, rules, export for the tester side, main header |

##### Files by role
- **Static C**: the mechanism of each folder.
- **Generator**: Perl modules (`.pm`) and rules (`*_confrules.xml`) in `__NeoDSMBas`. Det has Xpand templates like other
  standard modules.
- **Entries**: *not here*. Each component describes its checks in its own `*_confdata.xml`.
- **Descriptions**: parameter definitions for Dem and FiM belong to the adapter.

##### Configuration and generated output
| Values | Where |
|---|---|
| Checks of a component | `*_confdata.xml` next to its code |
| Central decisions | `NeoDSMApl` and `NeoConf/NeoDSMApl` |
| AUTOSAR events | ECUC values of Dem and FiM |
| Det | `NeoConf/NeoDSMBas/Det`, with the project function that stores an error |

| Generated in `_neoout` | Content |
|---|---|
| `neodfc_auto_conf.c`, `neoddrc_auto_conf.c`, `neodfes_auto_conf.c`, `neodinh_auto_conf.c` | Tables of each part |
| `neodfc_auto_pub.h` | Names of all fault checks for C code |
| `neodsm_report.txt` | All settings after merging |
| `neodsm2autosar_dem_event_map_report.txt` | Which AUTOSAR event became which check |
| `Det_Cfg.h` | Settings of Det |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Native monitors | Report of a check |
| In | AUTOSAR modules | `Dem_SetEventStatus`, `FiM_GetFunctionPermission`, `Det_ReportError` |
| Out | Functions | Permission, state of a check |
| Out | `NeoDSMApl`, `NeoDiaBas` | Stored faults and statistics |
| Out | Memory stack | Event memory over power-off, through the older EEPROM interface |

##### Scheduling
A report runs in the context of the monitor. Cyclic work is spread over tasks of different speed
and the background.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Dem: events, debouncing (7.7.3), event memory | `NeoDFC`, `NeoDDRC`, `NeoDFES` behind `NeoDSM2AUTOSAR` |
| Dem: OBD data (7.9) | Folders of the group "Statistics for OBD" |
| FiM (7.2.2) | `NeoDINH` behind `NeoDSM2AUTOSAR` |
| Det: hooks (7.2), reporting (7.3) | `Det` |
| Dem interface for Dcm | not here: `NeoDemDcmIf` in `NeoDSMApl` |

##### Related topics
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md): the mechanism of each folder
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): how a tester reads faults
- [NeoDSMApl](05_NeoDSMApl.md): the project side

#### 4. Elsewhere
The alternative is a complete Dem and FiM from an AUTOSAR supplier; then native monitors would need an adapter in the opposite
direction.

### Summary Section
<!-- Written by me, from memory, after practising. -->
