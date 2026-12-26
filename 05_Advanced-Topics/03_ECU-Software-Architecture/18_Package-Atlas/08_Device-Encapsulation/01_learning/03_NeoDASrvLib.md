---
id: atlas-device-encapsulation-n-03-neodasrvlib
title: "NeoDASrvLib — a tool box of single steps for devices"
kind: package
packages: [NeoDASrvLib, NeoAirSnsr, NeoOil, NeoThDev, NeoDELib]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoDASrvLib, path: "NeoDASrvLib/NeoDASrvLib_GetAdcSrc" }
    - { package: NeoDASrvLib, path: "NeoDASrvLib/NeoDASrvLib_DiagNoise" }
    - { package: NeoDASrvLib, path: "NeoDASrvLib/NeoDASrvLib_DiagRngChk" }
    - { package: NeoDASrvLib, path: "NeoDASrvLib/NeoDASrvLib_OffsDetrmRefZero" }
    - { package: NeoDASrvLib, path: "NeoDASrvLib/NeoDASrvLib_ClnVrfy" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDASrvLib — a tool box of single steps for devices

### Cue Column
- How can one function serve many sensors?
- Which groups of steps does the library offer?
- Why does the library have no process?
- Why do some steps exist in several files?
- When do I take this library, and when `NeoDELib`?

### Notes Section

#### 1. Essence
Device software repeats the same small steps: read an input, check the range, look for noise, correct an offset. A
**library** holds each step once. If a step needs a memory, for example a counter, the caller owns this memory and
passes a pointer to it.
General topic: [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDASrvLib` is such a tool box. It holds **single steps** for device components that are written by hand or
generated from a function model. It does not know any device. The device component decides which steps it needs and in
which order it calls them.

##### Position
Cluster *Device Encapsulation*, one of its three libraries. The device packages call it from their own processes.

```mermaid
flowchart LR
    AIR["NeoAirSnsr"] --> LIB
    OIL["NeoOil"] --> LIB
    TH["NeoThDev"] --> LIB
    SCR["NeoSCRDev"] --> LIB
    DEL["NeoDELib"] --> LIB
    LIB["NeoDASrvLib:<br/>single steps"] --> IO["NeoIoSrv:<br/>ADC and digital inputs"]
    LIB --> DSM["Fault management:<br/>report a result"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef cfg fill:#e6d9ff,color:#302448
    class AIR,OIL,TH,SCR,DEL app
    class LIB cfg
    class IO,DSM ecu
```
*The arrows are function calls. All of them start in a device component, because the library never runs by itself.*

##### Folder tree
Each folder holds one step. The groups are:

| Group | Examples | What the step does |
|---|---|---|
| Read an input | `NeoDASrvLib_GetAdcSrc`, `NeoDASrvLib_GetDioDeb` | Fetch an analogue value or a debounced digital input, also with a quality or as a switch |
| Check a signal | `NeoDASrvLib_DiagRngChk`, `NeoDASrvLib_DiagNoise`, `NeoDASrvLib_SnsrCrssChk` | Range, noise, loose contact, a signal that does not move, comparison of sensors |
| Correct an offset | `NeoDASrvLib_OffsDetrmRefZero`, `NeoDASrvLib_OffsFadeIn` | Find the offset at a known zero, then bring it in slowly |
| Support an actuator | `NeoDASrvLib_AdpvPosnCtrl`, `NeoDASrvLib_ClnVrfy`, `NeoDASrvLib_PosnChgCntr` | Position control, cleaning movement, counter for changes of position |
| Other | `NeoDASrvLib_TransHndlgSwt` | Smooth change between two inputs, evaluation of an amplitude, prediction of a value |

##### Files by role
- **Class files**: a `.c` and a `.h` file for each step. A *class* here is a C structure with the data of one use, and
  functions that take a pointer to it. The usual name of this pointer is `self`.
- **Variants**: some steps exist in several files that differ only in the number format or the unit. The file name
  tells the format. Take the one that fits your signal, so no conversion is needed.
- **Descriptions**: XML files with the conversion rules and the parameters of the class.

##### Configuration and generated output
Nothing is configured, and nothing is generated for a project. The library has no folder in `NeoConf`. Limits and
times belong to the device that calls a step. They are in the calibration data of that device. A wrong limit is
therefore never corrected in the library.

##### Interfaces in and out
- **In**: the call of a device component, with the pointer to its data, the signal and the parameters.
- **Out**: outputs of the step, such as a filtered value, an offset or a result flag. Some steps report the result
  directly to the fault management, with an identifier that the caller passes.

In most classes the function for the periodic call ends in `_calc`. The results usually come back through pointers that
the device passes.

##### Scheduling
The library has no process and no entry in the schedule. A step runs inside the process of the device. Its counters
and filters need the time since the last call, so a caller passes the sample time of its own task.

##### AUTOSAR mapping
AUTOSAR also has libraries that a component may call directly, without the RTE. This package follows the same idea,
but it is not one of the standard libraries. In the pattern of the design catalogue its steps belong to the device
driver and the virtual device (TR_AIDesignPatternsCatalogue 3.4).

##### Related topics
- [NeoDELib](04_NeoDELib.md): complete generated devices instead of single steps
- [NeoDALibEnhd](02_NeoDALibEnhd.md): one generated helper function for each actuator
- [AUTOSAR libraries](../../../../../02_Software/19_AUTOSAR/16_Libraries/README.md)

#### 4. Elsewhere
A C library that keeps its state in a structure of the caller is a usual method in embedded software, for example for
filters and controllers.

### Summary Section
<!-- Written by me, from memory, after practising. -->
