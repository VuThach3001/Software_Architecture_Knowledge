---
id: atlas-combustion-system-n-06-neotwcor
title: "NeoTWCor — correction of the crankshaft wheel"
kind: package
packages: [NeoTWCor, NeoEpm, NeoMisfDet]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1" }
  code:
    - { package: NeoTWCor, path: "NeoTWCor/__NeoTWCor" }
    - { package: NeoTWCor, path: "NeoTWCor/__NeoTAA" }
    - { package: NeoTWCor, path: "NeoTWCor/NeoTAA_Ctl" }
    - { package: NeoTWCor, path: "NeoTWCor/NeoTAA_Adap" }
    - { package: NeoTWCor, path: "NeoTWCor/NeoTWCor_GlbDef" }
status: reviewed
---

# Cornell Notes

## Topic: NeoTWCor — correction of the crankshaft wheel

### Cue Column
- What do the letters TW and TAA stand for?
- Why is a tooth of the wheel never exactly at its place?
- Which component records and which one calculates?
- Who uses the corrected angles?

### Notes Section

#### 1. Essence
The controller measures the engine speed with a **toothed wheel** on the crankshaft. It takes the time from tooth to
tooth. No wheel is perfect: each tooth is a little too early or too late. The software then sees a change of speed
that does not exist. A correction of the tooth angles removes this error.
General topic: [Sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoTWCor` finds the angle errors of the teeth and provides a correction for them. `TW` stands for *trigger wheel*,
another name of the toothed wheel. The prefix `TAA` stands for *tooth angle adaptation*. The package has nothing to do with torque, although the
letters invite this mistake.

The page explains the parts of the package. It does not describe how a product finds the errors or in which
situations.

##### Position
Cluster *Combustion System*. The package works together with the driver of the engine position. It reads the raw tooth
times and gives a better angle back.

```mermaid
flowchart LR
    WHL["Toothed wheel<br/>and sensor"] --> EPM["NeoEpm:<br/>engine position"]
    EPM -->|"tooth times"| CTL["NeoTAA_Ctl:<br/>record, hand over"]
    CTL -->|"recorded times"| ADA["NeoTAA_Adap:<br/>calculate errors"]
    ADA -->|"angle errors"| CTL
    ADA --> NVM["Non-volatile<br/>memory"]
    CTL -->|"correction table"| EPM
    CTL -->|"status"| STA["Status for<br/>other functions"]
    EPM -->|"corrected position"| USE["Functions that need<br/>exact speed"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef hw fill:#ffd6d6,color:#3f1717
    classDef svc fill:#e6d9ff,color:#302448
    classDef cdd fill:#fff3b0,color:#3b3210
    class CTL,ADA,STA,USE app
    class WHL hw
    class NVM svc
    class EPM cdd
```
*The correction goes back to its source, so all readers of the engine position profit from it.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoTAA_Ctl` | Records the tooth times, controls the sequence, and gives the correction to the engine position driver |
| `NeoTAA_Adap` | Calculates the angle errors and keeps them in the non-volatile memory |
| A small folder for a request | Interface for a request of the package to other functions |
| `NeoTWCor_GlbDef` | Shared constants |
| `__NeoTAA` | Shared headers of the components |
| `__NeoTWCor` | Description of the whole package |

The border between the first two folders is useful for a search. **When** something happens is in `NeoTAA_Ctl`. **How
large** an error is comes from `NeoTAA_Adap`.

##### Files by role
The file roles are those of the [common form](../README.md#how-these-packages-are-built). In addition:

- `neotaa_prot.h` in `__NeoTAA` holds types and functions that only the components of this package share.
- A configuration file requests the places in the non-volatile memory.
- `*_neospecdata.xml` and `*_neospecdoc.xml` describe values for the workshop tester.

##### Configuration and generated output
The package has no folder in `NeoConf`, and no C code is generated for it. The shape of the wheel, such as its number
of teeth, is configured with the engine position driver `NeoEpm`. This package follows that configuration.

There are two kinds of data. The **calibration data** is the same for all vehicles of a type. The **angle errors**
belong to one single engine. Therefore they are in the non-volatile memory and not in the calibration data.

##### Interfaces in and out
- **In**: tooth times and engine position from `NeoEpm`, states of the engine and the drivetrain from `NeoCoEng` and
  `NeoPwrTrn`, temperatures from `NeoTDev`.
- **Out**: the correction table, given to `NeoEpm` by a function call.
- **Out**: a status of the correction, for other functions.

Functions that need the exact speed usually do not read the table themselves. They read the engine position, which is
already corrected.

##### Scheduling
The recording is **engine-synchronous**, because the teeth pass with the crankshaft. The calculation needs more time
but is not urgent, so it runs in a slow task. A buffer lies between them. This is a common solution when fast data
needs a long calculation.

##### AUTOSAR mapping
AUTOSAR puts the signals of crankshaft and camshaft, the calculation of the engine position and the related checks
into one group, *Engine Speed and Position* (EXP_AIPowertrain 5.3.1). A correction of the wheel is a refinement in
this group. It has no own standard interface.

##### Related topics
- [NeoMisfDet](05_NeoMisfDet.md): a function that needs an exact speed
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): functions that read the combustion from the
  crankshaft
- [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): the driver of the engine position
- [Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md): how values survive the end of a drive

#### 4. Elsewhere
The same problem exists for every encoder, for example in an electric motor or a machine tool. There, the errors are
often measured once in the factory and stored.

### Summary Section
<!-- Written by me, from memory, after practising. -->
