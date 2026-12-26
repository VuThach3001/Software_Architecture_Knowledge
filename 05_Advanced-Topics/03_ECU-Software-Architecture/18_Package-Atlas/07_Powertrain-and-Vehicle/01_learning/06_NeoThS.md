---
id: atlas-powertrain-and-vehicle-n-06-neoths
title: "NeoThS — thermal information for other functions"
kind: package
packages: [NeoThS, NeoThDev, NeoTDev, NeoCoEng]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.3, 6.3.4" }
  code:
    - { package: NeoThS, path: "NeoThS/NeoCoTS_EnaSSE" }
    - { package: NeoThS, path: "NeoThS/NeoTSDa_tClnt" }
    - { package: NeoThS, path: "NeoThS/__NeoThS" }
status: reviewed
---

# Cornell Notes

## Topic: NeoThS — thermal information for other functions

### Cue Column
- Which thermal questions does this package answer?
- How do `NeoThS`, `NeoThDev` and `NeoTDev` differ?
- Where do you look for the fan?
- Why does the start-stop function get one answer and not many temperatures?

### Notes Section

#### 1. Essence
An engine must warm up fast and must never get too hot. The **thermal system** moves the heat with coolant, a radiator
and air. AUTOSAR names the engine temperature as common data of the engine (EXP_AIPowertrain 5.3.3). The coordination
of thermal energy belongs to the vehicle level (6.3.4), because cabin and battery need heat or cooling too.
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoThS` holds **thermal information and coordination** at the level of the system. It gives other functions a
prepared answer, so that they do not have to look at many temperatures themselves.

The name *thermal system* promises more than one package can hold. Three packages are easy to mix up:

| Package | Question |
|---|---|
| `NeoTDev` | How warm is it? Temperature sensors and temperature models |
| `NeoThDev` | What do the thermal devices do, for example a fan? |
| `NeoThS` | What does this mean for other functions? |

The demand for a fan is not formed here. A project decides where such a function lives. The package is therefore not
the place to look for a complete control of the coolant temperature.

##### Position
Cluster *Powertrain and Vehicle*, between the temperature devices and the functions that need a thermal answer.

```mermaid
flowchart LR
    TMP["NeoTDev:<br/>temperatures"] --> SSE["NeoCoTS_EnaSSE:<br/>answer for start-stop"]
    OTH["Values of<br/>other devices"] --> SSE
    TMP --> CLN["NeoTSDa_tClnt:<br/>coolant temperature"]
    COM["NeoComVeh:<br/>vehicle signals"] --> AIR["Functions for an<br/>optional device"]
    SSE --> ENG["NeoCoEng:<br/>engine state"]
    CLN --> USE["Readers of system<br/>temperatures"]
    AIR --> DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class SSE,CLN,AIR,ENG,USE app
    class TMP,OTH,COM,DSM ecu
```
*Three independent paths. Only the upper one combines several values into one answer.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoCoTS_EnaSSE` | Coordinator: gives the start-stop function one thermal answer |
| `NeoTSDa_tClnt` | Provides the coolant temperature under a name of the thermal system |
| Folders for an optional device | State and diagnosis of the device. A project chooses if it has such a device |
| `__NeoThS` | Shared header and description of the package |

`CoTS` is the coordinator of the thermal system, `Clnt` the coolant, and `SSE` belongs to start and stop of the
engine.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). All components were generated from
function models. The coordinator is the best folder to read first. Its description file lists the inputs and the
answer.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants select optional sensors and devices. Calibration data holds
the parameters. Both are decisions of a project. Signals of a device that is connected to a network are
defined in the network data of `NeoComVeh`.

##### Interfaces in and out
- **In**: temperatures from `NeoTDev`, and values from other packages such as `NeoAirSnsr`.
- **In**: signals of an optional device from `NeoComVeh`.
- **Out**: the thermal answer for start-stop, for `NeoCoEng`.
- **Out**: coolant temperature under a system name.
- **Out**: results of checks for the fault management.

The answer for start-stop is a useful design. The start-stop logic knows one signal. If a new thermal reason is
needed, only the coordinator changes.

##### Scheduling
The components run in cyclic tasks of different speed. A temperature changes slowly, so a slow task is enough for it.
The answer for start-stop is needed earlier and runs faster.

##### AUTOSAR mapping
AUTOSAR leaves the coordination of thermal energy to the vehicle level (EXP_AIPowertrain 6.3.4), so a project decides
where it lives. The components have the older form with processes and messages.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): the general idea of
  the thermal system
- [Device encapsulation](../../08_Device-Encapsulation/README.md) with `NeoThDev` and `NeoTDev`: the devices and the
  temperatures
- [NeoElSS](02_NeoElSS.md): the same split between system and device for the electrical supply
- [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md): who uses the thermal
  answer

#### 4. Elsewhere
An old engine needs no software for this subject. A wax thermostat opens by itself, and a fan is driven by a belt.

### Summary Section
<!-- Written by me, from memory, after practising. -->
