---
id: atlas-complex-drivers-n-02-neodoscpt
title: "NeoDosCpt — drivers for the actuators of a dosing system"
kind: package
packages: [NeoDosCpt, NeoDnoxCtl, NeoSCRDev, NeoCDShdG, NeoDEDia, NeoIoExtDev, NeoIoSrv, Mcal, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5" }
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.3.1" }
  code:
    - { package: NeoDosCpt, path: "NeoDosCpt" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUDosVlv_DD" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUDosVlv_VD" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUDosVlv_HD" }
    - { package: NeoConf, path: "NeoConf/NeoDosCpt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDosCpt — drivers for the actuators of a dosing system

### Cue Column
- Where does the control of the dosing end, and where does the driver begin?
- Which layer calculates, which one starts a pulse and which one touches the hardware?
- Which other modules get configuration from this package?

### Notes Section

#### 1. Essence
Exhaust after-treatment with a reducing agent needs a dosing system: a pump brings a liquid to the exhaust pipe and a valve
sprays it. Many such actuators are coils with a moving part, so their drivers control and measure a current. General topic:
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDosCpt` turns requests of the dosing control into electrical pulses. It also measures the current of the actuators and gives
the results back. It does not decide how much is dosed. A project chooses which actuators it has.

| Question | Answer |
|---|---|
| Why no standard MCAL driver? | A pulse has several phases, and the current must be sampled at exact moments. Timer, converter and DMA must work together |
| Which hardware part does it own? | The timer channels, pins, DMA channels and output stages of its actuators |
| Who gives it its set points? | The control of the dosing system, `NeoDnoxCtl` |

##### Position
Cluster *Complex Drivers*. The application above sends requests and gets measured results back.

```mermaid
flowchart TB
  CTL["NeoDnoxCtl<br/>dosing control"]
  SEN["NeoSCRDev<br/>sensors"]
  DOS["NeoDosCpt<br/>dosing drivers"]
  LIB["NeoCDShdG<br/>event lists"]
  DIA["NeoDEDia<br/>fault judgement"]
  MCAL["Mcal<br/>timer, converter, DMA"]
  STG["Output stages"]
  CTL -->|"requests"| DOS
  DOS -->|"results"| CTL
  SEN -->|"measured values"| DOS
  DOS --> LIB
  DOS --> DIA
  DOS --> MCAL
  LIB --> MCAL
  MCAL --> STG
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class CTL,SEN app
  class DOS,LIB cdd
  class DIA ecu
  class MCAL,STG mcal
```
*The line between application and driver is the request. Everything below it is about time and current.*

##### Folder tree
| Group | Role | Open it when you ask |
|---|---|---|
| `NeoUDosVlv_DD` | Device layer of the valve driver: mode, start of a pulse | Why does a pulse start or not? |
| `NeoUDosVlv_VD` | Value layer: evaluates the current, calculates the actuation time | Where does the length of a pulse come from? |
| `NeoUDosVlv_HD` | Hardware layer: timer events, current samples, interrupts | Who writes the pulse? |
| Pump families | The same idea: components for the request and the measurement, and a hardware layer that ends in `_Hd` | How is a pump switched and measured? |
| Folders that end in `_ElecDiag` | Electrical diagnosis of each family | Who evaluates the output stage? |
| Folders with two underscores | Common headers and the build scripts of each family | Who generates the headers in `_neoout`? |

##### Files by role
- **C files**: one or a few per component. The hardware layers contain the interrupts.
- **Build scripts**: per family one manifest (`.neobam`), a Perl script and a template for a header.
- **Descriptions**: component description and default calibration in XML.

##### Configuration and generated output
A complex driver of this kind needs hardware that belongs to other modules. The files in `NeoConf/NeoDosCpt` therefore hold own settings and values **for the neighbours**. A family asks only for what it needs:

| Neighbour | What the file asks for |
|---|---|
| `Port` | Pins |
| `neo_Gtm` | Timer channels and interrupts |
| `neo_Dma` | Channels that copy the current samples |
| `neo_IoSigAdc` in `NeoIoSrv` | Analog signals |
| Chip driver in `NeoIoExtDev` | Output stages that are reserved for a complex driver |

Output in `_neoout`: one header per family that ends in `_auto_conf.h`, and a report. The other results appear in the tables of the neighbours.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `NeoDnoxCtl` | Operating mode and requested actuation |
| In | `NeoSCRDev` | Values of the sensors in the dosing system |
| Out | `NeoDnoxCtl`, `NeoSCRDev` | State and measured results |
| Calls | `NeoCDShdG` | Pulses with a special shape |
| Calls | `neo_Gtm`, `neo_AdcDs`, `Adc`, `neo_Dma` in `Mcal` | PWM channels, current samples |
| Calls | `NeoDEDia` | Evaluation of power-stage errors in the pump families. The valve driver has its own component for this |

##### Scheduling
| Work | Context |
|---|---|
| Evaluate the last pulse, plan the next one | Periodic tasks |
| Write a pulse of the valve | Interrupts of the hardware layer |
| Collect current samples | DMA, without the CPU |

##### AUTOSAR mapping
The package is a complex driver: it has special timing needs, and it uses special hardware functions (guideline 5). Its functions are described as
application components, not with the component type for complex drivers. It uses the vendor timer driver, which is not a standard MCAL module.
The guideline accepts such ways for special needs such as real time (7.3.1).

##### Related topics
- [Complex Drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): layers of a valve driver, peak and hold current
- [Exhaust Aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md): the application above
- [NeoCDShdG](01_NeoCDShdG.md): the timer library
- [IO Services](../../13_IO-Services/README.md): reserved output stages and fault judgement

#### 4. Elsewhere
An integrated driver chip for solenoids can create the current phases itself, and the software then only starts the pulse and reads the result.

### Summary Section
<!-- Written by me, from memory, after practising. -->
