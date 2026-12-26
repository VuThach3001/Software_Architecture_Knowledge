---
id: atlas-device-encapsulation-n-09-neofldev
title: "NeoFlDev — fuel level and water in the fuel filter"
kind: package
packages: [NeoFlDev, NeoFlSply, NeoPwrTrn]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlLvl_DD" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlLvl_VD" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlLvl_VDPlaus" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlFWLvl_DD" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlFWLvl_VD" }
status: reviewed
---

# Cornell Notes

## Topic: NeoFlDev — fuel level and water in the fuel filter

### Cue Column
- Which two devices does the package support?
- Why is a fuel level hard to measure?
- Which second source of information helps to check the level?
- Where are fuel pressure and fuel temperature?
- Does the package contain an actuator?

### Notes Section

#### 1. Essence
The surface of the fuel moves with every curve and every slope, so one sample of the **level** says little. **Water**
is heavier than fuel and collects at the bottom of the filter. It must be drained before it reaches the
injection system.
General topic: [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoFlDev` encapsulates two sensors on the low-pressure side of the fuel system:

1. the **fuel level** in the tank,
2. the detection of **water in the fuel filter**.

Both answers are slow and are used for information and protection. The package contains no actuator. Fuel pressure,
fuel temperature and the pumps are in other packages.

##### Position
Cluster *Device Encapsulation*. The package has a loop with `NeoFlSply`: the fuel consumption comes from there and
helps to check the level.

```mermaid
flowchart LR
    IN["Pin of the ECU<br/>or a bus signal"] --> LD["NeoFlLvl_DD"]
    LD --> LV["NeoFlLvl_VD"]
    CON["NeoFlSply:<br/>fuel consumption"] --> LP["NeoFlLvl_VDPlaus"]
    LV --> LP
    IN --> WD["NeoFlFWLvl_DD"]
    WD --> WV["NeoFlFWLvl_VD"]
    LV --> USE["NeoPwrTrn"]
    LP --> USE
    WV --> DSM["Fault<br/>management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class LD,LV,LP,CON,WD,WV,USE app
    class IN,DSM ecu
```
*Two independent chains. Only the fuel level has a third box, because its plausibility needs a second source of
information.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoFlLvl_DD` | Receives the fuel level and reports a missing or wrong signal |
| `NeoFlLvl_VD` | Provides the level for others and derives simple tank conditions |
| `NeoFlLvl_VDPlaus` | Compares the change of the level with the fuel that the engine has used |
| `NeoFlFWLvl_DD` | Reads the water sensor. The input can be digital or analogue |
| `NeoFlFWLvl_VD` | Decides from the raw state whether water is present, with a delay |
| `__` folders | Shared headers and data, one for the package and one for each device |

In the names, `FlLvl` stands for the fuel level and `FlFWLvl` for the water level in the fuel filter. They differ by
two letters, so look twice when you search.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). The folders of the fuel level
contain extra XML files with data for the fault memory and for diagnostic services, because a tester can ask for the
level.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates no C code for it. The kind of water sensor is selected
in the calibration data, together with the delays and the other values of the package. The bus signal of the level
belongs to the network data in `NeoComVeh`. A new network matrix is therefore handled there, and only the assignment
is checked here.

##### Interfaces in and out
- **In**: the level, usually from another ECU over a bus, and the input of the water sensor from the IO services.
- **In**: the calculated fuel consumption from `NeoFlSply`. It is the second source of information for
  the plausibility of the level.
- **Out**: the fuel level with a status, and simple conditions of the tank, such as "nearly empty". The operating mode
  of the powertrain in `NeoPwrTrn` is the main reader. `NeoFlSply` also reads the level.
- **Out**: the result of the water detection, for the fault management. A warning for the driver can follow from
  there.

##### Scheduling
Everything runs in slow tasks. A tank does not need more.
The package also has processes for the initialisation and for a cleared fault memory.

##### AUTOSAR mapping
Driver part and virtual device match the AUTOSAR sensor pattern (TR_AIDesignPatternsCatalogue 3.4). When the level
comes from a bus, the driver part does not see a voltage. It then plays the role of an adapter between the
communication and the application.

##### Related topics
- [Fuel system packages](../../06_Fuel-System/README.md) of this atlas: pumps, pressure and consumption
- [NeoTDev](14_NeoTDev.md): temperatures of coolant, oil and air
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md): digital and analogue inputs

#### 4. Elsewhere
Fuel gauges usually filter the level strongly, so the needle does not follow every movement of the fuel.

### Summary Section
<!-- Written by me, from memory, after practising. -->
