---
id: atlas-engine-and-torque-n-02-neoengdem
title: "NeoEngDem — demands that come from the engine itself"
kind: package
packages: [NeoEngDem, NeoTCE, NeoSpdCtl, NeoEpm]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoEngDem, path: "NeoEngDem/__NeoEngDem" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoEngReq_SoftShOff" }
    - { package: NeoEngDem, path: "NeoEngDem/NeoHLSDem_NMaxEng" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEngDem — demands that come from the engine itself

### Cue Column
- Which demands does the engine have, apart from the wish of the driver?
- What do the three folder prefixes mean?
- Why is the wish of the driver not in this package?
- How do you find the writer of a demand signal?

### Notes Section

#### 1. Essence
The driver is not the only one who wants something from the engine. The engine has demands of its own: it should stop
without a jerk, and in some modes it should run differently. Such demands are expressed as a
**torque** or as a **speed**, so that a coordinator can compare them with all others.
General topic: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEngDem` holds demands of the engine itself on torque and speed. It only forms the demands. The decision which
demand wins is made elsewhere: for the torque in `NeoTCE`, for the speed in `NeoSpdCtl`.

The name suggests "all demands on the engine", but that is not the content. The wish of the driver comes from the
vehicle and powertrain functions. This page names the roles only and leaves out how a demand is calculated.

##### Position
Cluster *Engine and Torque*, application layer. The package stands beside the torque path and feeds it.

```mermaid
flowchart LR
    POS["NeoEpm:<br/>engine speed"] --> REQ["NeoEngReq_...<br/>torque demands"]
    VEH["Vehicle and<br/>powertrain state"] --> REQ
    SPD["NeoHLSDem_...<br/>speed demand"]
    REQ --> TQC["NeoTCE:<br/>torque coordination"]
    SPD --> CTL["NeoSpdCtl:<br/>speed control"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef cdd fill:#fff3b0,color:#4a3f10
    class REQ,VEH,SPD,TQC,CTL app
    class POS cdd
```
*Each demand goes to the coordinator that works with its unit: torque to `NeoTCE`, speed to `NeoSpdCtl`.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoEngReq_SoftShOff` | Torque demand for a smooth stop of the engine |
| `NeoEngReq_SmkLimCalc` | Expresses a quantity of fuel as a torque |
| `NeoEngReq_TPMod` | Demands in special modes of the vehicle |
| `NeoEngPrt_...` | Protection of the engine. This page gives no details |
| `NeoHLSDem_NMaxEng` | Speed demand on the level of the engine |
| Axis point folder | Shared axis points for maps |
| `__NeoEngDem` | Shared headers and data |

`Req` stands for request, `Prt` for protection. `HLSDem` belongs to the speed demands, and `NeoSpdCtl` uses the same
prefix for its own signals.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). The shared folder has
separate headers for the package, for the requests, for the protection part and for a small library. A component can therefore
include what it needs and not one large header.

##### Configuration and generated output
The package has no folder in `NeoConf` and no generator of its own. System constants select parts when the software is
built, and calibration data holds the project values. The descriptions `*_neoparvar.xml` of the components go into
the common build steps for variables and calibration.

##### Interfaces in and out
- **In**: the engine speed from `NeoEpm`, the torque set point from `NeoTCE`, and states of the vehicle and the powertrain
  from `NeoVehDev` and `NeoPwrTrn`.
- **Out**: the torque demand for a smooth stop to `NeoTCE`, and the speed demand to `NeoSpdCtl`.

One warning helps in practice. The prefix of a signal shows which package once defined the interface. It does not prove
that this package writes the value today, because a project can connect another writer. Look for the writer in the
generated cross reference in `_neolog` before you change a component.

##### Scheduling
The package has no common rhythm. Some parts are engine-synchronous, others are time-based. Look up each component in the
schedule before you compare two of its signals.

##### AUTOSAR mapping
EXP_AIPowertrain describes the calculation of the engine torque set point and the control of the engine speed together
in *Engine Torque Mode Management* (5.3.2). Here they are separate packages: demands, torque coordination and speed
control. The package is an application component of the older kind, with messages and processes.

##### Related topics
- [NeoTCE](07_NeoTCE.md): takes the torque demands
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md): driver wish and speed control
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): how fuel becomes torque

#### 4. Elsewhere
Torque-based engine software usually separates the forming of a demand from the decision between demands. New demands can
then be added without a change in the coordinator.

### Summary Section
<!-- Written by me, from memory, after practising. -->
