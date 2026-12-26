---
id: atlas-system-services-n-04-neodiasrv
title: "NeoDiaSrv — the project part of the diagnostic base"
kind: package
packages: [NeoDiaSrv, NeoDiaBas, NeoDSMBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.3" }
  code:
    - { package: NeoDiaSrv, path: "NeoDiaSrv/NeoI15031Extd_srv1" }
    - { package: NeoDiaSrv, path: "NeoDiaSrv/NeoATSExtd_Std" }
    - { package: NeoDiaSrv, path: "NeoDiaSrv/NeoAVSExtd_Std" }
    - { package: NeoDiaSrv, path: "NeoDiaSrv/NeoSignalsExtd_Std" }
    - { package: NeoDiaSrv, path: "NeoDiaSrv/__NeoDiaSrv" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoAVS_Std" }
    - { package: NeoConf, path: "NeoConf/NeoDiaBas" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDiaSrv — the project part of the diagnostic base

### Cue Column
- Why does this package have almost the same folders as `NeoDiaBas`?
- Who calls a function in a folder with `Extd` in its name?
- Where do you change an OBD response for one project?
- Why is the name of the package misleading?

### Notes Section

#### 1. Essence
Generic code is easier to maintain when no project changes it. A common solution is the **hook**: the generic code calls a
function with a fixed name, and the project writes the content. This is useful for OBD services, because their protocol is
standardised but the data depend on the product. General topic:
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDiaSrv` is the project-specific part of `NeoDiaBas`. It holds hook functions and extensions that the generic services call.
The name sounds like a library of diagnostic services for applications. It is not one: `NeoDiaBas` is the main user.

##### Position
Cluster *System Services*, directly beside `NeoDiaBas`.

```mermaid
flowchart LR
  subgraph BAS["NeoDiaBas: generic"]
    A1["NeoI15031_*"]
    A2["NeoATS_Std"]
    A3["NeoAVS_Std"]
    A4["NeoSignals_Std"]
  end
  subgraph SRV["NeoDiaSrv: project"]
    B1["NeoI15031Extd_*"]
    B2["NeoATSExtd_Std"]
    B3["NeoAVSExtd_Std"]
    B4["NeoSignalsExtd_Std"]
  end
  A1 -->|"hook"| B1
  A2 -->|"hook"| B2
  A3 -->|"hook"| B3
  A4 ---|"header"| B4
  B1 --> P["Packages with<br/>the product data"]
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  class A1,A2,A3,A4 cdd
  class B1,B2,B3,B4,P app
```
*Each folder on the right mirrors a folder on the left. `Extd` in the name means "extension of".*

##### Folder tree
| Module folder | Role |
|---|---|
| `NeoI15031Extd_Std` | Project part of what all OBD services share |
| `NeoI15031Extd_srv1` to `NeoI15031Extd_srv9` | Project part of a single OBD service: collects the data of the product or adds a project step |
| `NeoATSExtd_Std` | Extension of the actuator values |
| `NeoAVSExtd_Std` | Extension of the adjustment values, for example their initial values |
| `NeoSignalsExtd_Std` | Extension of the signal list: settings and a shared header, no C file |
| `__NeoI15031Extd` | Shared headers and descriptions of the OBD extensions |
| `__NeoDiaSrv` | Package level: checks that the version fits `NeoDiaBas` |

> [!NOTE]
> The split is not always "handler there, hook here". For service `02` the handler itself is in `NeoI15031Extd_srv2`, and
> `NeoDiaBas` supplies helper functions. If you miss code in one package, open the mirror folder in the other one.

##### Files by role
- **C code**: hook functions, with names that `NeoDiaBas` expects.
- **Headers**: usual suffixes, `_pub.h` for all users, `_prot.h` for neighbours, `_priv.h` for one component only.
- **Descriptions**: `*_neoparvar.xml` for variables and calibration values, `*_confdata.xml` for settings of the services.
- **Compatibility check**: a small configuration file in `__NeoDiaSrv`. Both packages must be exchanged together, and the check
  finds a wrong pair during the build.

##### Configuration and generated output
The package has no folder in `NeoConf`. Its values are with those of the base, in `NeoConf/NeoDiaBas`, or in its own
`*_confdata.xml` files. It has no generator either: the generator of `NeoDiaBas` reads the settings and writes the output for
both packages. Generated files with `extd` in the name belong to this package.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `NeoDiaBas` | Calls of the hook functions |
| In | `neo_DiagAdapt` in `NeoComPtc` | OBD request whose handler is here |
| Out | `NeoDiaBas` | Helper functions, buffer access |
| Out | `NeoDSMBas` | Fault data |
| Out | Other packages | Product data for a response |

##### Scheduling
A hook runs in the context of the service that calls it. For a tester request this is the context of Dcm. The package also has
processes of its own that prepare data for the OBD services, mainly in slow cyclic tasks.

##### AUTOSAR mapping
AUTOSAR has no counterpart. In Dcm, the project part of an OBD service (7.5.3) is configuration plus data functions that Dcm
calls. The hooks here have the same purpose, but they belong to the native services.

##### Related topics
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): how an OBD request finds its handler
- [Architecture Overview](../../../01_Architecture-Overview/README.md): generic and project-specific parts
- [NeoDiaBas](03_NeoDiaBas.md): read this page first
- [NeoDiaApl](02_NeoDiaApl.md): the product side of UDS

#### 4. Elsewhere
Hook functions with a fixed name are a common pattern in embedded libraries; some use weak symbols, so that a default
exists when the project writes nothing.

### Summary Section
<!-- Written by me, from memory, after practising. -->
