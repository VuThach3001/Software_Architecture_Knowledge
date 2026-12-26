---
id: atlas-powertrain-and-vehicle-n-03-neofiedatamngt
title: "NeoFieDataMngt — statistics about the use of the product"
kind: package
packages: [NeoFieDataMngt, NeoConf, Rte]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.3" }
  code:
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/NeoFieDataAcqn_Sdl" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/NeoVehFDE_BascLib" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/NeoVehFDE_RecBasc" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/__NeoFieDataMngt" }
    - { package: NeoConf, path: "NeoConf/NeoFieDataMngt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoFieDataMngt — statistics about the use of the product

### Cue Column
- What is field data, and who needs it?
- Into which groups are the folders divided?
- Which part of the package is generated?
- Why do two styles of components live in one package?

### Notes Section

#### 1. Essence
**Field data** describes how a product is used in reality. A manufacturer assumes a certain use when it designs a
part. Statistics from the field show whether the assumption was right, and they help to design the next generation. A
single vehicle in a test cannot show this.
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoFieDataMngt` collects and manages **statistics about the use of the product**. It is a small framework and not one
single function: it has a part for acquisition, a part for communication, basic statistics and generators.

This page names the groups of folders only. What is collected is a decision of each project.

##### Position
Cluster *Powertrain and Vehicle*. The package reads from many functions. It is an observer: it does not control
anything.

```mermaid
flowchart LR
    APP["Signals of the<br/>application"] --> ACQ["Acquisition:<br/>NeoFieDataAcqn folders"]
    ACQ --- COM["Communication:<br/>second part of the framework"]
    GEN["Generators"] --> ACQ
    APP --> BAS["Basic statistics:<br/>NeoVehFDE_RecBasc"]
    LIB["NeoVehFDE_BascLib:<br/>helper functions"] --> BAS
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class APP,ACQ,COM,BAS,LIB app
    class GEN ecu
```
*Two independent paths start at the application: the framework above, and the basic statistics below.*

##### Folder tree
| Group | Role |
|---|---|
| Acquisition, `NeoFieDataAcqn_…` | Parts that take over data and manage the work. The folder `NeoFieDataAcqn_Sdl` plans the execution and has a generator |
| Communication | Parts that connect the framework with the communication of the ECU |
| Basic statistics, `NeoVehFDE_…` | `RecBasc` forms basic statistics, and `BascLib` holds its helper functions |
| `__` folders | Shared headers and descriptions, and the generator of the package |

The first two groups form the framework. The basic statistics do not need it.

##### Files by role
This package looks different from its neighbours in the cluster. It mixes two styles:

- The **framework** is written by hand. Most folders have a `*_SWCD.arxml` file, which describes an AUTOSAR software
  component. Public and private headers are separate.
- The **basic statistics** follow the [common pattern](../README.md#the-common-pattern) of the cluster, with a
  `*_neoparvar.xml` file.
- Some folders hold a **generator**: a Java class, templates and a `.neobam` file that tells the build about the
  generator.

##### Configuration and generated output
This is the package of the cluster with a folder in `NeoConf`. There, `NeoConf/NeoFieDataMngt` holds the choice of the
variants and the configuration header of the basic library.

The generators run in the build and write to `_neoout`:

- The planning part `Sdl` gets C files, headers and matching ARXML descriptions.
- One ARXML file describes the **composition**, which means how the components are connected.

So a file with `_cfg` in its name in `_neoout` is a result. Change the configuration, not the result.

##### Interfaces in and out
- **In**: signals of the application. The basic statistics import them as messages. The components of the framework
  have AUTOSAR ports.

A function of the application does not have to know the basic statistics. It publishes its values for all readers,
and the statistics are just one more reader.

##### Scheduling
The framework consists of runnables that the RTE starts. The basic statistics run as a process in a slow task.
Collecting data must never disturb a control function, so this order of importance is typical.

##### AUTOSAR mapping
The framework part is close to AUTOSAR Classic: components with ports, runnables and a composition. A composition
groups components and connects their ports (TPS_SoftwareComponentTemplate 3.3). AUTOSAR does not define a module for
field statistics.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): the general idea of
  field data
- [Code generation](../../../05_Code-Generation/README.md): templates and generators
- [RTE and legacy processes](../../../10_RTE-and-Legacy-Processes/README.md): two styles of components in one ECU

#### 4. Elsewhere
A data logger in a test vehicle does the opposite. It records every sample and leaves the evaluation to a computer.

### Summary Section
<!-- Written by me, from memory, after practising. -->
