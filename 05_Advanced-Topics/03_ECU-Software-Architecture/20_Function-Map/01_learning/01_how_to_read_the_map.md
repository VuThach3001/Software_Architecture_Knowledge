---
id: ecu-function-map-n-01-how-to-read-the-map
title: How to read the function map
kind: concept
packages: [NeoTDev, NeoGlwSys, NeoMo, NeoDELib]
sources:
  code:
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_VD" }
    - { package: NeoTDev, path: "NeoTDev/NeoEngDa_TEng" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_StM" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_PwrCtl" }
status: reviewed
---

# Cornell Notes

## Topic: How to read the function map

### Cue Column
- What is one row of the map?
- In which order does data go through the areas?
- What does the ending of a component name tell me?
- How do I find the component for a task?
- What does the map not tell me?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  IN["Sensors, bus,<br/>driver"] --> DEV["Devices<br/>notes 02, 11, 12, 15, 16"]
  DEV --> CO["Coordination<br/>and torque<br/>notes 13, 14, 17"]
  CO --> AIR["Air<br/>note 02"]
  CO --> FUEL["Fuel, injection,<br/>combustion<br/>notes 03 to 07"]
  CO --> EXH["Exhaust, dosing<br/>notes 08 to 10"]
  AIR --> OUT["Actuators"]
  FUEL --> OUT
  EXH --> OUT
  LIB["Device library<br/>notes 19, 20"] -.->|"building blocks"| DEV
  MON["Monitoring, services<br/>notes 21, 22"] -.->|"beside all areas"| CO
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  class CO,AIR,FUEL,EXH app
  class IN,DEV,OUT ecu
  class LIB,MON svc
```
*Data goes from the left to the right. The library and the monitoring stand beside this way.*

An engine ECU contains hundreds of small functions. Nobody knows all of them. A good engineer knows **where to look**, and that is the purpose of this map.

The unit of the map is the **function component**: one folder with C code, its header files and its descriptions. It has one job. It reads values from other components, calculates, and
publishes its results. Such a published value is called a **message** here. It has exactly one owner and can have many readers.

So the map answers two questions for each component:

1. **What does it do?** One line in plain words.
2. **With whom does it work?** One to three neighbours: where its input comes from, or who needs its result.

With these two answers you can walk through the software: from a wrong result back to its source, or from a change forward to all functions that notice it.

#### 2. In the Reference Package

The map covers 63 packages: the application, the device layer, and the supervisor packages around them. Basic software such as communication, memory and the operating system has its own topics in
[Basic Software](../../11_Basic-Software/README.md).

##### One row

| Column | Meaning |
|---|---|
| Component | Folder name. The part before the underscore is the function, the part after it is the job |
| What it does | The job in one line. It is not a full description |
| Works with | The most telling neighbours. "from" gives an input, "to" needs the result. There can be many more |

The neighbours come from the generated calibration description, which lists the inputs and outputs of each function. Library functions have no messages of their own, so their neighbours come from the code.

##### Endings that come back often

| Ending | Job | Example |
|---|---|---|
| `_DD` | Device driver: from the input of the ECU to a physical raw value, or from a set point to the output | `NeoCEngDsT_DD` |
| `_VD` | Virtual device: checked value for all readers, or a substitute value | `NeoCEngDsT_VD` |
| `_VDPlaus` | Compares a sensor with other information | `NeoAFS_VDPlaus` |
| `_Co`, `Coorr` | Coordinator: chooses or orders the requests or results of others | `NeoInjCrv_Co` |
| `_StM`, `_StMac` | State machine | `NeoGlwCtl_StM` |
| `Corr`, `Cor`, `Corrn` | Correction of a value | `NeoPhyMod_CalcCor` |
| `Mon`, `Diag` | Monitoring or diagnosis | `NeoCrCsV_Mon` |
| `_If`, `Adpr` | Interface or adapter: takes over or passes on values, often under other names | `NeoSCRCat_If` |
| `_Lib`, `Lib` in the name | Functions that others call | `NeoMoFSrv_Lib` |
| `__` in front | Shared headers of a package, no function | `__NeoGlwSys` |

An ending is a hint and not a proof. The line in the map was written from the description or the code.

##### What the map leaves out

- **Not every component is used in every project.** The software supports more devices and variants than one engine has. A row in the map does not mean that a project uses the component.
- There are no limits, times or control laws. They belong to the calibration and to the project.
- Safety, access protection and emission functions are named with their subject only. A few components for security, tampering detection, inducement and similar subjects are left out.
- Functions that a car maker adds are not in the map. So a chain can have a gap: the next component is there, but the map does not show the step between.

#### 3. Worked Example

**Task:** the glow time after a cold start looks wrong. Which components do you open?

1. The subject is glowing, so you open the note about [glow, combustion estimation and misfire](04_combustion_estimation_glow_and_misfire.md). The state machine `NeoGlwCtl_StM` decides about the phases of glowing. This is the first component to look at.
2. It needs the engine temperature. The map says: from `NeoEngDa_TEng`. If this value is wrong, the glow function is not the cause.
3. `NeoEngDa_TEng` is in the note about [temperature devices](16_temperature_devices.md). It makes one engine temperature from several sources. One of them is the coolant sensor.
4. The checked value of this sensor comes from `NeoCEngDsT_VD`, and its raw value from `NeoCEngDsT_DD`.
5. In the other direction, `NeoGlwCtl_PwrCtl` uses the state to calculate the power of the glow plugs.

![Five components in a row, from the coolant sensor to the glow power. A marker walks back from the wrong result to the first wrong value](assets/01_how_to_read_the_map-walk-back.svg)
*Measure one value per component, from the right to the left. The fault is in the first component whose input is right and whose output is wrong.*

You now have five components instead of a whole package tree. Next you measure their results and find the first wrong one.

#### 4. Elsewhere
In an AUTOSAR design the same unit is a software component with ports: a required port is "from", and a provided port is "to". The composition diagram shows the connections, so a tool can draw this map.
AUTOSAR also publishes application interfaces for the powertrain. They describe common signals, but not how a company divides its functions into components.

**Related**
- [Mechanisms in Practice](../../19_Mechanisms-in-Practice/README.md)
- [Package Atlas](../../18_Package-Atlas/README.md)
- [Application architecture: domain structure](../../12_Application-Software/01_Application-Architecture/01_learning/01_domain_structure.md)
- [Why a change has no effect](../../19_Mechanisms-in-Practice/01_learning/01_why_a_change_has_no_effect.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
