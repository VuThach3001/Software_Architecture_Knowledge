---
id: atlas-powertrain-and-vehicle-n-02-neoelss
title: "NeoElSS — the electrical supply as a system"
kind: package
packages: [NeoElSS, NeoElDev, NeoEpm, NeoCoEng, NeoThDev]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.3.3, 6.3.4" }
  code:
    - { package: NeoElSS, path: "NeoElSS/NeoAlt_Demand" }
    - { package: NeoElSS, path: "NeoElSS/NeoBatt_DataAcq" }
    - { package: NeoElSS, path: "NeoElSS/NeoCoESS_Dem" }
    - { package: NeoElSS, path: "NeoElSS/NeoCoESS_RcptMng" }
    - { package: NeoElSS, path: "NeoElSS/NeoCoESS_RecupUReq" }
status: reviewed
---

# Cornell Notes

## Topic: NeoElSS — the electrical supply as a system

### Cue Column
- Why does engine software care about the generator?
- Which package measures the battery voltage, and which one uses it for decisions?
- Which folder holds the torque of the generator?
- How can the electrical supply influence the idle speed?

### Notes Section

#### 1. Essence
The generator turns mechanical power into electrical power, so it is a **load on the crankshaft**. The battery is a
buffer. AUTOSAR counts the torque of the generator among the ancillary torque losses (EXP_AIPowertrain 3.2) and the
battery voltage among the common data that an engine needs (5.3.3).
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoElSS` looks at the electrical supply as a **system**. It answers questions of the engine software: how much torque
does the generator take, does the supply have a wish for the engine speed, and which voltage do other functions ask
for?

Two packages share the subject. Do not mix them up:

| Package | Job |
|---|---|
| `NeoElDev` | Device: provides the battery voltage and correction factors |
| `NeoElSS` | System: torque, wishes and energy management |

This page describes the structure. It leaves out the conditions and the strategy.

##### Position
Cluster *Powertrain and Vehicle*, between the devices of the electrical system and the functions that plan torque and
speed.

```mermaid
flowchart LR
    DEV["NeoElDev:<br/>battery voltage"] --> ACQ["NeoBatt_DataAcq"]
    ALT["Generator<br/>data"] --> DEM["NeoAlt_Demand:<br/>generator torque"]
    ACQ --> COO["NeoCoESS_Dem:<br/>torque and speed wish"]
    DEM --> COO
    DEM --> ENE["NeoCoESS_RcptMng:<br/>energy management"]
    REQ["Functions that ask<br/>for a voltage"] --> VOL["NeoCoESS_RecupUReq:<br/>collect the requests"]
    VOL --> ENE
    COO --> USE["Functions for torque,<br/>speed and energy"]
    ENE --> USE
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class ACQ,DEM,COO,VOL,ENE,USE,REQ app
    class DEV,ALT ecu
```
*The generator torque is calculated once and used in two places. Voltage requests have a path of their own.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoAlt_Demand` | Torque that the generator takes from the engine |
| `NeoBatt_DataAcq` | Takes the battery voltage into the supply system |
| `NeoCoESS_Dem` | Coordinates the demands of the supply: torque for the sum of all accessories, and a wish for the engine speed |
| `NeoCoESS_RcptMng` | Energy management, for example for recuperation |
| `NeoCoESS_RecupUReq` | Collects requests of other functions for the supply voltage |
| `__NeoElSS`, `__NeoBatt` | Shared headers and descriptions |

In the names, `Alt` is the alternator, another word for generator. `CoESS` is the coordinator of the electrical supply
system. **Recuperation** means that the generator uses the energy of the moving vehicle while it slows down.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). Most components were generated from
a function model. `NeoBatt_DataAcq` is written by hand and has a public and an internal header. This is a good first
folder to read, because it shows all file roles with very little code.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants select which functions are built.
Calibration data holds the parameters. A project chooses which generator interface
and which kind of energy management it needs. The build creates a data header and a message header for the components
in `_neogen`.

##### Interfaces in and out
- **In**: battery voltage from `NeoElDev`, engine speed from `NeoEpm`, engine state from `NeoCoEng`, temperatures from
  `NeoTDev`, the gear from `NeoPwrTrn`.
- **In**: values of other functions that can lead to a voltage request, for example from `NeoThDev`.
- **Out**: torque of the generator, for functions that need the loads on the crankshaft, for example in `NeoTWCor`.
- **Out**: wishes for the engine speed and the state of the energy management.

A wish is not a command. The package says what the electrical supply would like. It does not set the engine speed
itself.

##### Scheduling
Generator torque and the coordination run in a faster cyclic task than the energy management and the voltage requests.
A new electrical load acts on the crankshaft at once, but a battery changes its state slowly. Nothing is bound to the
crank angle.

##### AUTOSAR mapping
AUTOSAR names the loads of the accessories as a term for torque signals (EXP_AIPowertrain 3.2). It places the
coordination of electrical energy at the vehicle level, outside of the powertrain interfaces (6.3.4). In this
architecture a part of it lives in the engine software. The components have the older form with processes and
messages.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): the general idea of
  the electrical supply
- [Device encapsulation](../../08_Device-Encapsulation/README.md) with `NeoElDev`: where the voltage comes from
- [NeoSpdCtl](05_NeoSpdCtl.md): the desired engine speed
- [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md): torque of the engine

#### 4. Elsewhere
A separate energy manager in another control unit is common too. It knows the state of the battery and sends a set
point to the generator. The engine software then needs only the torque.

### Summary Section
<!-- Written by me, from memory, after practising. -->
