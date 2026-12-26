---
id: atlas-device-encapsulation-n-13-neoscrdev
title: "NeoSCRDev — sensors and heaters of the urea system"
kind: package
packages: [NeoSCRDev, NeoDnoxCtl, NeoDosCpt, NeoSCRCtl]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoSCRDev, path: "NeoSCRDev/__NeoSCRDev" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSCRDev — sensors and heaters of the urea system

### Cue Column
- Which devices of the urea system are in this package?
- Why does a urea system need heaters?
- Where are the dosing valve and the pump?
- Which package decides when to heat?

### Notes Section

#### 1. Essence
In an SCR system a water solution of urea is sprayed into the exhaust gas. SCR means *selective catalytic reduction*.
The solution freezes at about minus 11 °C, so the system needs **heaters**. It also needs a **pressure** sensor for
the supply line, and a sensor in the tank for **level, temperature and concentration**.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSCRDev` encapsulates the **sensors and heaters of the urea system**. It does not contain the dosing itself. Three
packages share the work:

| Package | Job |
|---|---|
| `NeoSCRDev` | Sensors and heaters as devices |
| `NeoDosCpt` | Drivers for the dosing components, such as the dosing valve and the pump |
| `NeoDnoxCtl` | Coordination of the urea system. It decides what the devices should do |

This page describes structure only. It leaves out conditions, limits and the diagnosis.

##### Position
Cluster *Device Encapsulation*. The package works closely with the two others of the table.

```mermaid
flowchart LR
    TS["Tank sensor"] --> TD["Combined tank<br/>sensor device"]
    PS["Pressure sensor"] --> PD["Pressure sensor<br/>device"]
    TD --> CTL["NeoDnoxCtl:<br/>coordination"]
    PD --> CTL
    PD -->|"pressure"| DOS["NeoDosCpt:<br/>dosing components"]
    CTL -->|"wanted heating"| SEQ["Heater sequence"]
    SEQ --> HD["Heater devices"]
    HD --> HW["Electrical<br/>heaters"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef mcal fill:#ffd6d6,color:#512321
    class TD,PD,CTL,DOS,SEQ,HD app
    class TS,PS,HW mcal
```
*Sensors deliver values to the right and up. Heaters receive a wish from the coordination and pass it down.*

##### Folder tree
The device folders are described in words.

| Group | Role |
|---|---|
| Pressure sensor | Driver part, virtual device, a model of the pressure, and an **interface** that chooses between measured value and model |
| Combined tank sensor | Driver part, virtual device and plausibility for level, temperature and concentration |
| Heater devices | Driver parts for the heaters |
| Heater sequence | Turns the wanted heating power into a duty cycle for each heater, and calculates the real power from current and voltage |
| `__NeoSCRDev` | Shared data of the package |

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). The special folder is the interface
of the pressure sensor. Usually the virtual device chooses the substitute value itself. Here this step has a folder of
its own, because other functions need the pressure in two forms, filtered and unfiltered, and both must come from the
same source.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. System constants select the kind of system.
The inputs of the sensors and the outputs of the heaters are configured in the basic software, and signals from a bus
are defined in the network data.

##### Interfaces in and out
- **In**: sensor data, wanted heating from `NeoDnoxCtl`, battery voltage from `NeoElDev`, ambient temperature
  from `NeoTDev`.
- **Out**: pressure of the urea solution, for `NeoDnoxCtl` and `NeoDosCpt`.
- **Out**: level, temperature and concentration in the tank, for `NeoDnoxCtl` and `NeoSCRCtl`.
- **Out**: state of the heaters.

##### Scheduling
The pressure path has a part in a very fast task, because the control of the pressure needs a fresh value. Sensors and
heater devices run in a fast task, the heater sequence and further parts in slower ones. Heating is
slow, so its parts do not need more.

##### AUTOSAR mapping
The sensor parts match the device driver and the virtual device of the AUTOSAR pattern (TR_AIDesignPatternsCatalogue
3.4). The selection between a measured and an estimated value is a typical job of the virtual device.

##### Related topics
- [Exhaust system packages](../../04_Exhaust-System/README.md) of this atlas
- [NeoTDev](14_NeoTDev.md): ambient temperature
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md): inputs and outputs

#### 4. Elsewhere
Tank systems for other liquids have the same three questions: how much is left, how warm is it, and is it the right
liquid.

### Summary Section
<!-- Written by me, from memory, after practising. -->
