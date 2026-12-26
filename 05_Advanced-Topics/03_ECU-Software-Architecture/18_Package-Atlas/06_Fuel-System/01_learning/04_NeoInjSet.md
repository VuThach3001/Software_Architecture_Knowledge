---
id: atlas-fuel-system-n-04-neoinjset
title: "NeoInjSet — the wishes for each kind of injection"
kind: package
packages: [NeoInjSet, NeoInjSys, NeoCoEng, NeoTDev]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.2" }
  code:
    - { package: NeoInjSet, path: "NeoInjSet/__NeoInjSet" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjCrv_Co" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjCrv_MI1Set" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjSys_CorLib" }
status: reviewed
---

# Cornell Notes

## Topic: NeoInjSet — the wishes for each kind of injection

### Cue Column
- What is an injection pattern?
- What do the endings `Set`, `Cor` and `AddCor` mean?
- Which folder names suggest the wrong package?
- What is the difference between a set point and the final value?

### Notes Section

#### 1. Essence
Many engines with direct injection divide the fuel of one combustion into several injections. The **pattern** says which injections
take place. Each of them needs a set point for its start, and most need one for the quantity. A set point is a wish
that fits the operating point. The final value is formed later, when the real demand of the torque path is known.
General topic: [Fuel and injection](../../../12_Application-Software/03_Fuel-and-Injection/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoInjSet` provides the set points of the injection: the pattern, and base values with corrections for each kind of
injection. It answers "what would be best here?". The package `NeoInjSys` decides what is really injected.

Which patterns a product uses and what its corrections depend on are project data. They are left out.

##### Position
Cluster *Fuel System*, application layer. Nearly all results go to one package.

```mermaid
flowchart LR
    MODE["NeoCoEng:<br/>operating mode"] --> PAT["NeoInjCrv_Co:<br/>pattern"]
    ENV["Temperatures"] --> IN["NeoInjSys_Co:<br/>prepared inputs"]
    MODE --> VAL
    IN --> VAL["Values for each kind<br/>of injection"]
    LIB["Libraries"] -.-> VAL
    PAT --> PLAN["NeoInjSys:<br/>quantity and start"]
    VAL --> PLAN
    classDef app fill:#cfe8ff,color:#152f43
    class MODE,PAT,ENV,IN,VAL,LIB,PLAN app
```
*Two results leave the package: a pattern and the values that belong to it. `NeoInjSys_Co` is a component of this package.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoInjCrv_Co`, and a folder for its project additions | Injection coordinator: the pattern |
| `NeoInjCrv_...Set` | Base values for one kind of injection |
| `NeoInjCrv_...Cor` | Corrections for the environment |
| `NeoInjCrv_...AddCor` | Further additions of a project |
| `NeoInjSys_Co` | Prepares inputs that several components need |
| `NeoInjSys_CorLib`, `NeoInjCrv_InjLib` | Libraries for the components above |
| `__NeoInjSet` | Shared headers and data, and a generator |
| Further folders | Shared axis points, and special corrections |

The middle part of a name tells the kind of injection, for example `MI` for a main injection and `PiI` for a pilot injection. If
you know the three folders of the main injection, you can find your way in the others.

**Watch the prefix.** `NeoInjSys_Co` and `NeoInjSys_CorLib` carry the name of the neighbour package, but they belong here.
The prefix `NeoInjCrv_` exists in both packages. The ending helps: `Set`, `Cor`, `AddCor` and `Co` are here.

##### Files by role
The usual roles are in the [common pattern](../README.md#the-common-pattern). Additional configuration files in the component
folders feed the generator. In `__NeoInjSet` you find its build action, script and templates.

##### Configuration and generated output
The package has no folder in `NeoConf`. Its generator collects the configuration files from the component folders and
writes C and header files and a report to `_neoout`, for example `neoinjset_auto_conf.c`. The
maps of a project are calibration data.

##### Interfaces in and out
- **In**: operating mode and ramp from `NeoCoEng`, speed from `NeoEpm`, torque from `NeoTCE`, temperatures from `NeoTDev`,
  and values of the exhaust and combustion packages.
- **Out**: pattern and set points to `NeoInjSys`, and the present pattern to packages that must know it, for example
  `NeoTME` and `NeoInjHyd`.

Many components have no process of their own. `NeoInjSys` calls them as functions when it plans an injection. The cross
reference shows such a component with the name of its function, and the list of callers shows who uses it.

##### Scheduling
The choice of the pattern has a time-based part, because temperatures and modes change slowly. What must fit a single
combustion is engine-synchronous.

##### AUTOSAR mapping
AUTOSAR counts the coordination of air, fuel and ignition to *Engine Torque Mode Management* (EXP_AIPowertrain 5.3.2) and
does not describe patterns or single injections. The package is an application component of the older kind, with messages
and processes.

##### Related topics
- [NeoInjSys](05_NeoInjSys.md): makes final values from the set points
- [NeoCoEng](../../05_Engine-and-Torque/README.md): operating modes and their ramp
- [Combustion](../../../12_Application-Software/04_Combustion/README.md): why the timing matters

#### 4. Elsewhere
A split between "set point" and "realisation" is common in control software. Projects can then change the wishes without a
change of the part that must meet the deadline.

### Summary Section
<!-- Written by me, from memory, after practising. -->
