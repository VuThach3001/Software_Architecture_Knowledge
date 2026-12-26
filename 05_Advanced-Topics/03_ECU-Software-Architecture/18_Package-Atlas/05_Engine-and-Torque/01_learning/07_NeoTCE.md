---
id: atlas-engine-and-torque-n-07-neotce
title: "NeoTCE — one torque for the slow path, one for the fast path"
kind: package
packages: [NeoTCE, NeoTME, NeoEngDem, NeoEngStrt, NeoSpdCtl, NeoBstCtl]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.3, 5.3.2" }
  code:
    - { package: NeoTCE, path: "NeoTCE/__NeoTCE" }
    - { package: NeoTCE, path: "NeoTCE/NeoCoETS_TrqCalc" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthLead_TrqCalc" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthSet_TrqCalc" }
status: reviewed
---

# Cornell Notes

## Topic: NeoTCE — one torque for the slow path, one for the fast path

### Cue Column
- Why does one demand become two torque values?
- What do "lead" and "set" mean in the folder names?
- What is the difference between `NeoTCE` and `NeoTME`?
- Who reads a torque without controlling it?

### Notes Section

#### 1. Essence
Torque is the common language of engine software. Demands from different places can be compared when they are all torques.
An engine reacts with two speeds: air needs time to arrive, fuel can change with the next combustion. AUTOSAR therefore
speaks of **slow** and **fast** torque requests (EXP_AIPowertrain 3.3).
General topic: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoTCE` is the torque coordination of the engine. It takes the demands, converts them to the **inner torque**, the torque
that combustion must produce, and hands over one value for the slow path and one for the fast path.

It does not know how much fuel a torque needs. That is the job of [NeoTME](08_NeoTME.md). The rules of the coordination
are project data and are left out.

##### Position
Cluster *Engine and Torque*, application layer. The package is small, but it sits in the middle of the torque path.

```mermaid
flowchart LR
    DEM["Torque<br/>demands"] --> CON["NeoCoETS_TrqCalc:<br/>to inner torque"]
    IDLE["NeoSpdCtl:<br/>idle governor"] --> CON
    CON --> SLOW["NeoPthLead_...<br/>slow path"]
    CON --> SET["NeoPthSet_...<br/>fast path"]
    START["NeoEngStrt:<br/>start torque"] --> SLOW
    START --> SET
    ENG["NeoEngDem:<br/>smooth stop"] --> SET
    SLOW --> AIR["NeoBstCtl:<br/>air and boost"]
    SLOW --> TQM["NeoTME:<br/>torque to quantity"]
    SET --> TQM
    classDef app fill:#cfe8ff,color:#152f43
    class DEM,IDLE,CON,SLOW,SET,START,ENG,AIR,TQM app
```
*After the conversion the two paths are separate components. Air follows the slow path, fuel follows the fast one.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoCoETS_TrqCalc` | Takes the demands and converts them to inner torque |
| `NeoPthLead_TrqCalc` | Lead path: the slow torque value |
| `NeoPthSet_TrqCalc` | Set path: the fast torque value |
| `NeoPthSet_OvrRunCoord` | Finds the overrun, when the wheels drive the engine |
| `NeoCoETS_StTrqLimCalc` | Status and relative load for other functions |
| `__NeoTCE` | Shared data |

The words of the package differ from the words of AUTOSAR: *lead* is the slow path, *set* is the fast path. If you
remember this pair, you can read most signal names of the torque path.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). Each folder holds one component with its
description. The package has no library and no device parts.

##### Configuration and generated output
The package has no folder in `NeoConf` and no generator of its own. System constants select variants at build time, and
calibration data holds the project values.

##### Interfaces in and out
- **In**: torque demands. A project decides where they come from.
  Further inputs are the idle governor in `NeoSpdCtl`, the start torque of `NeoEngStrt`, the demand of `NeoEngDem` for a
  smooth stop, and the engine state of `NeoCoEng`.
- **Out**: the two torque values to `NeoTME`, the slow value also to `NeoBstCtl`, and the overrun state to many packages.

Most readers do not control the torque. Injection, exhaust and oil functions read it as a measure of the **load**: it
tells them how hard the engine works. A change of a torque signal therefore reaches much further than the torque path.
Search the cross reference for all readers first.

##### Scheduling
The conversion runs in a fast task. The set path also has an engine-synchronous part, because its value must fit the next
combustion. The slow path is time-based.

##### AUTOSAR mapping
The package covers a part of *Engine Torque Mode Management* (EXP_AIPowertrain 5.3.2), the calculation of the torque set
point. AUTOSAR describes the interfaces of such a function, not its inside. The package is an application component of
the older kind, with messages and processes.

##### Related topics
- [NeoTME](08_NeoTME.md): from torque to quantity and back
- [NeoEngDem](02_NeoEngDem.md): demands of the engine itself
- [Air system](../../../12_Application-Software/02_Air-System/README.md): what the slow path prepares

#### 4. Elsewhere
The split into a slow and a fast torque is common in torque-based engine software. In an engine with spark ignition the
fast path can also use the ignition angle.

### Summary Section
<!-- Written by me, from memory, after practising. -->
