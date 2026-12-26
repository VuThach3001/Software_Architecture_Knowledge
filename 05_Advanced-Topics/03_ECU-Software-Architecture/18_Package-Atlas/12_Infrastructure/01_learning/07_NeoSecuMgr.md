---
id: atlas-infrastructure-n-07-neosecumgr
title: "NeoSecuMgr — platform side of the ECU security"
kind: package
packages: [NeoSecuMgr, NeoSecServices, NeoSIA, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_CryptoDriver, section: "7.1.1" }
    - { release: R19-11, document: SRS_CryptoStack, section: "4" }
  code:
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
    - { package: NeoConf, path: "NeoConf/NeoSecuMgr" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSecuMgr — platform side of the ECU security

### Cue Column
- Which security subjects are in this package, and which are in `NeoSecServices` or `NeoSIA`?
- What do the endings `Core` and `Appl` of a folder name tell me?
- Where are the project's files?
- Why does AUTOSAR have no single module for this package?

### Notes Section

#### 1. Essence
Many controllers contain a **hardware security module** (HSM): a small computer of its own that keeps keys
and computes with them. The normal cores ask it for a service through a driver. General topics:
[Crypto Stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md) and
[Secure Boot and Firmware Update](../../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md).

> [!NOTE]
> This page is a map of folders. It says nothing about how a particular build is protected, which functions a
> project selects, or how keys are handled.

#### 2. In the Reference Package

##### Purpose
`NeoSecuMgr` holds the security functions that belong to the platform and not to a communication
protocol: the driver for the HSM, secure boot, secure debug, feature activation and software update.

##### Position
Cluster *Infrastructure*, layer: services. Three packages share the subject of security:

```mermaid
flowchart TB
  A["NeoSIA<br/>immobiliser,<br/>access protection"]
  S["NeoSecServices<br/>AUTOSAR crypto stack,<br/>SecOC, KeyM, IdsM"]
  M["NeoSecuMgr<br/>platform functions<br/>and HSM driver"]
  H["Hardware security<br/>module"]
  D["Diagnostic packages"]
  A --> M
  D --> M
  S --> M
  M --> H
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef hw fill:#e0e0e0,color:#222222
  class A app
  class S,M,D svc
  class H hw
```
*General layering: other packages use the platform functions, and one driver talks to the security hardware. The picture makes no statement about a particular build.*

| You look for | Package |
|---|---|
| Csm, CryIf, Crypto, SecOC, KeyM, IdsM | `NeoSecServices` in [cluster 17](../../17_AUTOSAR-Libraries/README.md) |
| Immobiliser, access protection for memory ranges | `NeoSIA` in [cluster 1](../../01_Application-Supervisor/README.md) |
| HSM driver and platform functions | `NeoSecuMgr` |

##### Folder tree
| Folder group | Role |
|---|---|
| HSM driver folder | Software on the normal cores that talks to the HSM; by far the largest folder |
| `NeoSecuMgr_Init` | Common start of the package |
| `NeoSecuMgr_…Core` | Basic functions, one folder per subject |
| `NeoSecuMgr_…Appl` | Parts closer to the application, one folder per subject |
| `__NeoSecuMgr` | Common header and package-wide switches |

The subjects behind the two name groups are access, debug, feature activation, life cycle, key management,
event logging, software update and version information. Some have both a `Core` and an `Appl` folder. The
name pattern helps in a search: start in `Core` for the mechanism and in `Appl` for its use.

##### Files by role
- **Static C** in almost every folder.
- **Four kinds of headers**, recognised by the ending: `_pub.h` for everybody, `_prot.h` for related modules,
  `_inf.h` for the imports of the module and `_priv.h` for the module itself. Other packages normally
  include the common header of the package or a header of the HSM driver.
- **MemMap templates** (`.h_tpl`): a project copies them and decides about placement.
- **Parameter definitions and Perl generators** for the HSM driver and the update part. The other folders
  are configured with headers.

##### Configuration and generated output
`NeoConf/NeoSecuMgr` repeats the folder structure of the package. There are three kinds of files:

| Kind | Purpose |
|---|---|
| `…_cfg.h`, `…_cfg.c` | Settings and callbacks as C code |
| `…_memmap.h` | Placement of code and data |
| ARXML values | Input for the generators and for other modules |

This is a difference to most basic software in the workspace: a large part of the configuration is C code
and not ARXML. A search for a parameter in the ARXML editor therefore does not find everything.

##### Interfaces in and out
- **In:** calls of diagnostic components, of `NeoSIA`, of `NeoSecServices` and of other packages.
- **Out:** requests to the HSM.

##### Scheduling
The EcuM list calls the init functions. A few cyclic processes in the project's schedule do the regular work.
Their periods and tasks are left out here.

##### AUTOSAR mapping
| AUTOSAR | Relation |
|---|---|
| Crypto Driver (SWS_CryptoDriver 7.1.1) | The standardised driver is in `NeoSecServices`. An HSM driver is the vendor-specific part that such a driver can use |
| Csm, CryIf | Layers above, in `NeoSecServices` |
| Secure boot, secure debug, feature activation | No module of AUTOSAR Classic R19-11; own solutions |
| Software update | Described as a concept, not as one module |

This explains why the package has no AUTOSAR name. It fills the space between the standardised crypto stack
and the hardware.

##### Related topics
- [Security](../../../11_Basic-Software/14_Security/README.md): the mechanisms in general
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): the order of a start

#### 4. Elsewhere
On Arm Cortex-M controllers the open project
[Trusted Firmware-M](https://trustedfirmware-m.readthedocs.io/en/latest/introduction/readme.html) plays a
similar role. It offers crypto, storage, attestation and update services to the normal application. On a
core with TrustZone it runs in the secure state of the same core. It also supports chips with two cores,
where the secure side has a core of its own; that is closer to an HSM.

### Summary Section
<!-- Written by me, from memory, after practising. -->
