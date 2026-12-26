---
id: atlas-exhaust-system-n-05-neoexhmgt
title: "NeoExhMgT — control of the exhaust temperature"
kind: package
packages: [NeoExhMgT, NeoExhMod, NeoPFlt, NeoInjSet, NeoInjSys]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3" }
  code:
    - { package: NeoExhMgT, path: "NeoExhMgT/__NeoExhMgT" }
    - { package: NeoExhMgT, path: "NeoExhMgT/__NeoETCtl" }
status: reviewed
---

# Cornell Notes

## Topic: NeoExhMgT — control of the exhaust temperature

### Cue Column
- Why does the exhaust need a temperature control?
- Which package wants a temperature, and which one realises it?
- Which header shows all building blocks at once?
- Where is the size of a map defined, and where its values?

### Notes Section

#### 1. Essence
Catalysts and filters work well only in a certain range of temperatures. The exhaust of an engine is often too cold
for them. An **exhaust temperature management** brings the gas to a wanted temperature with little extra fuel. It has
to collect the wishes of several devices, because an engine has only one stream of exhaust gas.
General topic: [Exhaust aftertreatment](../../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoExhMgT` contains the **control of the exhaust temperature**. It takes the wanted temperatures of other packages,
compares them with the temperatures of the exhaust line and calculates what the engine should do.

It does not own the other steps of the chain:

| Step | Package |
|---|---|
| Know the temperature | `NeoExhDvT` (sensors), `NeoExhMod` (models) |
| Want a temperature | Packages of the devices, for example `NeoPFlt` |
| Control the temperature | `NeoExhMgT` |
| Realise it | Packages of the injection and of the air path |

This page names the building blocks. It does not describe the control law or when the control is active.

##### Position
Cluster *Exhaust System*. The package connects the devices in the exhaust with the engine.

```mermaid
flowchart LR
    WSH["NeoPFlt and others:<br/>wanted temperatures"] --> DES["Desired<br/>temperature"]
    MOD["NeoExhMod, NeoExhDvT:<br/>temperatures"] --> CTL["Control"]
    LAM["NeoEGSPrepn:<br/>oxygen signal"] --> CTL
    DES --> CTL
    CTL --> COO["Coordination<br/>of the outputs"]
    COO --> INJ["NeoInjSet, NeoInjSys:<br/>injection"]
    CTL --> MON["Monitoring"]
    MON --> DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cdd fill:#fff3b0,color:#4a3f10
    class WSH,DES,CTL,LAM,COO,INJ,MON,MOD app
    class DSM svc
```
*Wishes come from the left, and requests to the engine leave on the right. The package itself moves no actuator.*

##### Folder tree
Most folders start with the prefix `NeoETCtl` (*exhaust temperature control*).

| Group | Role |
|---|---|
| Desired value | Chooses one desired temperature from the wishes |
| Control loops | Calculate the correction |
| Coordination | Brings the results together and gives them to other packages |
| State and initialisation | State of the control, and start values |
| Monitoring | Diagnosis of the temperature control |
| Axis-point folders | Constants for the sizes of curves and maps |
| `__NeoETCtl`, `__NeoExhMgT` | Common headers and shared data |

The common header in `__NeoETCtl` includes the headers of the building blocks of the control. It is the fastest way
to an overview.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). The package uses the whole
set of headers, from `_pub` for everybody to `_priv` for one component. Some components also have headers with inline
functions (`_inl`). They hold parts of the calculation and have a description file of their own.

##### Configuration and generated output
The package has no folder in `NeoConf`, and the build generates only the usual data headers for it.

| I want to change ... | Place |
|---|---|
| The set of building blocks | System constants, when the software is built |
| The size of a map | Axis-point folder, then a new build |
| The values in a map | Calibration data, no new build |

A project can add its own axis points in a separate folder, so the common folder stays unchanged.

##### Interfaces in and out
- **In**: wanted temperatures, for example from `NeoPFlt`.
- **In**: temperatures and flow of the exhaust gas from `NeoExhMod` and `NeoExhDvT`, oxygen from `NeoEGSPrepn`.
- **In**: speed, fuel quantity and operating mode of the engine from `NeoEpm`, `NeoInjSys` and `NeoCoEng`.
- **Out**: requests for the injection, read by `NeoInjSet` and `NeoInjSys`.
- **Out**: the desired temperature, which `NeoOxiCat` uses too.

The torque model `NeoTME` also reads a requested fuel quantity of this package, because extra fuel can change the
torque.

##### Scheduling
All components run in the same slow task. Pipes and catalysts store much heat, so a faster control would bring no
advantage. The initialisation has processes of its own.

##### AUTOSAR mapping
AUTOSAR counts such functions to the composition *Combustion Engine* (EXP_AIPowertrain 5.3) and leaves their structure
open. The package consists of components of the older kind, with messages and processes. Its pattern is general:
collect requests, choose one, realise it.

##### Related topics
- [NeoExhMod](06_NeoExhMod.md): the temperatures of the exhaust line
- [NeoPFlt](10_NeoPFlt.md): a package that wants a temperature
- [Fuel system packages](../../06_Fuel-System/README.md): `NeoInjSet` and `NeoInjSys`
- [Control theory](../../../../../02_Software/14_Control-Theory/README.md): basics of controllers

#### 4. Elsewhere
A heating system in a house has the same parts: rooms that ask for heat, one controller, and one source of heat for
all of them.

### Summary Section
<!-- Written by me, from memory, after practising. -->
