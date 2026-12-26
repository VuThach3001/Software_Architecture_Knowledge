---
id: atlas-combustion-system-n-03-neoglwsys
title: "NeoGlwSys — control and device part of the glow system"
kind: package
packages: [NeoGlwSys, NeoCoEng, NeoEngStrt, NeoTDev, NeoElDev]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.3" }
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoGlwSys, path: "NeoGlwSys/__NeoGlwSys" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_StM" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_PwrCtl" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_ActrCtl" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwPlg_DD" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwPlg_HwDrvr" }
status: reviewed
---

# Cornell Notes

## Topic: NeoGlwSys — control and device part of the glow system

### Cue Column
- What is the difference between the names `NeoGlwCtl` and `NeoGlwPlg`?
- Which component decides the phase, and which one the power?
- Which component connects the control part with the device part?
- Which part do I open for a wrong lamp and which one for a wrong output signal?

### Notes Section

#### 1. Essence
A diesel engine ignites its fuel only by the heat of compressed air. In a cold engine this heat can be too low. A
**glow plug** is an electrical heater in the combustion chamber. It helps before the start, during the start, and for
a short time after it. The last phase makes the combustion quieter and cleaner.
General topic: [Combustion](../../../12_Application-Software/04_Combustion/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoGlwSys` contains everything for the glow system in one package: the decision when to glow, the request for the
power, the output signal and the diagnosis.

It has two halves with different names. `NeoGlwCtl` is the **control part** and `NeoGlwPlg` is the **device part**.
When you know this border, you know the package. The times and temperatures of a product are not on this page.

##### Position
Cluster *Combustion System*. Most device functions are in the cluster *Device Encapsulation*. Here the device part
stays together with its control.

```mermaid
flowchart TB
    IN["Temperature, battery voltage,<br/>engine state"] --> STM["NeoGlwCtl_StM:<br/>phase"]
    STM --> PWR["NeoGlwCtl_PwrCtl:<br/>requested power"]
    PWR --> ACT["NeoGlwCtl_ActrCtl:<br/>hand over, lamp"]
    ACT --> LMP["Lamp request"]
    ACT --> DD["NeoGlwPlg_DD:<br/>output driver"]
    DD --> OUT["IO services or<br/>NeoGlwPlg_HwDrvr"]
    OUT --> EL["Glow electronics<br/>and plugs"]
    EL -->|"feedback"| DIG["NeoGlwPlg_DD_DigIn:<br/>feedback, diagnosis"]
    DIG --> DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef hw fill:#ffd6d6,color:#3f1717
    classDef svc fill:#e6d9ff,color:#302448
    class IN,STM,PWR,ACT,LMP,DD,DIG app
    class OUT ecu
    class EL hw
    class DSM svc
```
*Upper half: the control part. From the output driver down: the device part.*

##### Folder tree
| Folder | Part | Role |
|---|---|---|
| `NeoGlwCtl_StM` | Control | State machine. It decides the phase of glowing |
| `NeoGlwCtl_PwrCtl` | Control | Forms the request for the glow plugs in each phase |
| `NeoGlwCtl_ActrCtl` | Control | Hands the request over to the device part, and controls the lamp |
| `NeoGlwPlg_DD` | Device | Output driver. It turns the request into a signal |
| `NeoGlwPlg_DD_DigIn` | Device | Feedback and diagnosis |
| `NeoGlwPlg_HwDrvr` | Device | Driver close to the hardware |
| Axis-point folder | Control | Sizes of curves and maps |
| `__NeoGlwSys` | Both | Shared headers for each half and for the whole package |

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). In addition:

- Configuration files of the device part request resources from other packages, such as an output channel and entries in
  the fault memory.
- `*_neospecdata.xml` and `*_neospecdoc.xml` describe values that a workshop tester can read or adjust.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. System constants fit the package to the glow
electronics of a project when the software is built. They select parts of the device part, but also parts of the power
request. So check both halves after such a change.

The request for an output channel is made here, but the channel itself is configured in the IO services. If the signal
never reaches the pin, check both ends.

##### Interfaces in and out
- **In**: temperatures from `NeoTDev`, battery voltage from `NeoElDev`, ambient pressure from `NeoAirSnsr`, engine
  speed from `NeoEpm`, states of the engine and of the start from `NeoCoEng` and `NeoEngStrt`.
- **Out**: the remaining time before the start, for the coordination of the engine in `NeoCoEng`.
- **Out**: the lamp request and the state of glowing, for other functions.
- **Out**: results of the diagnosis, for the fault management.

##### Scheduling
All parts are periodic. Some run in a fast and some in a slow task. Nothing follows the crank angle, because the glow
system must work while the engine stands still.

##### AUTOSAR mapping
AUTOSAR describes a general pattern of layers for sensors and actuators (TR_AIDesignPatternsCatalogue 3.4). It says
nothing about a glow system, but it helps to compare: there, too, functions close to the device have their own layers.
Common inputs, such as the engine temperature and the battery voltage,
have application interfaces in AUTOSAR (EXP_AIPowertrain 5.3.3). The glow control itself is not standardised.

##### Related topics
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): why a cold engine needs help
- [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md): the start of the engine
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md): output signals and channels
- [Device encapsulation packages](../../08_Device-Encapsulation/README.md): the usual place of device functions

#### 4. Elsewhere
A simple glow system is a relay with a timer. Other engines heat the intake air instead of the combustion chamber.

### Summary Section
<!-- Written by me, from memory, after practising. -->
