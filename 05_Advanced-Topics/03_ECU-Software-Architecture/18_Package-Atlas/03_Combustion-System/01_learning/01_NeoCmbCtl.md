---
id: atlas-combustion-system-n-01-neocmbctl
title: "NeoCmbCtl — cylinder pressure and closed-loop combustion control"
kind: package
packages: [NeoCmbCtl, NeoCmbEst, NeoEpm, NeoInjSys, NeoInjSet, NeoTME]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoCmbCtl, path: "NeoCmbCtl/__NeoCmbCtl" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/__NeoCpp" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/__NeoPSC" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCmbSig_CoorrAg" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoPosMCCtl_Gov" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoPSC_Co" }
    - { package: NeoConf, path: "NeoConf/NeoCmbCtl" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCmbCtl — cylinder pressure and closed-loop combustion control

### Cue Column
- What does the centre of combustion tell about a combustion?
- Which three groups of components does the package have?
- Which files of this package are input for a generator?
- Where does a correction of this package take effect?

### Notes Section

#### 1. Essence
The same injection does not always give the same combustion. Fuel, wear and temperature change it. A closed loop can
correct this: measure what happened in the cylinder and change the next injection. Two results are useful. The
**centre of combustion** is the crank angle at which half of the energy is released. The **inner torque** is the
torque that the gas gives to the piston.
General topic: [Combustion](../../../12_Application-Software/04_Combustion/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCmbCtl` contains two large tasks that belong together:

- **Cylinder pressure processing**: from the electrical signal to results such as the heat release and the inner
  torque.
- **Combustion control**: a closed loop for each cylinder, one for the centre of combustion and one for the inner
  torque.

A project chooses if it has cylinder pressure sensors. This page shows the structure and leaves out the control law.

##### Position
Cluster *Combustion System*. The package is a loop around the injection: it reads what happened and corrects what
comes next.

```mermaid
flowchart LR
    P["Cylinder pressure<br/>signal"] --> CPP["NeoCpp folders:<br/>pressure processing"]
    EPM["NeoEpm:<br/>crank angle"] --> CPP
    CPP --> SIG["NeoCmbSig folders:<br/>signals for the control"]
    EST["NeoCmbEst:<br/>estimated centre"] --> SIG
    SIG --> CTL["NeoPosMCCtl, NeoTrqInrCtl:<br/>closed loops"]
    DES["NeoPosnCmb folders:<br/>desired centre"] --> CTL
    CTL -->|"corrections"| INJ["NeoInjSys, NeoInjSet"]
    INJ -.->|"next combustion"| P
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class CPP,EPM,SIG,EST,CTL,DES,INJ app
    class P ecu
```
*The dotted arrow closes the loop. It goes through the engine and not through the software.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoCpp_…` | Pressure processing: take in the signal, correct it, keep it in buffers, calculate the results, check the sensor |
| `NeoCmbSig_…` | Combustion signals for the control. They hide where a value comes from |
| `NeoPosnCmb_…` | The desired centre of combustion |
| `NeoPosMCCtl_…`, `NeoPosMCIni_…` | Control of the centre, and its start values |
| `NeoTrqInrCtl_…`, `NeoTrqInrIni_…`, `NeoTrqInrAdap_…` | Control of the inner torque, its start values and its adaptation |
| `NeoPSC_…` (also written `NeoPsc_…`) | Coordination of the control, sizes of maps, and settings for the evaluation of the heat release |
| `__NeoCmbCtl` | A generator with its rules and templates |
| Other `__` folders | Shared headers and data, one folder for each group |

Read the prefix first. It tells you the group, and the group tells you the task.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). Files that only this package
has:

- `*auto_confdata.xml`: input for the generator. The file lies in the folder of the component that uses the result, or
  in the `__` folder of its group.
- `neocmbctl_process.pm`, a rule file and templates: the generator itself, in `__NeoCmbCtl`.
- `neocmbctl.neobam`: tells the build when the generator must run.

##### Configuration and generated output
The control components need calibration data for each operating mode of the engine. It is not practical to write this
code by hand. So the generator reads the `*auto_confdata.xml` files and writes:

| Generated file | Content |
|---|---|
| `<component>auto_neoparvar.xml` | Description of the calibration data for each operating mode |
| `<component>auto_inl.h` | Small functions that return the data of the requested mode |
| `neocmbctl_auto_conf.c` and `.h` | Common part |

The files are in `_neoout`. Do not change them there. The project configuration is in `NeoConf/NeoCmbCtl`. It connects
the pressure processing with the fast analogue-to-digital converter and places its buffers in memory.

##### Interfaces in and out
- **In**: crank angle and engine speed from `NeoEpm`, planned injections from `NeoInjSys`, operating mode from
  `NeoCoEng`, air values from `NeoAirSnsr`, estimated values from `NeoCmbEst`.
- **Out**: corrections for the injection, to `NeoInjSys` and `NeoInjSet`.
- **Out**: the inner torque from the `NeoCmbSig` folders, for example to the torque model `NeoTME`.
- **Out**: results of the sensor checks to the fault management, and values for the workshop tester.

##### Scheduling
Most components are **engine-synchronous**. A result belongs to one combustion of one cylinder, so the calculation
follows the crank angle and not a clock. A few supporting parts are periodic. The buffers separate the fast collection
of samples from the later calculation.

##### AUTOSAR mapping
AUTOSAR describes the coordination of air, fuel and ignition and the calculation of the real engine torque as *Engine
Torque Mode Management* (EXP_AIPowertrain 5.3.2). A control for each cylinder is a detail below this level. The
converter driver is configured with an ARXML file. The components of the control are of the older kind with messages
and processes.

##### Related topics
- [NeoCmbEst](02_NeoCmbEst.md): the values from a model
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): combustion and its control in general
- [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md): where the corrections take
  effect
- [Code generation](../../../05_Code-Generation/README.md): how a generator becomes part of the build

#### 4. Elsewhere
Many engines have no cylinder pressure sensor. They use fixed maps for the injection, and corrections from the
crankshaft speed.

### Summary Section
<!-- Written by me, from memory, after practising. -->
