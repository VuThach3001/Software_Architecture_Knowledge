---
id: atlas-combustion-system-n-04-neolamad
title: "NeoLamAd — fuel quantity correction and smoke limitation"
kind: package
packages: [NeoLamAd, NeoInjSys, NeoEngDem, NeoAirSnsr, NeoEGSPrepn]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoLamAd, path: "NeoLamAd/__NeoLamAd" }
    - { package: NeoLamAd, path: "NeoLamAd/NeoFMA_CtlCalc" }
    - { package: NeoLamAd, path: "NeoLamAd/NeoFMO_CorValCalc" }
    - { package: NeoLamAd, path: "NeoLamAd/NeoSmkLim_AirMsSel" }
    - { package: NeoLamAd, path: "NeoLamAd/NeoSmkLim_InjMassLim" }
status: reviewed
---

# Cornell Notes

## Topic: NeoLamAd — fuel quantity correction and smoke limitation

### Cue Column
- Which two tasks share the name "lambda adaptation"?
- What does lambda say about a mixture?
- In which physical quantity does the torque side receive the smoke limit?
- Which prefix do I search for: the correction or the limitation?

### Notes Section

#### 1. Essence
**Lambda** compares the air in the cylinder with the air that the fuel needs. With too little air a diesel engine
makes smoke. Two tasks follow. First, the real fuel quantity must be known, and a lambda sensor can show an error of
it. Second, the fuel quantity must be limited so that enough air is left.
General topic: [Combustion](../../../12_Application-Software/04_Combustion/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoLamAd` is a package around the ratio of air and fuel. It has these groups:

- the interface for signals that **correct the fuel quantity**
- the **smoke limitation**, which finds the largest fuel quantity for the available air
- a small service function for the workshop tester

The name of the package describes only the first group. Remember the smoke limitation too, because it is easy to look
for it in the wrong place.

##### Position
Cluster *Combustion System*. The package stands between the air side and the fuel side, because both of its main tasks
compare air with fuel.

```mermaid
flowchart LR
    AIR["NeoAirSnsr, air model:<br/>air in the cylinder"] --> SEL["NeoSmkLim_AirMsSel:<br/>air mass for the limit"]
    SEL --> LIM["NeoSmkLim_InjMassLim:<br/>largest fuel quantity"]
    FUL["NeoSmkLim_FullLdRgl:<br/>full-load part"] --> LIM
    LIM -->|"limit"| DEM["NeoEngDem:<br/>limit as torque"]
    LIM -->|"limit"| INJ["NeoInjSys"]
    COR["NeoFMA, NeoFMO:<br/>correction signals"] --> INJ
    COR --> OTH["Exhaust packages"]
    classDef app fill:#cfe8ff,color:#152f43
    class AIR,SEL,LIM,FUL,DEM,INJ,COR,OTH app
```
*Upper part: the smoke limitation ends as a limit. Lower part: the correction signals change a quantity.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoFMA_CtlCalc` | Signals of the fuel mean value adaptation |
| `NeoFMO_CorValCalc` | Signals of the fuel mass observer |
| `NeoSmkLim_AirMsSel` | Provides the air mass for the smoke limitation |
| `NeoSmkLim_FullLdRgl` | Part for the full load of the engine |
| `NeoSmkLim_InjMassLim` | Calculates the limit of the injected fuel mass |
| Folder for global definitions | Constants of the smoke limitation |
| `NeoCoES_AVSCoLSU` | Service function for the workshop tester |
| `__` folders | Shared headers, one folder for each group |

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). The prefixes separate the
groups:

| Prefix | Group |
|---|---|
| `NeoFMA` | Fuel mean value adaptation: correct the fuel quantity over a long time |
| `NeoFMO` | Fuel mass observer: an estimate of the fuel mass that was really injected |
| `NeoSmkLim` | Smoke limitation |
| `NeoCoES` | Coordination in the exhaust system |

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. System constants select parts of the
package when the software is built. Calibration data holds the maps of the smoke limitation.

##### Interfaces in and out
- **In**: air mass from `NeoAirSnsr` and from the air model, engine speed from `NeoEpm`, temperatures from `NeoTDev`,
  fuel quantity from `NeoInjSys`, operating mode from `NeoCoEng`.
- **Out**: the limit of the fuel quantity. In `NeoEngDem`, the component `NeoEngReq_SmkLimCalc` turns it into a
  **torque limit**.
- **Out**: correction signals for the fuel quantity, to `NeoInjSys` and to packages of the exhaust system.

The conversion in `NeoEngDem` is worth remembering. The demand side works with torque, so a limit in fuel must be
translated before the two can be compared.

##### Scheduling
The smoke limitation is **periodic**, although its result is a limit for an injection. Other components of the package
are periodic too, or follow the crank angle. The schedule files in the `__` folders show the processes of each group.

##### AUTOSAR mapping
In AUTOSAR the coordination of air and fuel for a wanted torque belongs to the *Engine Torque Mode Management*
(EXP_AIPowertrain 5.3.2). A smoke limit is one of the limits in this task. AUTOSAR does not describe how to calculate
it.

##### Related topics
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): lambda and smoke in general
- [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md): the use of the corrected
  quantity
- [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md): the torque limits
- [Exhaust system packages](../../04_Exhaust-System/README.md): the preparation of the lambda signal

#### 4. Elsewhere
A petrol engine with a three-way catalyst controls lambda closely around one. There the lambda control is a central
function and not only a correction.

### Summary Section
<!-- Written by me, from memory, after practising. -->
