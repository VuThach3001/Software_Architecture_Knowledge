---
id: atlas-fuel-system-n-02-neoinjcor
title: "NeoInjCor — the same work from each cylinder"
kind: package
packages: [NeoInjCor, NeoInjHyd, NeoEpm, NeoInjSet]
sources:
  code:
    - { package: NeoInjCor, path: "NeoInjCor/__NeoInjCor" }
    - { package: NeoInjCor, path: "NeoInjCor/__NeoFBC" }
    - { package: NeoInjCor, path: "NeoInjCor/NeoFBC_Equal" }
status: reviewed
---

# Cornell Notes

## Topic: NeoInjCor — the same work from each cylinder

### Cue Column
- Why do cylinders differ, although they get the same demand?
- Which signal shows the difference?
- Which corrections are not in this package, although its name suggests it?
- Who uses the result?

### Notes Section

#### 1. Essence
Injectors are never exactly equal, so each cylinder gets a little more or less fuel than demanded. The crankshaft shows
this: a cylinder with more fuel accelerates it more. **Cylinder balancing** looks at this pattern in the engine speed and
corrects the quantity for each cylinder. The engine then runs more smoothly.
General topic: [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoInjCor` holds the cylinder balancing: corrections of the fuel quantity for each cylinder, found from the engine speed.

The name "injection correction" promises more than the package holds. There are several kinds of corrections, and each one
lives where its cause is known:

| Correction for | Package |
|---|---|
| Differences between the cylinders, seen in the engine speed | `NeoInjCor` |
| Tolerance and behaviour of one injector | `NeoInjHyd` |
| Environment, for example temperature and air pressure | `NeoInjSet` |

How the balancing calculates its result is not described on this page.

##### Position
Cluster *Fuel System*, application layer. The package is small and stands beside the main path of the injection.

```mermaid
flowchart LR
    POS["NeoEpm:<br/>engine speed"] --> WHL["NeoFBC_WheelLrn:<br/>errors of the wheel"]
    POS --> EQ["NeoFBC_Equal:<br/>balancing"]
    WHL --> EQ
    FUEL["NeoInjHyd:<br/>fuel property"] --> CO["NeoFBC_EnhdCoorr:<br/>coordination"]
    CO --> EQ
    EQ -->|"correction for<br/>each cylinder"| DUR["NeoInjHyd:<br/>quantity to duration"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef cdd fill:#fff3b0,color:#4a3f10
    class WHL,EQ,FUEL,CO,DUR app
    class POS cdd
```
*The engine speed is the measured value, and the correction goes to the package that calculates the duration.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoFBC_Equal` | The balancing itself |
| `NeoFBC_WheelLrn` | Errors of the toothed wheel, which would look like differences between cylinders |
| `NeoFBC_EnhdCoorr` | Coordination of the balancing |
| A further `NeoFBC_...` folder | Wish for a suitable operating point |
| Folders for axis points and definitions | Shared axis points for maps, constants of the package |
| `__NeoFBC`, `__NeoInjCor` | Shared headers and data |

All working folders have the prefix `NeoFBC_`. No component starts with the name of the package, so search for
the prefix.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). Headers are sorted by visibility: a public
header for other packages, a protected one for the own package, and a private one for the component. A further header
collects what the component imports.

##### Configuration and generated output
The package has no folder in `NeoConf` and no generator of its own. System constants select parts at build time, and
calibration data holds the project values.

##### Interfaces in and out
- **In**: the engine speed from `NeoEpm`, a fuel property from `NeoInjHyd`, and the quantity
  from `NeoInjSys`.
- **Out**: one correction of the quantity for each cylinder. The main reader is `NeoInjHyd`, which adds it on the way to
  the injection duration.

The correction is a small change of a quantity. It makes the cylinders equal and is not a torque demand. If the whole
engine delivers too little torque, the cause is not here.

##### Scheduling
The balancing is engine-synchronous, because each value belongs to one cylinder. The wish for an operating point is
time-based. Separate initialisation processes prepare the start values.

##### AUTOSAR mapping
The application interfaces of AUTOSAR do not describe a balancing function. The package is an application component of the
older kind, with messages and processes.

##### Related topics
- [NeoInjHyd](03_NeoInjHyd.md): takes the correction, and holds the corrections of the injector
- [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): how the engine speed is measured
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): other ways to observe a cylinder

#### 4. Elsewhere
Balancing with the engine speed needs no extra sensor. The alternative is to measure the pressure in the cylinder, which
gives more information but costs a sensor.

### Summary Section
<!-- Written by me, from memory, after practising. -->
