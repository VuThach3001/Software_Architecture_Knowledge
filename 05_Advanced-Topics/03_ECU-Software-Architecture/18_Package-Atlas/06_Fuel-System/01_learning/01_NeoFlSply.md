---
id: atlas-fuel-system-n-01-neoflsply
title: "NeoFlSply — fuel supply from the tank side to the rail sensor"
kind: package
packages: [NeoFlSply, NeoInjHyd, NeoInjSys, NeoTDev]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoFlSply, path: "NeoFlSply/__NeoFlSply" }
    - { package: NeoFlSply, path: "NeoFlSply/__NeoRail" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoFlSply_FuDataLib" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoLPSys_PSet" }
status: reviewed
---

# Cornell Notes

## Topic: NeoFlSply — fuel supply from the tank side to the rail sensor

### Cue Column
- What is the job of the low-pressure side, and what of the high-pressure side?
- Which prefix belongs to which part of the fuel system?
- Why do many packages need the fuel data library?
- What is not part of this package?

### Notes Section

#### 1. Essence
A common-rail system has two sides. The **low-pressure side** brings fuel from the tank to the high-pressure pump. The
**high-pressure side** compresses it and stores it in the rail, from which the injectors take it. Software measures the
pressures, drives pumps and actuators, and knows the properties of the fuel.
General topic: [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoFlSply` holds the low-pressure fuel supply, and the sensors, actuator drivers and service tests of the high-pressure
side. It also offers fuel data and fuel consumption to other functions.

The injection is not here, and the package ends where the fuel waits under pressure. The set point of the rail pressure
and its control are not part of this package either. Which devices exist is the choice of a project.

##### Position
Cluster *Fuel System*, application layer. The package is close to the hardware, so it looks partly like a device package.

```mermaid
flowchart LR
    HW1["Fuel sensors"] --> SEN["Pressure and<br/>temperature values"]
    SEN --> LP["Low-pressure side"]
    SEN --> DATA["Fuel data:<br/>density and others"]
    LP --> HW2["Pump and<br/>actuators"]
    DRV["Drivers of the<br/>high-pressure side"] --> HW2
    SEN --> DUR["NeoInjHyd,<br/>NeoInjSys"]
    DATA --> DUR
    classDef app fill:#cfe8ff,color:#152f43
    classDef hw fill:#ffd6d6,color:#512321
    class SEN,LP,DATA,DRV,DUR app
    class HW1,HW2 hw
```
*The injection packages read pressure and fuel data. They do not see pumps or actuators.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoFlSys_...` | Fuel demand and consumption, and helpers for the fuel system |
| `NeoFuelP_...`, `NeoFuelT_...` | Low fuel pressure and fuel temperature |
| `NeoLPSys_...`, `NeoPSP...` | The low-pressure side: pressure and pump |
| `NeoRailP_...` | Rail pressure as a checked value |
| Folders with the suffix `_DD` or `_DDCo` | Drivers for sensors and actuators |
| `NeoRail_...`, `NeoHPUn_...` | Shared functions and service tests of the high-pressure side |
| `NeoFlSply_FuDataLib` | Library with fuel data, for example the density |
| `NeoFlSply_...`: adapter, library, definitions | Common parts of the package |
| Folders with `__` | Shared headers and data, one for each group |

`LP` stands for low pressure and `HP` for high pressure. `RailP` is the pressure in the rail, `FuelP` the low fuel pressure.

##### Files by role
The usual roles are in the [common pattern](../README.md#the-common-pattern). In addition, a few folders have description
files for the basic software (`*.arxml`), because a driver uses services and inputs below the application. The folder
`__NeoRail` holds a build action, a script and templates.

##### Configuration and generated output
The package has no folder in `NeoConf`. It brings its own generator in `__NeoRail`, which
writes C and header files, a description of variables and a report to `_neoout`, for example `neorail_auto_conf.c`.
System constants select the parts for the equipment of a project. Calibration data holds the curves of sensors and
actuators.

##### Interfaces in and out
- **In**: engine speed, engine state and torque, temperatures from `NeoTDev`, battery voltage from `NeoElDev`, injected
  quantities from `NeoInjSys`. Diagnostic packages start the service tests.
- **Out**: rail pressure and fuel data to `NeoInjHyd`, `NeoInjSys` and `NeoInjVlv`, and the fuel temperature to
  `NeoInjHyd` and `NeoInjVlv`.
- **Out**: the fuel consumption to other functions.

##### Scheduling
The rhythm follows the pressure. The rail pressure changes quickly, so it is acquired fast and also engine-synchronously.
The low-pressure side is slower and time-based. Fuel data and temperature are the slowest parts.

##### AUTOSAR mapping
Sensors and drivers follow the layers of the AUTOSAR design pattern for sensors and actuators
(TR_AIDesignPatternsCatalogue 3.4): a driver part for the electrical value and a virtual device for the meaning. The rest
is application software of the older kind, with messages and processes.

##### Related topics
- [Device encapsulation](../../08_Device-Encapsulation/README.md): the pattern of driver part and virtual device, and `NeoFlDev` for the fuel level
- [NeoInjHyd](03_NeoInjHyd.md): the main reader of pressure and fuel data
- [Complex driver packages](../../10_Complex-Drivers/README.md): the injector driver

#### 4. Elsewhere
In an engine with port injection the high-pressure side does not exist. The low-pressure side with pump, demand and
consumption stays.

### Summary Section
<!-- Written by me, from memory, after practising. -->
