---
id: atlas-autosar-libraries-n-02-neosecservices
title: "NeoSecServices — the AUTOSAR security modules"
kind: package
packages: [NeoSecServices, NeoSecuMgr, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CryptoServiceManager, section: "1" }
    - { release: R19-11, document: SWS_CryptoInterface, section: "1" }
    - { release: R19-11, document: SWS_CryptoDriver, section: "1" }
    - { release: R19-11, document: SWS_SecureOnboardCommunication, section: "1, 5.1" }
    - { release: R19-11, document: SWS_KeyManager, section: "1" }
    - { release: R20-11, document: SWS_IntrusionDetectionSystemManager, section: "1" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices" }
    - { package: NeoSecServices, path: "NeoSecServices/Csm" }
    - { package: NeoSecServices, path: "NeoSecServices/SecOC" }
    - { package: NeoConf, path: "NeoConf/NeoSecServices" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSecServices — the AUTOSAR security modules

### Cue Column
- Which three modules form the crypto stack, and in which order does a request pass them?
- Which security subject is *not* in this package?
- Which modules are generated, and which contain ready C code?
- Why does a secured message also change the configuration of the crypto stack?

### Notes Section

#### 1. Essence
AUTOSAR splits cryptography into three layers. A caller asks for a **job** at the service manager (`Csm`). An
interface (`CryIf`) finds the right driver. A **crypto driver** calculates, in software or with a hardware security module (HSM).
Other modules use this stack, for example to authenticate messages. General topic:
[Crypto Stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSecServices` collects the security modules that have an AUTOSAR specification: the crypto stack, secure on-board
communication, the key manager and the intrusion detection manager. This page shows the structure only. It makes no
statement about how a particular build is protected.

##### Position
Cluster *AUTOSAR Libraries*, layer library. This is an ordering of the atlas. In the AUTOSAR model the modules belong to
several layers.

```mermaid
flowchart TB
  P["PDU Router"] --- S["SecOC<br/>secured messages"]
  K["KeyM<br/>keys, certificates"] --> C["Csm<br/>jobs"]
  S --> C
  I["IdsM<br/>security events"]
  C --> F["CryIf<br/>finds the driver"]
  F --> D1["Driver for<br/>an HSM"]
  F --> D2["Driver in<br/>software"]
  D2 --> L["Crypto library"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef drv fill:#ffd6d6,color:#512321
  classDef oth fill:#e0e0e0,color:#222222
  class S,K,C,I srv
  class F ecu
  class D1,D2,L drv
  class P oth
```
*SecOC and KeyM are users of the crypto stack. IdsM stands beside it: it collects events and does not need a driver for that.*

##### Folder tree
| Module folder | Role |
|---|---|
| `Csm` | Service manager: jobs, queues, callbacks |
| `CryIf` | Interface: from a channel to a driver |
| `Crypto` | Common part of the drivers: parameter definition, general types, forwarder |
| `neo_CryptoHSM` | Driver in front of a hardware security module |
| `neo_CryptoCCL` | Driver that calculates in software |
| `neo_CCL` | The software crypto library below this driver |
| `SecOC` | Secure on-board communication |
| `KeyM` | Key manager |
| `IdsM` | Intrusion detection system manager |

##### Files by role
The modules use three different techniques. This tells you where to read:

| Technique | Modules | Read |
|---|---|---|
| Xpand templates (`*.xpt`), helpers (`*.ext`), rules (`*.chk`) | `Csm`, `CryIf`, `SecOC`, both drivers | The generated C file, then its template |
| Java classes and FreeMarker templates (`*.ftl`) | `KeyM`, generated part of `IdsM` | The same |
| Ready C code | `neo_CCL`, most of `IdsM` | The source in the package |

Each module with a configuration has a build manifest (`*.neobam`) and a parameter definition. The two drivers share the
definition in `Crypto`.

##### Configuration and generated output
- **Project values:** `NeoConf/NeoSecServices`, one folder per module.
- **Files that a project must complete:** headers that start as a template (`*.h_tpl`) in the package. Some of them, for example
  `*_Cfg_SchM.h`, connect the module with the locks of the platform. The filled version is in `NeoConf`.
- **Values that a tool adds:** the forwarder of `SecOC` creates the matching entries in `Csm`, `CryIf` and the driver, if the
  project has not written them by hand. So a secured message can be described once.
- **Output:** C files and headers in `_neoout`, component descriptions for the RTE, and a report per module.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In and out | PDU Router | Messages on their way through `SecOC`. `IdsM` can send its reports there |
| In | Software components, through the RTE | Jobs of `Csm`, functions of `KeyM`, security events for `IdsM` |
| Out | HSM driver of the platform, in `NeoSecuMgr` | Requests of the hardware crypto driver |
| Out | A component that manages freshness | Freshness values for `SecOC`. AUTOSAR places this component outside the module |
| At build time | Network description | The messages that a project secures |

##### Scheduling
`Csm`, `SecOC`, `KeyM` and `IdsM` define cyclic main functions. A project places the ones it needs in tasks. Synchronous crypto jobs run
in the context of the caller.

##### AUTOSAR mapping
| AUTOSAR module | Folder | Specification |
|---|---|---|
| Crypto Service Manager | `Csm` | SWS_CryptoServiceManager |
| Crypto Interface | `CryIf` | SWS_CryptoInterface |
| Crypto Driver | `Crypto` and the two driver folders | SWS_CryptoDriver |
| Secure Onboard Communication | `SecOC` | SWS_SecureOnboardCommunication |
| Key Manager | `KeyM` | SWS_KeyManager |
| Intrusion Detection System Manager | `IdsM` | From release R20-11 |

Secure boot, secure debug, feature activation and software update have no AUTOSAR Classic module in R19-11. They are in `NeoSecuMgr`.

##### Related topics
- [Security](../../../11_Basic-Software/14_Security/README.md): all security packages together
- [Protected Communication](../../../11_Basic-Software/07_Protected-Communication/README.md): the build of `SecOC`
- [Infrastructure](../../12_Infrastructure/README.md): the cluster of `NeoSecuMgr`

#### 4. Elsewhere
On a system with a general-purpose operating system, a crypto library with a provider interface plays the role of `Csm` and `CryIf`.

### Summary Section
<!-- Written by me, from memory, after practising. -->
