---
id: atlas-complex-drivers-n-05-neoinjvlv
title: "NeoInjVlv — from a planned injection to an exact pulse at the injector"
kind: package
packages: [NeoInjVlv, NeoInjHyd, NeoEpm, NeoCDShdG, NeoIoSrv, NeoIoExtDev, Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5" }
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.3.1" }
  code:
    - { package: NeoInjVlv, path: "NeoInjVlv" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoInjVlv_ProgmEner" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoIVH_WupInt" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_ProgInj" }
    - { package: NeoConf, path: "NeoConf/NeoInjVlv" }
    - { package: configuration_output, path: "_neoout/NeoInjVlv_PBCfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoInjVlv — from a planned injection to an exact pulse at the injector

### Cue Column
- Which package decides the start and the duration, and which one makes the pulse?
- Why do some components with the prefix `NeoInjVlv_` live in another package?
- Which hardware gives the moment, and which one gives the current?

### Notes Section

#### 1. Essence
An injector is a fast valve. A small error in its opening time changes the fuel quantity at once. The start must fit the crank angle, and the end must
fit a time. General topic:
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoInjVlv` takes planned injections from the application, brings them into the right order and creates the pulses. It also measures the pulses
and gives the results back.

| Question | Answer |
|---|---|
| Why no standard MCAL driver? | Every pulse is different and is planned for a crank angle. Its duration can be fixed shortly before the start. No standard driver offers this |
| Which hardware part does it own? | The timer channels of the injector signals, and the converter and DMA channels for the measurement |
| Who gives it its set points? | `NeoInjHyd`: start angle and type of each injection, and the duration |

##### Position
Cluster *Complex Drivers*, at the end of the fuel path.

```mermaid
flowchart TB
  HYD["NeoInjHyd<br/>start and duration"]
  EPM["NeoEpm<br/>angle and speed"]
  INJ["NeoInjVlv<br/>order, interrupts, measurement"]
  LIB["NeoCDShdG<br/>event lists"]
  SRV["NeoIoSrv<br/>service for the sequencer chip"]
  MCAL["Mcal<br/>timer, converter, DMA"]
  EXT["NeoIoExtDev<br/>injector module"]
  HYD -->|"plan"| INJ
  INJ -->|"duration, please"| HYD
  INJ --> EPM
  INJ --> LIB --> MCAL
  INJ --> MCAL
  INJ -->|"current profile"| SRV --> EXT
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class HYD app
  class INJ,EPM,LIB cdd
  class SRV,EXT ecu
  class MCAL mcal
```
*The driver asks the application a second time. The duration then uses the newest fuel pressure.*

##### Folder tree
| Group | Role | Open it when you ask |
|---|---|---|
| `NeoInjVlv_ProgmEner` | Entry for the application: takes a planned injection | Did the plan arrive? |
| `NeoInjVlv_Sched` and other `NeoInjVlv_*` folders | Preparation, scheduling, corrections, measurement, monitoring | Which time was calculated for the pulse? |
| `NeoIVH_*` | Interrupts: next injection (`NeoIVH_ProgSOIInt`), wake-up (`NeoIVH_WupInt`), setup (`NeoIVH_SetupInjInt`), end (`NeoIVH_EoEInt`) | Which step of the pulse is late? |
| `NeoIVActr_*` | Measurement, evaluation and control of the injector movement | How are measured signals evaluated? |
| Folders with `Ps` in the name, for example `NeoInjVlvPs*` | Library and diagnosis of the output stage | How does the current profile get to the chip? |
| Folders with two underscores | Common headers, manifest and build scripts | Who generates `NeoInjVlv_PBCfg.c`? |

> [!NOTE]
> The prefix can mislead. `NeoInjVlv_ProgInj`, `NeoInjVlv_CalcET` and some more folders with this prefix are in `NeoInjHyd`. They belong
> to the application and are the other side of the interface.

##### Files by role
- **C files**: mostly one per component. The files of `NeoIVH_*` contain the interrupts of a pulse.
- **Build scripts**: a manifest (`.neobam`), Perl scripts, templates and a parameter definition.
- **Descriptions**: component description and default calibration in XML.

##### Configuration and generated output
| What | Where |
|---|---|
| Injector signals and measurement channels | Values file in `NeoConf/NeoInjVlv` |
| Fixed switches | A header in the same folder |
| Requests to `neo_Gtm`, `neo_AdcDs`, `neo_Dma`, `Port` | Forwarded by the build scripts |
| Current profile of the chip | `NeoConf/NeoIoExtDev`, injector module |

Output in `_neoout`: `NeoInjVlv_PBCfg.c` and `.h`, a component description and a header for the diagnosis.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `NeoInjHyd` | Planned injection |
| Calls | `NeoInjHyd` | Final duration, shortly before the pulse |
| Out | `NeoInjHyd` and other application packages | Measured values, state |
| Calls | `NeoEpm` | Angle and time conversion |
| Calls | `NeoCDShdG`, `neo_Gtm` | Pulses |
| Calls | Service for the sequencer chip in `NeoIoSrv` | Current profile, diagnosis |

##### Scheduling
| Work | Context |
|---|---|
| Store the plan | Engine-synchronous tasks, called from `NeoInjHyd` |
| Program a pulse, evaluate its end | Interrupts of the driver |
| Corrections, measurement, monitoring | Periodic tasks |

##### AUTOSAR mapping
The guideline names special interrupts and timing as reasons for a complex driver (5). The package uses the vendor timer driver `neo_Gtm` and the
fast converter driver `neo_AdcDs` for the pulses and their measurement. The guideline prefers the standard MCAL, but accepts
other ways for special needs such as real time (7.3.1).

##### Related topics
- [Complex Drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): the way of one pulse through all interrupts
- [Fuel and Injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md): where quantity, start and duration come from
- [NeoEpm](03_NeoEpm.md) and [NeoCDShdG](01_NeoCDShdG.md): the two helpers in this cluster

#### 4. Elsewhere
A separate driver chip that gets its commands over a serial link can take over most of this work, but then the software has less control over each pulse.

### Summary Section
<!-- Written by me, from memory, after practising. -->
