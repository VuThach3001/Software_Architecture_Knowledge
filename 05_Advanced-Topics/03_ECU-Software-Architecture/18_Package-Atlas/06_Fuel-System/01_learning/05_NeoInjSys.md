---
id: atlas-fuel-system-n-05-neoinjsys
title: "NeoInjSys — the final quantity and start of each injection"
kind: package
packages: [NeoInjSys, NeoInjSet, NeoInjHyd, NeoTME, NeoCmbCtl]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoInjSys, path: "NeoInjSys/__NeoInjSys" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCtl_qCo" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCrv_MI1" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjSys_CtlQnt" }
status: reviewed
---

# Cornell Notes

## Topic: NeoInjSys — the final quantity and start of each injection

### Cue Column
- Which two inputs meet in this package?
- What is the quantity coordinator for?
- Why do so many packages read from it?
- How do you tell its `NeoInjCrv_` folders from those of `NeoInjSet`?

### Notes Section

#### 1. Essence
The torque path says how much fuel is needed. The set points say in which pattern it should be injected. Somebody must
bring both together and give each injection its own quantity and its own start. This plan must be ready before the
piston arrives, so it is made again for each combustion.
General topic: [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoInjSys` turns the fuel demand and the set points into the final quantity and start of each injection. It also adds
up the injected quantities, because many other functions need to know them.

It does not calculate how long an injector stays open. How the demand is divided between the injections is a product
decision and is not described here.

##### Position
Cluster *Fuel System*, application layer. It is the meeting point of the cluster.

```mermaid
flowchart LR
    TQM["NeoTME:<br/>fuel demand"] --> QCO["NeoInjCtl_qCo:<br/>quantity coordinator"]
    SET["NeoInjSet:<br/>pattern, set points"] --> CRV["NeoInjCrv_...<br/>one part for each<br/>kind of injection"]
    QCO --> CRV
    CMB["NeoCmbCtl:<br/>combustion control"] --> CRV
    CRV --> DUR["NeoInjHyd:<br/>duration"]
    QCO --> AIR["Air functions and<br/>torque model"]
    CRV --> SUM["NeoInjSys_CtlQnt:<br/>sums"]
    SUM --> USE["Exhaust, fuel supply<br/>and others"]
    classDef app fill:#cfe8ff,color:#152f43
    class TQM,QCO,SET,CRV,CMB,DUR,AIR,SUM,USE app
```
*Demand and set points come in on the left. The plan goes to `NeoInjHyd`. Other functions read either the coordinated quantity or the sums.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoInjCtl_qCo` | Quantity coordinator: forms the one quantity that the injection must deliver |
| `NeoInjCrv_...` with the name of an injection | Final quantity and start for this kind of injection |
| `NeoInjCrv_...` libraries and helpers | Shared calculations for the folders above |
| `NeoInjSys_CtlQnt` | Bookkeeping: adds up quantities for other functions |
| Folders for service tests | Tests that a workshop starts with a tester |
| `__NeoInjSys` | Shared headers and data, and a generator |
| Further folders | Shared axis points, definitions, headers and data |

**Watch the prefix.** `NeoInjCrv_` exists here and in `NeoInjSet`. A folder that ends with the name of an injection, such as
`NeoInjCrv_MI1`, is here and forms the final value. A folder with a further ending, such as `NeoInjCrv_MI1Set`, is in
`NeoInjSet` and forms a set point.

##### Files by role
The usual roles are in the [common pattern](../README.md#the-common-pattern). Much of the code is written by hand, because it
must be short and its order is important. The headers are sorted by visibility.

##### Configuration and generated output
The package has no folder in `NeoConf`. Like `NeoInjSet` it has a generator of its own, in `__NeoInjSys`. The generator
reads configuration files of the package and writes C and header files and a report to `_neoout`, for example
`neoinjsys_auto_conf.c`. The project values are calibration data.

##### Interfaces in and out
- **In**: fuel demand from `NeoTME`, pattern and set points from `NeoInjSet`, corrections from the combustion control in
  `NeoCmbCtl`, fuel data from `NeoFlSply`, and speed and cylinder from `NeoEpm`.
- **Out**: quantity and start of each injection to `NeoInjHyd`.
- **Out**: the coordinated quantity of `NeoInjCtl_qCo` to the torque model and the air side, for example `NeoTME`,
  `NeoBstCtl` and `NeoAirMod`.
- **Out**: the sums of `NeoInjSys_CtlQnt` to many packages, for example `NeoExhMod`, `NeoExhMgT` and `NeoFlSply`.

A function that only wants to know "how much fuel was burnt" should read a sum. It should not add up single
injections, because then it depends on the pattern.

##### Scheduling
The package is mostly engine-synchronous, because the plan is made for each combustion. A part of the quantity
coordination is time-based.

##### AUTOSAR mapping
The package is a part of what AUTOSAR calls the realisation of the torque set point, in *Engine Torque Mode Management*
(EXP_AIPowertrain 5.3.2). Single injections are not described there. The package is an application component of the older
kind, with messages and processes.

##### Related topics
- [NeoInjSet](04_NeoInjSet.md): delivers pattern and set points
- [NeoInjHyd](03_NeoInjHyd.md): makes a duration from each quantity
- [Engine and torque packages](../../05_Engine-and-Torque/README.md): `NeoTME`, the origin of the demand

#### 4. Elsewhere
In an engine with only one injection for each combustion this step is almost invisible: the demand is the quantity. It becomes a
package of its own when several injections share the fuel.

### Summary Section
<!-- Written by me, from memory, after practising. -->
