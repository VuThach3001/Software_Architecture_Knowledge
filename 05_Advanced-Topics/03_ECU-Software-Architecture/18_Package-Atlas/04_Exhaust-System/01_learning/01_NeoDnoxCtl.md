---
id: atlas-exhaust-system-n-01-neodnoxctl
title: "NeoDnoxCtl — control of the urea dosing system"
kind: package
packages: [NeoDnoxCtl, NeoSCRDev, NeoDosCpt, NeoSCRCtl, NeoSysB]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoDnoxCtl, path: "NeoDnoxCtl/__NeoDnoxCtl" }
    - { package: NeoConf, path: "NeoConf/NeoDnoxCtl" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDnoxCtl — control of the urea dosing system

### Cue Column
- Which three packages share the work of the dosing system?
- Which folder group do I open for pressure, quantity or heating?
- What is configured in `NeoConf/NeoDnoxCtl`?
- Why is there a group of folders only for the workshop?

### Notes Section

#### 1. Essence
An SCR system sprays a solution of urea into the exhaust gas. SCR means *selective catalytic reduction*. The hot gas
turns the urea into ammonia, and the ammonia reacts with the nitrogen oxides (NOx) in a catalyst. Somebody has to keep
the liquid ready, build up a pressure and open a valve for the right time. This is the job of the **dosing control**.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDnoxCtl` is the **control of the urea dosing system**. It decides what the parts of this system should do. It does
not drive them itself:

| Package | Job |
|---|---|
| `NeoDnoxCtl` | Control: states, quantity, pressure, heating |
| `NeoSCRDev` | Sensors and heaters as devices |
| `NeoDosCpt` | Complex driver for the dosing components |

This page is a map of the folders. It leaves out how much is dosed, and under which conditions.

##### Position
Cluster *Exhaust System*. The package stands above the devices and the complex driver.

```mermaid
flowchart LR
    ENG["NeoCoEng, NeoEngTmr:<br/>engine state, times"] --> STA["Operating states<br/>of the system"]
    SEN["NeoSCRDev:<br/>sensors of the urea system"] --> STA
    STA --> QTY["Dosing quantity"]
    STA --> PRS["Pressure"]
    STA --> HTG["Heating"]
    QTY --> DOS["NeoDosCpt:<br/>complex driver"]
    PRS --> DOS
    HTG --> HTR["NeoSCRDev:<br/>heaters"]
    QTY --> INF["NeoSCRCtl:<br/>diagnostic data"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    class ENG,STA,QTY,PRS,HTG,INF app
    class SEN,HTR ecu
    class DOS cdd
```
*One group decides about the state of the whole system. Three groups work on quantity, pressure and heating, and other
packages move the parts.*

##### Folder tree
The package has many folders. The prefix of a folder name shows its group.

| Group | Role | Open it for |
|---|---|---|
| `NeoCoSCR`, `NeoSCRMon` | Operating states of the system. One component leads, and the state functions have a folder each | "In which state is the system?" |
| `NeoUDC` | Dosing: from a wanted quantity to an opening time, and temperature models for the dosing parts | "Why is the opening time so long?" |
| `NeoPFC` and a neighbour | Pressure of the liquid | "Who asks for pressure?" |
| `NeoUHC` | Heating and management of its electrical power | "Who asks for heat?" |
| `NeoDnoxHsi` | Interface between hardware and software: values about flow and pressure in the form that the control needs | "Where does this conversion come from?" |
| `NeoDnoxCtl` | Interfaces of the package to the rest of the software | "Which outside value is used?" |
| Workshop group | Test routines and adjustments that a diagnostic tester starts | "What happens during a service test?" |
| Diagnosis group | One folder for each subject | Faults of the system |
| Folders with `__` | Shared headers of the package and of single groups | Declarations |

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). Three kinds of configuration
files show what a component needs from others:

- `*_eep_confdata.xml`: a place in the non-volatile memory.
- `*_neospecdata.xml`: entries for the fault management or for the diagnostic tester.
- `*_ecucvalues.arxml` in the interface group: a few values for the basic software.

##### Configuration and generated output
This package has a folder of its own in `NeoConf`. `NeoConf/NeoDnoxCtl` contains one subfolder for each of some
heating components. The files describe **blocks of the non-volatile memory**: name, content, start value and the
moment of writing.

The `*_ecucvalues.arxml` file registers the package as a user of the state control `neo_SyC` in `NeoSysB`. From this
entry the build generates a header in `_neoout`. It declares the functions with which this user can ask for some more
time before the ECU switches off.

The parts of the software are selected with system constants when the software is built. Curves and times are in the
calibration data.

##### Interfaces in and out
- **In**: state of the dosing components from `NeoDosCpt`, and values of the urea sensors from `NeoSCRDev`.
- **In**: general values about engine and surroundings, for example from `NeoCoEng`, `NeoEngTmr`, `NeoTDev` and
  `NeoExhMod`.
- **Out**: commands for `NeoDosCpt`, and wanted heating for `NeoSCRDev`.
- **Out**: values about the system for `NeoSCRCtl`, `NeoEGSDia` and `NeoComEOL`.

A value with the prefix of a group comes from this group. So the name of a signal already leads to the right folder.

##### Scheduling
The components run in time-based tasks of different speed. The general rule is physics: a pressure changes quickly and a
temperature slowly. Some components have a process in more than one task, and many have one for the initialisation. The
project schedule shows the assignment.

##### AUTOSAR mapping
AUTOSAR groups all functions for the operation of the engine in one composition, *Combustion Engine* (EXP_AIPowertrain
5.3), and does not describe a dosing control there. The split of the work is still a familiar one: an application
decides, and a complex driver produces the exact signals. The package itself consists of components of the older kind,
with messages and processes.

##### Related topics
- [NeoSCRCtl](12_NeoSCRCtl.md) and [NeoSCRCat](11_NeoSCRCat.md): the other SCR packages of this cluster
- [Device encapsulation packages](../../08_Device-Encapsulation/README.md): `NeoSCRDev`
- [Complex driver packages](../../10_Complex-Drivers/README.md): `NeoDosCpt`
- [Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md): blocks of the non-volatile memory

#### 4. Elsewhere
The same order (state control on top, then quantity, pressure and temperature) is common in many machines that dose a
liquid, for example in process plants.

### Summary Section
<!-- Written by me, from memory, after practising. -->
