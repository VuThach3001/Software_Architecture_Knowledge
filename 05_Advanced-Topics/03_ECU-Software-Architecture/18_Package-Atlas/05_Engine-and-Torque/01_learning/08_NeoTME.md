---
id: atlas-engine-and-torque-n-08-neotme
title: "NeoTME — the torque model between torque and fuel"
kind: package
packages: [NeoTME, NeoTCE, NeoInjSys, NeoCoEng, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoTME, path: "NeoTME/__NeoTME" }
    - { package: NeoTME, path: "NeoTME/NeoCnvSet_Trq2Q" }
    - { package: NeoTME, path: "NeoTME/NeoActMod_Q2Trq" }
    - { package: NeoTME, path: "NeoTME/NeoTME_SrvLib" }
    - { package: NeoConf, path: "NeoConf/NeoTME" }
status: reviewed
---

# Cornell Notes

## Topic: NeoTME — the torque model between torque and fuel

### Cue Column
- In which two directions does a torque model work?
- Which prefix belongs to which direction?
- What does "actual torque" mean, if nobody measures it?
- Which two generators work for this package?

### Notes Section

#### 1. Essence
A **torque model** connects torque and fuel. Forward it answers "how much fuel do I need for this torque?". Backward it
answers "which torque does this fuel give?". The link is the efficiency of the combustion, which depends on the operating
point and on the timing of the injection.
General topics: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md) and
[Combustion](../../../12_Application-Software/04_Combustion/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoTME` is the torque model of the engine. It converts the torque values of `NeoTCE` into fuel quantities for the
injection. In the other direction it calculates the present torque and power from the quantity.

The page shows which folder has which job. The maps and their corrections are project data and are left out.

##### Position
Cluster *Engine and Torque*, application layer. The package is the bridge to the cluster *Fuel System*.

```mermaid
flowchart LR
    TQC["NeoTCE:<br/>torque of both paths"] --> FWD["Forward<br/>NeoCnvSet_, NeoCnvLead_"]
    STM["NeoCoEng:<br/>operating mode"] --> PHY["Base values<br/>NeoPhyMod_"]
    PHY --> FWD
    FWD --> INJ["NeoInjSys:<br/>injection"]
    INJ -->|"quantity"| BWD["Backward<br/>NeoActMod_"]
    FWD -->|"efficiency"| BWD
    BWD --> USE["Actual torque and<br/>power for others"]
    classDef app fill:#cfe8ff,color:#152f43
    class TQC,FWD,STM,PHY,INJ,BWD,USE app
```
*The backward direction uses the efficiency of the forward direction. This keeps "wanted" and "actual" torque comparable.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoCnvSet_...` | Forward conversion for the fast path |
| `NeoCnvLead_...` | Forward conversion for the slow path |
| `NeoPhyMod_...` | Base values, corrections and selection for the operating mode. Also values for heat and inertia |
| `NeoActMod_...` | Backward conversion: actual torque and power |
| `NeoRngMod_...` | Range of the engine over the speed |
| `NeoTME_SrvLib` | Library with model calculations for other functions |
| A further `NeoTME_...` folder | Values for a diagnostic tester |
| `__NeoTME` | Shared data and a generator |
| Further folders with `__` | Shared headers and data, one for each group |

The names contain a small code: `Trq2Q` means torque to quantity, `Q2Trq` means quantity to torque.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). The folder `__NeoTME` is special. Beside
shared headers it holds a build action (`neotme.neobam`), a script and templates.

##### Configuration and generated output
Two generators work for the package:

| Input | Generator | Result |
|---|---|---|
| Sets of maps for the operating modes, in `NeoConf/NeoTME` | In `NeoCoEng_NeoConf`, see [NeoCoEng](01_NeoCoEng.md) | One set of data for each mode |
| Names of the operating modes for the torque structure | In `__NeoTME` | A header, descriptions of variables and a report in `_neoout` |

So a new operating mode touches `NeoConf` in more than one place: the coordinator must know the mode, and the torque model
needs data for it.

##### Interfaces in and out
- **In**: torque of both paths from `NeoTCE`, operating mode and ramp from `NeoCoEng`, the quantity and the timing of the
  injection from `NeoInjSys`, and the speed from `NeoEpm`.
- **Out**: quantities to `NeoInjSys`, and the actual torque to many packages, for example `NeoPwrTrn`, `NeoOil`, `NeoElSS`
  and `NeoEngM`.

The "actual torque" is a result of the model. No sensor measures it. It is as good as the maps and the knowledge
of the injected quantity.

##### Scheduling
The conversions are mostly engine-synchronous, because each result belongs to one of the next combustions. Values such
as power, range and heat change more slowly and are time-based.

##### AUTOSAR mapping
EXP_AIPowertrain counts the realisation of the torque set point and the calculation of the consolidated engine torque to
*Engine Torque Mode Management* (5.3.2). The package is an application component of the older kind, with messages and
processes.

##### Related topics
- [NeoTCE](07_NeoTCE.md): where the torque values come from
- [Fuel system packages](../../06_Fuel-System/README.md): where the quantities go
- [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md): general idea of the injection

#### 4. Elsewhere
Torque models exist in most modern engine controllers. In an engine with spark ignition the model works mainly with air
mass and ignition angle instead of the fuel quantity.

### Summary Section
<!-- Written by me, from memory, after practising. -->
