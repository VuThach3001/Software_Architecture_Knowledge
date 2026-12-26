---
id: atlas-engine-and-torque-n-05-neoengtmr
title: "NeoEngTmr — how long the engine has run and how long it stood"
kind: package
packages: [NeoEngTmr, NeoCoEng, NeoEpm, NeoTDev, NeoDiaBas, NeoConf]
sources:
  code:
    - { package: NeoEngTmr, path: "NeoEngTmr/__NeoEngTmr" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiEngOn_TotEngRt" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiOff_VdClk" }
    - { package: NeoConf, path: "NeoConf/NeoEngTmr" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEngTmr — how long the engine has run and how long it stood

### Cue Column
- Why is a running time easy to count, but an off-time not?
- Which kinds of off-time exist?
- Which off-times use the common clock component, and which do not?
- Which functions need to know how long the engine stood?

### Notes Section

#### 1. Essence
A running time is simple: count while the engine runs and store the sum. An **off-time** is harder. While the engine
stands, the controller sleeps and cannot count. It needs a clock that keeps running, or it gets the time from another
controller. After waking up it subtracts two clock values.
The storage of such values is explained in [Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEngTmr` provides the times of the engine: how long it has run in total, and how long it was off. Other functions use
the times to estimate what happened in between, for example how far the engine has cooled down.

It is not a package for general timers. A component that needs a short delay uses its own counter or a library.

##### Position
Cluster *Engine and Torque*, application layer.

```mermaid
flowchart LR
    CLK["Clock that runs<br/>while the ECU sleeps"] --> VC["NeoTiOff_VdClk:<br/>common clock"]
    VC --> OFF["Off-times<br/>of the engine"]
    EXT["Time from outside<br/>the package"] --> OTH["Off-time of<br/>the vehicle"]
    ST["NeoCoEng, NeoEpm:<br/>state and speed"] --> OFF
    ST --> ON["Running time<br/>NeoTiEngOn_..."]
    OFF --> TMP["NeoTDev:<br/>temperatures"]
    OFF --> USE["Other functions"]
    OTH --> USE
    ON --> STAT["Statistics<br/>and tester"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef hw fill:#ffd6d6,color:#512321
    class VC,OFF,EXT,OTH,ST,ON,TMP,USE,STAT app
    class CLK hw
```
*Two off-times use the common clock component. The off-time of the vehicle arrives from outside. The running time needs no such clock.*

##### Folder tree
| Folders | Role |
|---|---|
| `NeoTiEngOn_TotEngRt` | Total running time of the engine |
| `NeoTiOff_VdClk` | Prepares a clock for the next two components |
| `NeoTiOff_VdTiEngOff` | Time since the engine stopped |
| `NeoTiOff_VdTiStrtEndOff` | Off-time that is related to the end of the last start |
| `NeoTiOff_VdTiVehOff` | Off-time of the vehicle, taken over from outside the package |
| `NeoTiEngOff_...` | Diagnosis of the off-time |
| `NeoEngDa_tiEngOffCalc` | A second engine-off time with its own calculation. It does not read the common clock |
| Folders with `__` | Shared headers and data |

`TiEngOn` means time with the engine on, `TiOff` means off-time. The letters `Vd` mark a virtual device: the
component offers a value and hides its source.

##### Files by role
The roles are those of the [common pattern](../README.md#the-common-pattern). Two additions matter here. A few
configuration files reserve places in the non-volatile memory. Some folders have a `*_ecucvalues.arxml` file with fixed
configuration values for the basic software.

##### Configuration and generated output
`NeoConf/NeoEngTmr` has two folders. One holds a list of running-time counters, for example a counter for a certain
condition of the engine. The other one describes values that a tester can read. The generator for the second kind
belongs to `NeoDiaBas`. A new counter is therefore mainly a configuration task and not a coding task.

##### Interfaces in and out
- **In**: the ignition state, the engine speed from `NeoEpm`, the engine state from `NeoCoEng`, the end of start from
  `NeoEngStrt`, and clock values.
- **Out**: off-times to `NeoTDev`, `NeoEngStrt`, `NeoExhMod`, `NeoOil` and further packages. Many of them
  need a sensible first value after a pause.

Two components offer an engine-off time. Before you use one, check which of them the neighbours of your function read.
Two functions that work together should use the same time.

##### Scheduling
All parts are time-based, and the initialisation matters more than elsewhere. The off-time must be ready early, because
other functions use it to choose their start values.

##### AUTOSAR mapping
The package is an application component of the older kind, with messages and processes. It uses services of the basic
software for storage and time. AUTOSAR offers time bases for a common vehicle time, but it does not define an "engine-off
time".

##### Related topics
- [NeoEngStrt](04_NeoEngStrt.md): uses the off-time for a start
- [Device encapsulation](../../08_Device-Encapsulation/README.md): `NeoTDev` with the temperatures
- [System diagnosis](../../../12_Application-Software/08_System-Diagnosis/README.md): counters that a tester reads

#### 4. Elsewhere
Microcontrollers often have a small clock that runs in sleep mode. The alternative is a time that another control unit
sends on the network after wake-up.

### Summary Section
<!-- Written by me, from memory, after practising. -->
