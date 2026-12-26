---
id: atlas-complex-drivers-n-04-neoesvlv
title: "NeoESVlv — a valve driver that learns the switching times of its valve"
kind: package
packages: [NeoESVlv, NeoFlSply, NeoEpm, NeoCDShdG, NeoIoSrv, NeoIoExtDev, Mcal, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5" }
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.4" }
  code:
    - { package: NeoESVlv, path: "NeoESVlv" }
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVSys_CtrlSt" }
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVPs_Hw" }
    - { package: NeoConf, path: "NeoConf/NeoESVlv" }
status: reviewed
---

# Cornell Notes

## Topic: NeoESVlv — a valve driver that learns the switching times of its valve

### Cue Column
- What does a driver learn when it adapts to its valve?
- Which folder group calculates, which one learns and which one switches?
- Why does the valve driver talk to two different hardware parts?

### Notes Section

#### 1. Essence
A **solenoid valve** moves a little later than its electrical pulse starts. This delay depends on voltage and temperature, and it is
different for each valve and age. A driver that must be exact measures the delay and remembers it: this is **adaptation**. General topic:
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
The name says only "electric solenoid valve", but `NeoESVlv` is not a driver for any valve. It serves a solenoid valve of the
high-pressure fuel supply. It turns a request into a pulse, switches the valve and learns its switching times. A project chooses
if it has such a valve.

| Question | Answer |
|---|---|
| Why no standard MCAL driver? | The pulses follow the engine, and the phases of a pulse need different current. A PWM driver knows only period and duty |
| Which hardware part does it own? | The timer channels and pins of the valve. The current is shaped by an external sequencer chip |
| Who gives it its set points? | The rail pressure control of the application |

##### Position
Cluster *Complex Drivers*. Above it is the pressure control of the application, below it are two hardware parts.

```mermaid
flowchart TB
  CTL["Rail pressure control<br/>request"]
  FLS["NeoFlSply<br/>measured values"]
  ESV["NeoESVlv<br/>calculate, switch, learn"]
  EPM["NeoEpm<br/>angle and speed"]
  LIB["NeoCDShdG<br/>event lists"]
  SRV["NeoIoSrv<br/>service for the sequencer chip"]
  GTM["Mcal<br/>neo_Gtm"]
  EXT["NeoIoExtDev<br/>module for this valve"]
  CTL --> ESV
  FLS --> ESV
  ESV --> EPM
  ESV --> LIB --> GTM
  ESV -->|"current profile"| SRV --> EXT
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class CTL,FLS app
  class ESV,EPM,LIB cdd
  class SRV,EXT ecu
  class GTM mcal
```
*Two ways lead down. The timer gives the moment, the sequencer chip gives the shape of the current.*

##### Folder tree
| Group | Role | Open it when you ask |
|---|---|---|
| `NeoESVSys_*` | System part: calculates the next pulse. The sequence is in `NeoESVSys_CtrlSt` | Which values does the next pulse get? |
| `NeoESVAdpn_*` | Adaptation: learns properties of the valve | Why does the pulse change over the life of the valve? |
| `NeoESVPs_*` | Power stage: device layer, timer part (`NeoESVPs_Hw`), communication with the chip, diagnosis | Who writes the pulse? Who talks to the chip? |
| Library and global definitions | Conversion between angle and time, common types | Which conversions do the groups share? |

##### Files by role
- **C files**: mostly one per component. Only `NeoESVPs_Hw` contains interrupts.
- **Headers**: mostly one per component, in some folders also a private one.
- **Descriptions**: component description, documentation and default calibration in XML.
- There is no build action manifest. The package has no generator.

##### Configuration and generated output
| What | Where |
|---|---|
| Timer channels and pins | A values file in `NeoConf/NeoESVlv`, written for `neo_Gtm` and `Port` |
| Fixed values of the power stage | Headers with `_conf` in the name in the same folder, written by hand |
| Current profile of the chip | `NeoConf/NeoIoExtDev`, module for this valve |
| Generated output | None of its own. See the timer tables of `Mcal` |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Rail pressure control of the application | Request for the valve |
| In | `NeoFlSply` | Measured values of the fuel supply |
| In | `NeoEpm` | Speed, state of the synchronisation, angle conversion |
| Calls | `NeoCDShdG` | Event list of a pulse |
| Calls | Service for the sequencer chip in `NeoIoSrv` | Writes the current profile, reads back measured times |

Other actuators of the fuel supply have their drivers in `NeoFlSply`. An actuator that needs only a PWM signal does not need a complex
driver.

##### Scheduling
| Work | Context |
|---|---|
| Calculate the next pulse, learn from the last one | Periodic task |
| Write the pulse, handle its end | Interrupts of the timer part |
| Diagnosis and communication with the chip | Slower periodic tasks |

##### AUTOSAR mapping
The package is a complex driver because of its special timing (guideline 5). Calculation and interrupts can run on different cores. The guideline allows
this for the internal communication of a driver, with a master and satellites (7.4).

##### Related topics
- [Complex Drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): the steps of an adaptation, and how a task and an interrupt share data
- [Fuel and Injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md): rail pressure and its actuators
- [NeoCDShdG](01_NeoCDShdG.md) and [NeoIoExtDev](../../13_IO-Services/README.md): the two ways down

#### 4. Elsewhere
A driver without adaptation can leave the correction to the pressure controller, but then each change of the operating point starts with an error.

### Summary Section
<!-- Written by me, from memory, after practising. -->
