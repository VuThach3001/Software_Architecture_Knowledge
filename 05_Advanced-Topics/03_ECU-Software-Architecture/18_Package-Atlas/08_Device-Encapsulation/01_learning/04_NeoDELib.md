---
id: atlas-device-encapsulation-n-04-neodelib
title: "NeoDELib — the framework that builds standard sensors and actuators"
kind: package
packages: [NeoDELib, NeoConf, NeoIoSrv, NeoDEDia, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "10.3, 10.4" }
  code:
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSens" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensDd" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensVd" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensVdLib" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdActr" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_ElecActr" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_GlbScripts" }
    - { package: NeoDELib, path: "NeoDELib/__NeoDASwCpt" }
    - { package: NeoConf, path: "NeoConf/NeoDELib" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDELib — the framework that builds standard sensors and actuators

### Cue Column
- Which three kinds of device can the framework build?
- What is in a stage folder, and what is in the folder with `Lib` at the end?
- Where does a project add a new sensor?
- Where do I find the C code of a finished device?
- Which part of the package consists of AUTOSAR components?

### Notes Section

#### 1. Essence
Most sensors differ only in names, numbers and a few features. A **framework** uses this. The project describes a
device in a list, and a generator writes the code. The behaviour then is the same in every device, and a correction is
made once.
General topic: [IO hardware abstraction and
CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDELib` is the base of this cluster. It builds complete devices of three kinds:

- **standard sensors**: from the raw value to a checked value with a substitute,
- **standard actuators**: from a wanted value to an output, with diagnosis,
- **electrically positioned actuators**: the same, plus a position controller.

It also contains a set of small AUTOSAR components from which a device can be put together.

##### Position
Cluster *Device Encapsulation*, one of its three libraries. The generated devices lie between the IO services and the
application.

```mermaid
flowchart LR
    CFG["NeoConf/NeoDELib:<br/>devices and features"] --> GEN["Generators in<br/>NeoDELib_GlbScripts"]
    TPL["Templates for<br/>each stage"] --> GEN
    GEN --> DEV["_neoout:<br/>generated devices"]
    LIBS["Library folders:<br/>fixed code"] --> DEV
    IO["NeoIoSrv"] --> DEV
    DIA["NeoDEDia"] --> DEV
    DEV --> ADP["Adapters in the<br/>device packages"]
    DEV --> FCT["Application"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef cfg fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    class DEV,LIBS,ADP,FCT app
    class CFG,TPL,GEN cfg
    class IO,DIA ecu
```
*A device is a generated part that calls fixed code. The generated part knows the names, the fixed part knows the
method.*

##### Folder tree
The package has many folders. The first part of the name tells the group.

| Group | Role |
|---|---|
| `NeoDELib_StdSens*` | Standard sensors. The stages are read, convert, provide and monitor |
| `NeoDELib_StdActr*` | Standard actuators: coordination, virtual device, driver, monitoring |
| `NeoDELib_ElecActr*` | Electrically positioned actuators: arbitration of set points, position controller, sensor, monitoring |
| `NeoDELib_GlbSrv*` and similar | Services for all kinds, for example for the electrical diagnosis in `NeoDELib_GlbSrvElecDd` |
| `NeoDELib_GlbScripts` | Generator scripts |
| `NeoDASwCpt_*` | Small AUTOSAR components, one job each: input, filter, conversion, range check, power stage |
| `__NeoDASwComps_*` | Compositions that connect such components to a complete device |
| `__` folders, others | Build action manifests, parameter definitions, common headers |

Many stages have **two folders**. `NeoDELib_StdSensVd` holds the template, and `NeoDELib_StdSensVdLib` holds the fixed
C code that it calls.

##### Files by role
- **Templates**: `.ct` for C, `.ht` for headers, `.xt` for descriptions.
- **Fixed code**: `.c` and `.h` files in the library folders.
- **Generators**: Java with FreeMarker templates, and Perl.
- **ARXML**: parameter definitions with rules, component descriptions, execution order.
- **Build action manifests**: `.neobam` files register the generators. Some of them forward values to other modules.

##### Configuration and generated output
A project adds a device in `NeoConf/NeoDELib`. There is a folder for each kind of device. An entry has a name and a
list of features, for example *with electrical check* or *with filter*. The output in `_neoout` has C and header files
for each device and stage, descriptions, and files with the execution order. The generators also hand over values to
other modules, such as the IO signal modules, the fault management and the non-volatile memory.

##### Interfaces in and out
- **In**: raw values from `NeoIoSrv`, results of the power-stage diagnosis from `NeoDEDia`, the set point of a
  function.
- **Out**: the value of a sensor or the state of an actuator, with a **signal quality**. The names start with the name
  of the device, so a search for the package name does not find them.

##### Scheduling
The library folders have no process. The generated devices have them, and generated files fix the order of the stages
inside a task. The driver stages come first and the stages of the virtual device follow. A few common services have a
process of their own.

##### AUTOSAR mapping
AUTOSAR knows a component type for this job, the *sensor-actuator software component* (TPS_SoftwareComponentTemplate
10.3, 10.4). The small components here use the general application type. The stages match the layers of the design
pattern (TR_AIDesignPatternsCatalogue 3.4).

##### Related topics
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): the stages step
  by step
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md): the source of the raw values
- [NeoDASrvLib](03_NeoDASrvLib.md): single steps for devices outside the framework

#### 4. Elsewhere
Frameworks that create a device from a description also exist in operating systems, where a description of the
hardware selects and sets up a common driver.

### Summary Section
<!-- Written by me, from memory, after practising. -->
