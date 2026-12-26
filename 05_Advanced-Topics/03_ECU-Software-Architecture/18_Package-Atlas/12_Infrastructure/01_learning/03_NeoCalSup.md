---
id: atlas-infrastructure-n-03-neocalsup
title: "NeoCalSup — calibration support behind the tool access"
kind: package
packages: [NeoCalSup, NeoConf, NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_XCP, section: "1" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3.4, 4.2.9.3.5, 4.9" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Eec" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Svbb" }
    - { package: NeoConf, path: "NeoConf/NeoCalSup" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCalSup — calibration support behind the tool access

### Cue Column
- What does this package do that an XCP module does not?
- Which module owns the overlay RAM, and which one uses it?
- What separates a service-based bypass from a hooks-based bypass?
- Which module folders share one configuration folder?
- How do I find out which variant of the code is used?

### Notes Section

#### 1. Essence
A calibration engineer measures values, changes constants and tries new functions on a running
ECU. AUTOSAR covers the way in with the XCP module. What happens behind this access depends on the
hardware, and the standard leaves it open. General topic:
[Measurement and Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCalSup` is the part behind the access. It has four jobs:

1. **Emulation:** let the application read changed constants from RAM, although its code reads flash.
2. **Measurement tables:** collect values for an emulation probe.
3. **Bypass:** replace the result of a function by the result of a prototype.
4. **Wake-up:** keep the ECU usable for calibration while the engine is off.

It contains no calibration data. The parameters belong to the packages that use them.

##### Position
Cluster *Infrastructure*, layer: services. In practice most modules behave like complex drivers,
because they work directly with memory hardware.

```mermaid
flowchart TB
  X["XCP module<br/>in NeoComPtc"] --> D["neo_Dme<br/>redirection"]
  P["Probe driver"] --> O["Overlay hardware"]
  D --> O
  E["neo_Eec<br/>overlay RAM"] --> D
  T["neo_Distab<br/>tables"] --> P
  S["neo_Svbb<br/>bypass"] --> T
  S --> X
  W["neo_CalWup<br/>wake-up"] --> X
  classDef own fill:#fff3b0,color:#4a4010
  classDef svc fill:#e6d9ff,color:#302448
  classDef hw fill:#ffd6d6,color:#512321
  class D,P,E,T,S,W own
  class X svc
  class O hw
```
*Yellow boxes belong to `NeoCalSup`. The XCP module does not: it is a neighbour that uses the redirection.*

##### Folder tree
| Module folder | Role |
|---|---|
| `neo_Dme` | Serves write requests and redirects flash blocks to RAM |
| `neo_Eec` | Prepares, checks and shares out the overlay RAM |
| probe driver | Works with an emulation probe |
| `neo_Distab` | Copies measured values into tables for the probe |
| `neo_Svbb` | Common part of the bypass |
| `neo_SvbbProbe`, `neo_SvbbXcp`, `neo_SvbbInt`, `neo_SvbbHookTool` | Add-ons: bypass over the probe, over XCP, inside the ECU, by a hook tool |
| `neo_BypAdapt` | Maps the names of an older bypass interface to the new ones |
| `neo_CalWup` | Calibration wake-up |
| `__NeoCalSup` | Package data only |

##### Files by role
- **Static C** for several chip families and access paths. The configuration selects a part of it.
- **Generators:** Java with templates in every main module. The four bypass add-ons have none; the
  generator of `neo_Svbb` works for them.
- **Descriptions:** parameter definitions and BSW module descriptions, with memory classes in a file
  of their own.

> [!NOTE]
> A function in this package is no proof that it runs. Read the generated header next to the source.

##### Configuration and generated output
Values are in `NeoConf/NeoCalSup/<module>`. The add-ons have no folder of their own, because the
configuration of `neo_Svbb` covers them. Some folders also hold C files with callbacks, where the
project decides something that the generic code cannot know.

In `_neoout` each module has a configuration header. The bypass modules also write:
- a header that wraps the selected processes (service points)
- a header that gives the hook macros their meaning
- text reports, which are the fastest way to see the selection

##### Interfaces in and out
- **In:** requests of the XCP module to `neo_Dme`; writes of a probe; intervention macros that
  application components contain through the header of `neo_BypAdapt`.
- **Out:** the overlay hardware; the wrapped processes; events for the XCP module.

Three subjects are easy to mix up:

| Subject | Where | What it does |
|---|---|---|
| XCP module | [NeoComPtc](../../11_Communication-Stack/README.md) | Speaks the protocol with the tool. It is a *client* of `neo_Dme` |
| Service-based bypass | `neo_Svbb` and an add-on | Wraps a whole process and can wait for the answer. The result is used in the same cycle |
| Hooks-based bypass | Intervention points or a hook tool, with the hook functions of `neo_Svbb` | Replaces one value at one place. It uses the answer of the cycle before |

Access protection is a separate subject and not covered here.

##### Scheduling
The package takes part in the normal schedule:
- one-time steps in the start-up code of the cores and in the EcuM list
- a background task that copies blocks for `neo_Dme` in small steps
- a small cyclic process per core that keeps the data cache in step
- end hooks of periodic tasks and engine-synchronous processes for measurement tables

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Xcp (SWS_XCP) | Not here, but in `NeoComPtc` |
| Emulation of calibration data (SWS_RTE 4.2.9.3.4) | `neo_Dme`, `neo_Eec`: redirection by overlay hardware |
| Bypass support (SWS_RTE 4.9) | `neo_Svbb`: a wrapper made by its own generator, not by the RTE |

##### Related topics
- [Calibration and Measurement](../../../11_Basic-Software/15_Calibration-and-Measurement/README.md): each module in detail
- [Transport and Measurement Protocols](../../../11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md): XCP
- [Post-build](../../../07_Post-Build/README.md): the A2L file

#### 4. Elsewhere
AUTOSAR also describes ways without overlay hardware (SWS_RTE 4.2.9.3.5). In the simplest one the
parameters lie in initialised RAM. This needs no overlay driver, but RAM for every parameter,
changed or not.

### Summary Section
<!-- Written by me, from memory, after practising. -->
