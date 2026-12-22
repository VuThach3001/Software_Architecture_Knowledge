---
id: ecu-asw-application-architecture-n-01-domain-structure
title: Domain structure
kind: concept
packages: [NeoVehDev, NeoCoEng, NeoTCE, NeoTDev, NeoAirSnsr, NeoESC]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.2, 5.3.2, 5.4.1" }
  code:
    - { package: NeoVehDev, path: "NeoVehDev/NeoVehV_VD/neovehv_vd_neoparvar.xml" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthSet_TrqCalc/neopthset_trqcalc_neoparvar.xml" }
    - { package: NeoCoEng, path: "NeoCoEng" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: draft
---

# Cornell Notes

## Topic: Domain structure

### Cue Column
- What is a domain, and what question does each of the six domains answer?
- Which two groups serve all domains?
- How much of the data exchange stays inside one domain?
- Which rules are the same in every application package?
- How do you find the owner of a signal?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  SUP["Application supervisor<br/>timing, variants, shared services"]
  subgraph DOM["Domains: what the engine and vehicle should do"]
    direction LR
    VEH["Powertrain<br/>and vehicle"] --> TRQ["Engine<br/>and torque"]
    TRQ --> AIR["Air"]
    TRQ --> FUEL["Fuel"]
    AIR --> CMB["Combustion"]
    FUEL --> CMB
    CMB --> EXH["Exhaust"]
  end
  DEV["Device encapsulation<br/>sensors and actuators as physical values"]
  HW["IO services and drivers"]
  SUP -.-> DOM
  DOM <--> DEV
  DEV <--> HW
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  classDef ecu fill:#d9f2d9,color:#193c2c
  class VEH,TRQ,AIR,FUEL,CMB,EXH,DEV app
  class SUP os
  class HW ecu
```
*The big map. The arrows between the domains show the main idea only. In the real software every domain also talks back.*

The **application software** decides what the engine and the vehicle should do. It is too large for one
team, so it is cut into **domains**. A domain is a group of functions that belong to one physical task,
such as air or fuel.

A good cut keeps related things together. Two functions that exchange many values belong into the same
domain. AUTOSAR describes example compositions with the same idea: a powertrain coordinator (EXP_AIPowertrain 5.1),
a transmission system (5.2), engine torque and mode management (5.3.2) and a driver request (5.4.1). They are
examples. The standard does not force a project to cut in this way.

The levels cluster, package and component are explained in
[Cluster, package, module group, function hierarchy](../../../01_Architecture-Overview/01_learning/02_cluster_package_module_group_function_hierarchy.md).

#### 2. In the Reference Package

##### The clusters and their questions

| Cluster | Packages | Question | Topic |
|---|---|---|---|
| Application supervisor | 5 | When does it run, in which variant? | [note 04](04_application_supervisor.md) |
| Air system | 3 | How much air is there, how much is needed? | [Air System](../../02_Air-System/README.md) |
| Fuel system | 5 | How does the fuel get into the cylinder? | [Fuel and Injection](../../03_Fuel-and-Injection/README.md) |
| Combustion system | 6 | How does the fuel burn? | [Combustion](../../04_Combustion/README.md) |
| Exhaust system | 12 | How is the exhaust gas cleaned? | [Exhaust Aftertreatment](../../05_Exhaust-Aftertreatment/README.md) |
| Engine and torque | 8 | Which torque, which engine state? | [Engine Coordination](../../06_Engine-Coordination/README.md) |
| Powertrain and vehicle | 8 | What do driver, gearbox and vehicle want? | [Vehicle and Powertrain](../../07_Vehicle-and-Powertrain/README.md) |
| Device encapsulation | 16 | What does a sensor say, what must an actuator do? | [note 03](03_device_encapsulation_layer.md) |

The six clusters between the supervisor and device encapsulation are the domains. They have 42 packages.
The last topic, [System Diagnosis](../../08_System-Diagnosis/README.md), is not a cluster of its own. It cuts through all of
them.

##### How strongly are the domains coupled?
Every component has a description file that lists the variables it exports and imports. A script matched
each import with the component that exports the variable. One link means that one component reads one variable. The conditions
in the descriptions were not evaluated, so the numbers cover all variants together. Some variables are exported by more than
one cluster, for example by alternatives of which a project builds one. Their source is open, so
they were left out.

- There are **6,533 links** with a clear source inside and between these eight clusters.
- **4,873 of them, 75 %**, stay inside one cluster. The cut follows the data.
- **691 links** go from device encapsulation to the other seven clusters. It is the largest supplier.
- **337 links** go from engine and torque to other clusters. It is the second largest. Engine state and torque are needed
  everywhere.

Some components are read almost everywhere. Here are five that are worth learning first. The number counts the components
that import at least one variable of the component:

| Component | Gives | Read by other components |
|---|---|---|
| `NeoInjCtl_qCo` | Fuel quantity | 88 |
| `NeoVehV_VD` | Vehicle speed | 79 |
| `NeoCoEng_StEng` | Engine state | 71 |
| `NeoEnvP_VD` | Ambient pressure | 71 |
| `NeoPthSet_TrqCalc` | Set torque | 45 |

##### Rules that repeat everywhere
Learn these six rules once. They hold in almost every package of the following topics.

1. **One folder per component.** It holds the C file, the variable description (`_neoparvar.xml`) and often the
   configuration data (`_confdata.xml`). See
   [Anatomy of an application component](../../../01_Architecture-Overview/01_learning/07_anatomy_of_an_application_component.md).
2. **One folder for the package itself.** It starts with two underscores, for example `__NeoESC`. 62 of the 63 packages
   in these clusters have one.
3. **Work is done in processes.** A process is a C function without arguments. A schedule file puts it into a task.
   The component does not decide this itself. See
   [Processes and rasters](../../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md).
4. **Data moves through global messages.** In one build one component writes a variable, all others only read it. See
   [Message-based data exchange](../../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md).
5. **Hardware stays behind device encapsulation.** A domain reads a temperature in degrees, not a voltage.
6. **Variants are chosen by system constants.** A condition can remove a variable or a whole function from the build
   ([note 06](06_system_variability_switches.md)).

##### Names that repeat

| Ending of a folder | Meaning | Folders | In packages |
|---|---|---|---|
| `_DD` | Device driver: raw signal to physical value | 37 | 13 |
| `_VD` | Virtual device: the value that others should use | 32 | 11 |
| `_Co` | Coordinator: selects between several demands | 11 | 8 |
| `_Lib` | Functions shared inside the package | 7 | 7 |
| `_Adpr` | Adapter between two interfaces | 5 | 5 |

The count uses the last part of the folder name, in upper or lower case, in the six domains and in device encapsulation. A component can play one of these roles without having the
ending, so the table shows a habit and not a complete list.

#### 3. Worked Example
You want to use the vehicle speed in a new function of the thermal system. The function is invented, the
numbers are counted.

1. **Find the owner.** The prefix of the variable name leads to the component `NeoVehV_VD` in the package `NeoVehDev`.
   The package belongs to device encapsulation, not to the vehicle domain.
2. **Read its description.** The file lists four exported variables: the speed, the acceleration, a
   speed for diagnosis and a speed with sign.
3. **Look at the other readers.** 79 components in 31 packages read at least one of them. 23 are in
   device encapsulation itself, 56 are in the other seven clusters. Your function will be one more reader, not something special.
4. **Declare the import** in the description file of your own component. Then the build knows that you need
   the variable.
5. **Compare the timing.** The generated task files show that `NeoVehV_VD` runs in a 20 ms task. If your function runs every
   100 ms, you see every fifth value.

You never touched a wheel sensor or a network message. That is the result of rules 4 and 5.

#### 4. Elsewhere

| | Reference package | AUTOSAR component model | Service-oriented vehicle computer |
|---|---|---|---|
| Unit of the cut | Cluster, package, component | Composition, software component | Service |
| Interface | Global messages, declared in a description | Ports with typed interfaces | Methods and events over the network |
| Connection made | By the same name, at build time | By connectors, at build time | By service discovery, at run time |
| A new reader | Declares an import | Needs a port and a connector | Subscribes |

Global names are quick to use. Ports show more clearly who is connected with whom, but need more
description work. Both ways exist side by side in the package, see
[Native component vs legacy process](../../../10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md).

**Related**
- General: [Automotive Concepts](../../../../02_Automotive_Concepts/README.md) · [Component types](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/02_component_types.md)
- Specific: [Layer map of all packages](../../../01_Architecture-Overview/01_learning/03_layer_map_of_all_packages.md) · [Naming and prefixes](../../../01_Architecture-Overview/01_learning/10_naming_and_prefixes.md)
- This topic: [Coordinators and torque path](02_coordinators_and_torque_path.md) · [Device encapsulation layer](03_device_encapsulation_layer.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
