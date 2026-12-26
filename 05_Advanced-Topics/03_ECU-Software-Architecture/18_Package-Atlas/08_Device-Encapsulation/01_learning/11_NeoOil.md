---
id: atlas-device-encapsulation-n-11-neooil
title: "NeoOil — oil pressure, oil level and the pressure control"
kind: package
packages: [NeoOil, NeoTDev, NeoEngM, NeoConf, NeoDELib]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoOil, path: "NeoOil/NeoOilP_DD" }
    - { package: NeoOil, path: "NeoOil/NeoOilP_VD" }
    - { package: NeoOil, path: "NeoOil/NeoOilCmbdSen_DD" }
    - { package: NeoOil, path: "NeoOil/NeoOilLvl_VD" }
    - { package: NeoOil, path: "NeoOil/NeoOilPCtl_DesOilP" }
    - { package: NeoOil, path: "NeoOil/NeoOilPCtl_PidCtrl" }
    - { package: NeoOil, path: "NeoOil/NeoOilPCtl_CoorrPrioEnerVal" }
    - { package: NeoConf, path: "NeoConf/NeoOil" }
status: reviewed
---

# Cornell Notes

## Topic: NeoOil — oil pressure, oil level and the pressure control

### Cue Column
- Why is this package more than a set of sensors?
- What are the steps from wanted pressure to pump command?
- Which part of the package depends on the hardware?
- Where is the oil temperature?
- Which package decides about an oil change?

### Notes Section

#### 1. Essence
The oil lubricates and cools the engine. A pump that is controlled electrically gives only as much pressure as the
engine needs, and this saves energy. For this the controller needs the measured pressure, the oil temperature and a
**set point**.
General topic: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoOil` has two jobs, and this makes it different from the other packages of the cluster:

1. **Sensors**: oil pressure, and a combined sensor for the oil level and the temperature.
2. **Control**: the control of the oil pressure, from the set point to the command for the pump.

The *quality* of the oil and service intervals are not here. They belong to `NeoEngM`. The general oil temperature is
in `NeoTDev`.

##### Position
Cluster *Device Encapsulation*. The control loop is closed inside the package.

```mermaid
flowchart LR
    SNS["Pressure sensor"] --> PD["NeoOilP_DD<br/>NeoOilP_VD"]
    T["NeoTDev:<br/>oil temperature"] --> DES["NeoOilPCtl_DesOilP<br/>set point"]
    DES --> CHK["NeoOilPCtl_DeChk<br/>deviation"]
    PD --> CHK
    CHK --> PID["NeoOilPCtl_PidCtrl"]
    DES --> PRE["NeoOilPCtl_PreCtrl<br/>feedforward"]
    PRE --> PID
    PID --> CO["NeoOilPCtl_<br/>CoorrPrioEnerVal"]
    CO --> ACT["Actuator device<br/>of the pump"]
    LVL["Level sensor"] --> LD["NeoOilCmbdSen_DD<br/>NeoOilLvl_VD"]
    LD --> EM["NeoEngM"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef mcal fill:#ffd6d6,color:#512321
    class PD,T,DES,CHK,PID,PRE,CO,ACT,LD,EM app
    class SNS,LVL mcal
```
*Upper part: the closed loop of the oil pressure. Lower part: the oil level, a pure sensor chain.*

##### Folder tree
| Folder or group | Role |
|---|---|
| `NeoOilP_DD`, `NeoOilP_VD` | Pressure of the oil: measured value, then checked value |
| `NeoOilCmbdSen_DD` with a hardware library | Driver part of the combined sensor for level and temperature |
| `NeoOilLvl_VD` | Provides the oil level |
| `NeoOilPCtl_DesOilP` | Forms the set point of the pressure |
| `NeoOilPCtl_DeChk` | Forms the control deviation |
| `NeoOilPCtl_PreCtrl`, `NeoOilPCtl_PidCtrl` | Feedforward and controller |
| `NeoOilPCtl_CoorrPrioEnerVal` | Chooses the final pump command by priority |
| More `NeoOilPCtl_` folders | Start, emergency operation, workshop test, diagnosis, signals for the driver |
| `__` folders | Shared headers and data |

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern), with one exception. The hardware
library of the combined sensor contains a small **program for the timer module** of the microcontroller. The timer
measures the signal without the CPU. This part depends on the hardware, which is rare for an application package.

##### Configuration and generated output
`NeoConf/NeoOil` exists, and it is also about hardware. It configures the port pin and the timer input of the combined
sensor. Everything else is calibration data. The driver of the pump can be a standard actuator. Then it is an entry in
`NeoConf/NeoDELib`, and its generated code is in `_neoout`.

##### Interfaces in and out
- **In**: the raw data of the sensors, oil and coolant temperature from `NeoTDev`, engine speed, torque and engine
  state.
- **Out**: pressure and level for `NeoEngM`, `NeoTDev` and others, and the command for the pump.
- **Service**: workshop tests of `NeoComEOL` can ask for a pump command.

##### Scheduling
The pressure path runs in a fast task, because pressure changes quickly. Level and most of the control run in a slow
task.

##### AUTOSAR mapping
The sensor part follows the AUTOSAR pattern (TR_AIDesignPatternsCatalogue 3.4). The control part would be a separate
application component. Direct use of a timer belongs to a complex driver in AUTOSAR.

##### Related topics
- [NeoTDev](14_NeoTDev.md): oil temperature
- [PID controller](../../../../../02_Software/14_Control-Theory/01_PID-Controller/README.md)
- [Engine and torque packages](../../05_Engine-and-Torque/README.md) of this atlas

#### 4. Elsewhere
Feedforward plus a controller, followed by a selection by priority, is a usual structure for every electrically driven
pump.

### Summary Section
<!-- Written by me, from memory, after practising. -->
