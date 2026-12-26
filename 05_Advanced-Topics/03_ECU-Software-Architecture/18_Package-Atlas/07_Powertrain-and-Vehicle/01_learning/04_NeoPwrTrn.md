---
id: atlas-powertrain-and-vehicle-n-04-neopwrtrn
title: "NeoPwrTrn — what the engine software knows about the powertrain"
kind: package
packages: [NeoPwrTrn, NeoComVeh, NeoPtDev, NeoEngStrt, NeoCoEng]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.2, 6.3.2" }
  code:
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPtCoornEng_ModCmb" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPtCoornSpd_CmbEng" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPT_TrqRat" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPT_Grip" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoTra_GearInfo" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoCoPOM_OpMode" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoStrtCtl_StA" }
status: reviewed
---

# Cornell Notes

## Topic: NeoPwrTrn — what the engine software knows about the powertrain

### Cue Column
- Which questions about the powertrain does this package answer?
- Which folder do you open for the gear, and which one for the torque ratio?
- How do `NeoPwrTrn`, `NeoEngStrt` and `NeoPtDev` share the start of the engine?
- Why does each value have one owner?

### Notes Section

#### 1. Essence
The **powertrain** is the chain from the engine to the driven wheels, with clutch or converter, gearbox and axle.
AUTOSAR describes a powertrain coordinator with four groups of functions: operation mode, torque, speed and ratio
(EXP_AIPowertrain 5.1). It is not one component but is divided into several (6.3.2).
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoPwrTrn` tells the engine software **what the powertrain does and wants**: the operating mode, the desired engine
speed, the torque ratio, the gear and its shift, and the connection between engine and wheels. It also holds functions
around the **start** of the engine.

A value can be formed here, or it can arrive from another control unit and be prepared here. The readers do not notice
the difference. This page describes the structure and leaves out all conditions.

##### Position
Cluster *Powertrain and Vehicle*, between the vehicle network and the engine functions.

```mermaid
flowchart LR
    COM["NeoComVeh:<br/>vehicle signals"] --> MOD["Mode and<br/>desired speed"]
    COM --> GEA["Gear and<br/>shift"]
    COM --> CON["Connection and<br/>torque ratio"]
    MOD --> STA["Start functions"]
    STA --> DEV["NeoPtDev:<br/>starter"]
    MOD --> ENG["NeoCoEng, NeoEngStrt:<br/>engine state"]
    GEA --> USE["Engine functions<br/>of many clusters"]
    CON --> USE
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class MOD,GEA,CON,STA,ENG,USE app
    class COM,DEV ecu
```
*The package splits one subject into groups. Each group has its own readers.*

##### Folder tree
| Group | Folders | Role |
|---|---|---|
| Mode | `NeoCoPOM_OpMode`, `NeoPtCoornEng_ModCmb` | Operating mode of the powertrain, and whether the engine shall run |
| Speed | `NeoPtCoornSpd_CmbEng` | Desired engine speed from the view of the powertrain |
| Ratio and connection | `NeoPT_TrqRat`, `NeoPT_Grip` | Torque ratio between engine and wheels, and the state of their connection |
| Gear | `NeoTra_GearInfo` and a further folder | Present gear, desired gear, information about a shift |
| Interventions | Further folders | Prepare torque and dynamic requests from the powertrain for the engine |
| Start | `NeoStrtCtl_StA` and further folders | Control of the starter and information around start and stop of the engine |
| Shared data | `__` folders and a folder for axis points | Headers, descriptions and common axes for maps |

`PT` and `Pt` mean powertrain, `Tra` transmission, `StrtCtl` start control. *Grip* means that engine and wheels are
connected.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). All components were generated from
function models. The folder with the axis points is special: it has a description file and no code, because it only
holds shared data.

The package has several `__` folders: one for the package as a whole and others for single groups. They hold shared
headers and descriptions.

##### Configuration and generated output
The package has no folder in `NeoConf`. Much variability sits here, because powertrains differ a lot:

- **System constants** decide at build time which parts are built.
- **Calibration data** holds the parameters of the functions.

A project chooses both. In `_neogen` the build creates a data header for each component and a message header for each
group.

##### Interfaces in and out
- **In**: signals of the vehicle from `NeoComVeh`, engine speed from `NeoEpm`, engine state from `NeoCoEng`, idle
  speed from `NeoSpdCtl`, temperatures from `NeoTDev`.
- **Out**: the gear, for example for `NeoBstCtl`, `NeoElSS` and `NeoEngDem`.
- **Out**: the state of the connection, for example for `NeoInjCor` and `NeoEngM`.
- **Out**: start and stop request for `NeoCoEng` and `NeoEngStrt`, and commands for the starter device in `NeoPtDev`.

The start of the engine is shared by three packages:

| Package | Question |
|---|---|
| `NeoPwrTrn` | Does the powertrain want the engine to run, and may the starter work? |
| `NeoEngStrt` | How does the engine itself start and stop? |
| `NeoPtDev` | How is the starter driven as a device? |

##### Scheduling
Most components run in fast cyclic tasks. The values of a shift change quickly, and values that belong together should
be updated together. Nothing is bound to the crank angle. The exact order is in the schedule file of
`NeoConf/NeoOsShell`.

##### AUTOSAR mapping
The groups of the package match the four groups of the powertrain coordinator well (EXP_AIPowertrain 5.1). AUTOSAR
says that the coordinator sets the wanted ratio and that the transmission system realises it (5.1, 5.2). In the same
way this package informs about the gear and does not move it. The components have the older form with processes and
messages.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): the general idea of
  powertrain coordination
- [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md): state and start of the
  engine
- [Device encapsulation](../../08_Device-Encapsulation/README.md) with `NeoPtDev`: the starter as a device
- [Engine and torque packages](../../05_Engine-and-Torque/README.md) of this atlas

#### 4. Elsewhere
In vehicles with a central drive controller, this coordinator is a program in another control unit. The engine
software then keeps a thin layer that receives its decisions.

### Summary Section
<!-- Written by me, from memory, after practising. -->
