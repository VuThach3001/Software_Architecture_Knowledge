---
id: atlas-fuel-system-n-03-neoinjhyd
title: "NeoInjHyd — from fuel quantity to injection duration"
kind: package
packages: [NeoInjHyd, NeoInjSys, NeoInjCor, NeoFlSply, NeoInjVlv, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoInjHyd, path: "NeoInjHyd/__NeoInjHyd" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_CalcET" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_ProgInj" }
    - { package: NeoConf, path: "NeoConf/NeoInjHyd" }
status: reviewed
---

# Cornell Notes

## Topic: NeoInjHyd — from fuel quantity to injection duration

### Cue Column
- Why is a fuel quantity not enough to drive an injector?
- Which effects change the quantity, although the duration is the same?
- Why do folders with the prefix `NeoInjVlv_` belong to this package?
- What does the injector driver get?

### Notes Section

#### 1. Essence
A function demands a quantity, but an injector understands only time: open now, close later. The quantity depends on the
**duration**, on the pressure in the rail, on the fuel and on the injector itself. A **hydraulic model** describes this
relation, so that software can find the duration for a wanted quantity.
General topic: [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoInjHyd` contains the hydraulic models of the injectors. It turns each planned quantity into a duration and hands the
finished plan to the injector driver. The knowledge how an injector behaves is concentrated here.

The page names the kinds of effects. The models and their data are left out.

##### Position
Cluster *Fuel System*, application layer. Below it follows the complex driver.

```mermaid
flowchart LR
    PLAN["NeoInjSys:<br/>quantity, start"] --> CALC["Quantity to<br/>duration"]
    BAL["NeoInjCor:<br/>balancing"] --> CALC
    SUP["NeoFlSply:<br/>pressure, fuel data"] --> CALC
    EFF["Hydraulic effects and<br/>injector values"] --> CALC
    CALC --> HAND["Hand-over"]
    HAND --> DRV["NeoInjVlv:<br/>injector driver"]
    DRV -->|"status"| EFF
    classDef app fill:#cfe8ff,color:#152f43
    classDef cdd fill:#fff3b0,color:#4a3f10
    class PLAN,BAL,SUP,EFF,CALC,HAND app
    class DRV cdd
```
*Everything that changes the relation between quantity and time comes together in one step.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoInjVlv_CalcET` | The conversion from quantity to duration |
| `NeoInjVlv_AddBal` | Adds the balancing of `NeoInjCor` |
| `NeoInjVlv_ProgInj` | Hands the plan to the driver |
| `NeoInjVlv_...` libraries | Shared rules for the plan, for example the start of an injection |
| `NeoInjHyd_...` | Hydraulic effects and values of the injector, an interface to the tester, an adapter for older signals |
| `NeoIVAdj_...` | Adjustment values that belong to a single injector |
| `NeoQWC_Co` | Effect of pressure waves in the pipes |
| `NeoIVPlaus_...` | Service tests of the cylinders |
| Folders with `__` | Shared headers and data, one for each group |

**Watch the prefix.** Folders named `NeoInjVlv_...` in this package are application software. The injector driver is the
package `NeoInjVlv`, in the layer of the complex drivers. If you search a function by its prefix, check
the package before you draw a conclusion.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). Many functions in this package are called
directly by others, so the headers matter more than usual. Values of a single injector must
survive a restart, so the configuration file of the component also reserves their place in the non-volatile memory.

##### Configuration and generated output
`NeoConf/NeoInjHyd` describes values that a tester can read. The generator for this kind of list belongs to the diagnostic
packages. A small folder beside it lets a project adapt the package in C. The behaviour of the injectors is calibration data.

##### Interfaces in and out
- **In**: quantity and start of each injection from `NeoInjSys`, the correction for each cylinder from `NeoInjCor`, rail
  pressure and fuel data from `NeoFlSply`, temperatures from `NeoTDev`, and status values from `NeoInjVlv`.
- **Out**: the plan for the driver `NeoInjVlv`: which cylinder, when, how long.
- **Out**: information about the injector back to `NeoInjSys` and `NeoInjSet`, so that they plan only what is possible.

After an injector was replaced, a workshop must enter its values. This path goes from the tester through `NeoDiaApl` to
the `NeoIVAdj_...` folders.

##### Scheduling
The path to the driver is engine-synchronous. Effects that change slowly, for example with the temperature, are time-based.

##### AUTOSAR mapping
AUTOSAR counts the realisation of a torque set point with air, fuel and ignition to *Engine Torque Mode Management*
(EXP_AIPowertrain 5.3.2). It does not describe a single injection, so the interface between this package and the driver is
the choice of the supplier. The package is an application component of the older kind.

##### Related topics
- [NeoInjSys](05_NeoInjSys.md): delivers quantity and start
- [Complex driver packages](../../10_Complex-Drivers/README.md): `NeoInjVlv`, the driver
- [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): why an injector needs a special driver

#### 4. Elsewhere
Every controller for direct injection needs this step. A simple system uses one map from quantity and pressure to
duration and adds corrections later.

### Summary Section
<!-- Written by me, from memory, after practising. -->
