---
id: atlas-device-encapsulation-n-02-neodalibenhd
title: "NeoDALibEnhd — one helper function for each configured actuator"
kind: package
packages: [NeoDALibEnhd, NeoDELib, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3, 2.4" }
  code:
    - { package: NeoDALibEnhd, path: "NeoDALibEnhd/NeoDALibEnhd_ActrStAts" }
    - { package: NeoDALibEnhd, path: "NeoDALibEnhd/NeoDALibEnhd_MultiInstnSrv" }
    - { package: NeoDALibEnhd, path: "NeoDALibEnhd/__NeoDALibEnhd" }
    - { package: NeoConf, path: "NeoConf/NeoDALibEnhd" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDALibEnhd — one helper function for each configured actuator

### Cue Column
- Is this package a library of C functions?
- Which question does the generated function answer?
- Where does a project list its devices?
- Which file starts the generator?
- How does it differ from the other two libraries?

### Notes Section

#### 1. Essence
A controller with many similar actuators needs the same small function many times, each time with other names. Three
ways exist: copy the code by hand, pass a pointer to the data of each device, or let a **generator** write one copy
for each device.
General topic: [Code generation](../../../05_Code-Generation/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDALibEnhd` takes the third way. It holds a **template** and a **generator**, and it writes one copy of a helper
function for each device that the project lists.

The helper function answers one question: *is a tester controlling this actuator at the moment?* A workshop tester can
take over an actuator in several ways, for example with an electrical value or with a wanted position. The function
combines these cases into one flag for each device. Other functions then read one flag and do not need to know the
ways.

##### Position
Cluster *Device Encapsulation*, one of its three libraries. It works mostly at build time. Only its output runs in the
ECU.

```mermaid
flowchart LR
    CFG["NeoConf/NeoDALibEnhd:<br/>list of devices"] --> GEN["NeoDALibEnhd_MultiInstnSrv<br/>generator"]
    TPL["NeoDALibEnhd_ActrStAts<br/>template"] --> GEN
    GEN --> OUT["_neoout:<br/>one C file for each device"]
    TST["Service for tester<br/>interventions"] -->|"status"| OUT
    OUT -->|"one flag"| FCT["Functions that use<br/>the actuator"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef cfg fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    class OUT,FCT app
    class CFG,TPL,GEN cfg
    class TST ecu
```
*Violet boxes exist only at build time. The generated file is the only part that runs in the ECU.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoDALibEnhd_ActrStAts` | The helper function as a template, with templates for its description files and its parameter definition |
| `NeoDALibEnhd_MultiInstnSrv` | The generator: Java classes and text templates for the generated documents |
| `__NeoDALibEnhd` | Data for the whole package: the build action manifest, the top parameter definition, a description |

##### Files by role
- **Templates**: `.ct` for the C code and `.xt` for the descriptions. They contain placeholders for the name of the
  device.
- **Generator**: `.java` files, and `.ftl` files for the FreeMarker template engine.
- **Build action manifest**: a `.neobam` file tells the build tool that the generator exists, what it reads and what
  it creates.
- **Parameter definitions**: `*_ecucparamdef_confrules.arxml` say which values a project may enter.

So a search for `.c` files in the package finds nothing. The C code is in the template.

##### Configuration and generated output
The project values are in `NeoConf/NeoDALibEnhd`. They list the devices and say for each one which kinds of tester
intervention it supports. The generator writes these files into `_neoout` for each device:

| Output | Content |
|---|---|
| C file | The helper function with the names of this device |
| `*_neoparvar.xml` | Description of its variables, interfaces and process |
| A second description file and a document | Long names and texts for the reader |

The manifest also names configuration values of the IO services as possible output, so the generator can hand over
settings for signals.

##### Interfaces in and out
- **In**: the status of the tester interventions of a device, read through a service.
- **Out**: one flag for each device. The name starts with the name of the device, not with the name of the package.
  This is why a text search for the package name does not find the users.

##### Scheduling
Each generated function has one process. The project must enter it in the schedule file of `NeoConf/NeoOsShell`, after
a new device was added to the list. The generator writes the code, but it does not write this entry.

##### AUTOSAR mapping
The parameter definition and the values have the form of an AUTOSAR module configuration (TPS_ECUConfiguration 2.3,
2.4), although the package is not a standard module. The generated code is an application component of the older kind,
with messages and a process.

##### Related topics
- [NeoDELib](04_NeoDELib.md): the large framework with its own templates and generators
- [NeoDASrvLib](03_NeoDASrvLib.md): the library that uses pointers and needs no generator
- [Configuration process](../../../03_Configuration-Process/README.md): definitions, values and build actions

#### 4. Elsewhere
Writing one copy of a function for each device from a template is a common method, and any text generator can do it.

### Summary Section
<!-- Written by me, from memory, after practising. -->
