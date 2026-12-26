---
id: ecu-function-map-n-20-device-library-functions
title: "Function map: device library functions"
kind: concept
packages: [NeoDELib, NeoDASrvLib]
sources:
  code:
    - { package: NeoDELib, path: "NeoDELib" }
    - { package: NeoDASrvLib, path: "NeoDASrvLib" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: device library functions

### Cue Column
- Why does one stage of a device often have two folders?
- Which library functions form the chain of a standard sensor?
- What does an electric actuator need that a standard actuator does not need?
- Which services can both kinds of actuators use?
- When do I look into `NeoDELib`, and when into `NeoDASrvLib`?

### Notes Section

#### 1. Essence

Sensors and actuators differ in name, pin and curve, but their work is the same. This area holds that common work as **library functions**. A
device calls such a function with its own data and gets a result back.

There are two libraries. `NeoDELib` supports three classes of complete devices:

- **standard sensors**, for example for a temperature or a pressure,
- **standard actuators**, for example a pump or a valve that gets only an output value,
- **electric actuators**, for example a flap with a position sensor and a position controller.

For each device of these classes, a generator writes a thin layer that calls the library. `NeoDASrvLib` is a box with **single steps**, for
example a range check or an offset correction. Hand-written devices can use them too.

```mermaid
flowchart LR
    RAW["Raw value"] --> SDD["Sensor driver:<br/>check, convert"]
    SDD --> SMON["Sensor<br/>monitoring"]
    SMON --> SVD["Virtual sensor:<br/>value and quality"]
    REQ["Wish of<br/>a function"] --> CO["Actuator<br/>coordinator"]
    CO --> GOV["Position<br/>controller"]
    GOV --> PS["Power stage"]
    FB["Position<br/>feedback"] --> GOV
    GOV --> AMON["Actuator<br/>monitoring"]
    SRV["Common services:<br/>filter, limit,<br/>counter, test"] -.-> SDD
    SRV -.-> CO
    SRV -.-> GOV
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class SDD,SMON,SVD,REQ,CO,GOV,AMON,SRV app
    class RAW,PS,FB ecu
```
*The stages of a sensor (top) and of an electric actuator (bottom). Both use the same services. A standard actuator has no position controller.*

#### 2. In the Reference Package

The tables leave out a few components on purpose, because of their subject.

A function in this map does not mean that a project uses it. Library functions have no messages, so most neighbours come from calls in the
code: "to" names a caller, and "from" names a component whose service the function needs. The stages also call the package NeoDEDia for
the power-stage diagnosis and for the change to a substitute value.

##### NeoDELib: standard sensors

| Component | What it does | Works with |
|---|---|---|
| `NeoDELib_StdSensDdReadLib` | Belongs to the reading of raw values for standard sensors | – |
| `NeoDELib_GlbSrvDdReadFil` | Filters raw sensor samples right after they were read | from `NeoDELib_GlbDefAc`, to `NeoDELib_StdSensDd` |
| `NeoDELib_StdSensDd` | Checks the raw value electrically and converts it to a physical value | from `NeoDELib_GlbSrvDdReadFil`, from `NeoDELib_GlbDef` |
| `NeoDELib_StdSensVdMonLib` | Checks whether the value of a standard sensor is plausible | from `NeoDELib_GlbSrvSnsrSeln`, from `NeoDASrvLib_LooseCntctFrqDiag` |
| `NeoDELib_StdSensExtDiagLib` | Compares a sensor with other information and learns its offset | from `NeoDELib_GlbSrvSnsrSeln` |
| `NeoDELib_StdSensVdLib` | Forms the value for all readers, with substitute value and quality | from `NeoDELib_GlbDef` |

##### NeoDELib: electric actuators with position control

| Component | What it does | Works with |
|---|---|---|
| `NeoDELib_ElecactrDdSnsrReadLib` | Belongs to the reading of the raw position of an electric actuator | – |
| `NeoDELib_ElecActrVdSnsrLib` | Learns the end positions and helps to convert the position signal | from `NeoDELib_GlbSrvFloat`, to `NeoDELib_ElecActrVdSnsr` |
| `NeoDELib_ElecActrCoorrLib` | Chooses the operating mode and the set point of an electric actuator | from `NeoDELib_GlbDef`, to `NeoDELib_ElecActrCoorr` |
| `NeoDELib_ElecActrVdPosnGovrInpLib` | Prepares the inputs of the position controller and finds end stops | from `NeoDELib_GlbDefAc`, to `NeoDELib_ElecActrVdPosnGovrInp` |
| `NeoDELib_ElecActrVdPosnGovrLib` | Runs the position control and turns its result into an output request | from `NeoDELib_ElecActrGovrLib`, to `NeoDELib_ElecActrVdPosnGovr` |
| `NeoDELib_ElecActrGovrLib` | Calculates the controller output from set point and position | from `NeoDELib_GlbSrvGovrOutpRamp`, to `NeoDELib_ElecActrVdPosnGovrLib` |
| `NeoDELib_GovrDeMonLib` | Watches how far the position stays away from the set point | from `NeoDELib_GlbSrvSnsrSeln`, to `NeoDELib_GovrDeMon` |
| `NeoDELib_ElecActrVdMonLib` | Runs the checks of an electric actuator and estimates its temperature | from `NeoDELib_GlbDef`, to `NeoDELib_ElecActrVdMon` |
| `NeoDELib_ElecActrElecDiagLib` | Diagnoses the power stage and the wiring of an electric actuator | from `NeoDELib_GlbDef`, to `NeoDELib_ElecActrElecDiag` |

##### NeoDELib: standard actuators

| Component | What it does | Works with |
|---|---|---|
| `NeoDELib_StdActrCoorrLib` | Chooses the operating mode and the set point of a standard actuator | from `NeoDELib_StdActrLib`, to `NeoDELib_StdActrCoorr` |
| `NeoDELib_StdActrVdLib` | Belongs to the virtual device stage of standard actuators | – |
| `NeoDELib_StdActrDdLib` | Turns the set point into the output value for the power stage | from `NeoDELib_GlbSrvHldgILimn`, to `NeoDELib_StdActrDd` |
| `NeoDELib_StdActrSnsrDdLib` | Processes the feedback signal of a standard actuator | to `NeoDELib_StdActrSnsrDd` |
| `NeoDELib_StdActrVdMonLib` | Runs the diagnosis of a standard actuator and of its power stage | from `NeoDELib_StdActrLib`, to `NeoDELib_StdActrVdMon` |
| `NeoDELib_StdActrLib` | Offers helper functions for run times and diagnosis pauses | to `NeoDELib_StdActrCoorrLib`, to `NeoDELib_StdActrVdMonLib` |

##### NeoDELib: common services

| Component | What it does | Works with |
|---|---|---|
| `NeoDELib_GlbSrvSpFil` | Smooths the set point of an actuator | – |
| `NeoDELib_GlbSrvGrdtLimn` | Limits how fast an actuator set point may change | from `NeoDELib_GlbSrvSnsrSeln` |
| `NeoDELib_GlbSrvGovrOutpRamp` | Raises the controller output slowly when a motor starts to turn | to `NeoDELib_ElecActrGovrLib` |
| `NeoDELib_GlbSrvHldgILimn` | Lowers the output while an actuator only holds its position | from `NeoDELib_GlbSrvSnsrSeln`, to `NeoDELib_StdActrDdLib` |
| `NeoDELib_GlbSrvJamHeal` | Moves a stuck actuator so that it can become free again | – |
| `NeoDELib_GlbSrvElecDd` | Decides which request reaches the power stage and writes the output | – |
| `NeoDELib_GlbSrvPosnChgCntr` | Counts movement cycles and adds up the travelled distance | to `NeoDELib_ElecActrPosnChgCntr` |
| `NeoDELib_GlbSrvDesValCntr` | Counts how often the output value of an actuator changes | to `NeoDELib_StdActrDesValCntr` |
| `NeoDELib_GlbActrLimnCntr` | Recognises when an actuator works at its output limit, so that this time can be counted | – |
| `NeoDELib_GlbTst` | Runs the actuator tests that a workshop tester starts | to `NeoDELib_ElecActrTest`, to `NeoDELib_ElecActrCoorr` |
| `NeoDELib_GlbSrvAdvTstrSrvRels` | Belongs to the access of a workshop tester to actuators | to `NeoDELib_ElecActrVdMonLib`, to `NeoDELib_StdActrVdMonLib` |

##### NeoDELib: shared data, definitions and adapters

| Component | What it does | Works with |
|---|---|---|
| `NeoDELib_GlbSrvSnsrSeln` | Lets a function pick a sensor value by a calibrated number | from `NeoDELib_GlbAdp`, to `NeoDELib_StdSensVdMonLib`, to `NeoDELib_GovrDeMonLib` |
| `NeoDELib_GlbAdp` | Converts sensor values between the older and the newer number format | to `NeoDELib_GlbSrvSnsrSeln` |
| `NeoDELib_GlbArAdpr` | Offers classic messages such as engine speed at AUTOSAR ports | from `NeoEpm_Spd`, from `NeoSyC_Vld2Lcy` |
| `NeoDELib_GlbDef` | Holds hand-written helpers for all device classes, such as gradients, averages and debouncing | to `NeoDELib_StdSensDd`, to `NeoDELib_ElecActrCoorrLib` |
| `NeoDELib_GlbDefAc` | Holds model-generated helpers, such as averaging filters and evaluation of digital sensor signals | to `NeoDELib_GlbSrvDdReadFil`, to `NeoDELib_ElecActrVdSnsrLib` |
| `NeoDELib_GlbSrvFloat` | Converts a value with a curve in floating-point arithmetic | to `NeoDELib_ElecActrVdSnsrLib`, to `NeoDELib_ElecActrCoorrLib` |

The C code of these stages is generated for each device, so their folders hold templates but no finished C file: `NeoDELib_ElecActrAvs`,
`NeoDELib_ElecActrCoorr`, `NeoDELib_ElecActrDdSENTSlowRead`, `NeoDELib_ElecActrElecDiag`, `NeoDELib_ElecActrPosnChgCntr`,
`NeoDELib_ElecActrSpArbn`, `NeoDELib_ElecActrTest`, `NeoDELib_ElecActrVdMon`, `NeoDELib_ElecActrVdPosnGovr`,
`NeoDELib_ElecActrVdPosnGovrInp`, `NeoDELib_ElecActrVdSnsr`, `NeoDELib_ElecactrDdSnsrRead`, `NeoDELib_GovrDeMon`, `NeoDELib_StdActrAvs`,
`NeoDELib_StdActrCoorr`, `NeoDELib_StdActrDd`, `NeoDELib_StdActrDesValCntr`, `NeoDELib_StdActrSnsrDd`, `NeoDELib_StdActrVd` and
`NeoDELib_StdActrVdMon`. The shared headers are in `__NeoDELib`, `__NeoElecActr`, `__NeoStdActr` and `__NeoStdSens`.

##### NeoDASrvLib: read an input

| Component | What it does | Works with |
|---|---|---|
| `NeoDASrvLib_GetAdcSrc` | Reads an analogue input and checks its electrical range | – |
| `NeoDASrvLib_GetAdcSrcQly` | Reads an analogue input, checks its range and adds a quality | – |
| `NeoDASrvLib_GetAdcSwt` | Makes a switch state out of an analogue voltage | – |
| `NeoDASrvLib_GetAdcSwtDiag` | Makes a switch state out of a voltage and diagnoses the signal | – |
| `NeoDASrvLib_GetDioDeb` | Reads a digital pin and ignores very short changes | – |
| `NeoDASrvLib_DblDioEvln` | Evaluates two digital inputs that belong to one switch | – |

##### NeoDASrvLib: check and correct a signal

| Component | What it does | Works with |
|---|---|---|
| `NeoDASrvLib_DiagRngChk` | Checks a signal against its range, for several physical units | – |
| `NeoDASrvLib_DiagNoise` | Checks how noisy a sensor signal is against a reference | – |
| `NeoDASrvLib_LooseCntctErrDetn` | Finds a loose contact from range faults that come and go | to `NeoAFS_DD`, to `NeoHumEnv_DD` |
| `NeoDASrvLib_LooseCntctFrqDiag` | Finds a loose contact from the fast part of the signal | to `NeoDELib_StdSensVdMonLib`, to `NeoRailP_DDCo` |
| `NeoDASrvLib_StuckInRngChk` | Checks whether a signal is stuck at a value inside its normal range | – |
| `NeoDASrvLib_SnsrCrssChk` | Compares several sensors that should show the same value | to `NeoAirDvP_PSnsrDiag` |
| `NeoDASrvLib_LibEvlnAmp` | Evaluates the size of the swing of a signal | – |
| `NeoDASrvLib_OffsDetrmRefZero` | Learns the offset of a sensor at a known zero point | – |
| `NeoDASrvLib_OffsDetrmLimn` | Finds the offset between two sensors and keeps it limited | – |
| `NeoDASrvLib_OffsFadeIn` | Brings a learned offset into the signal step by step | – |
| `NeoDASrvLib_SegEndPrdn` | Predicts the signal value at the end of an engine segment | – |
| `NeoDASrvLib_TransHndlgSwt` | Changes smoothly from one input signal to another | – |

##### NeoDASrvLib: support an actuator

| Component | What it does | Works with |
|---|---|---|
| `NeoDASrvLib_AdpvPosnCtrl` | Controls the position of a motor-driven actuator and learns its behaviour | – |
| `NeoDASrvLib_ClnVrfy` | Runs cleaning movements and then movements to check the positions | to `NeoCooltVlvLoT_VD` |
| `NeoDASrvLib_GovDvtMon` | Watches the difference between the expected and the measured position | to `NeoCooltVlvLoT_VDDiag` |
| `NeoDASrvLib_PosnChgCntr` | Counts the movement cycles of an actuator | to `NeoCooltVlvLoT_VD` |

#### 3. Worked Example

**Task:** a flap reaches its position too slowly. A colleague asks which library function to read first.

1. A flap with position control belongs to the class of electric actuators, so you open that table.
2. Start with the set point. `NeoDELib_ElecActrCoorrLib` chooses it. If the set point itself is late, look at the services
   `NeoDELib_GlbSrvSpFil` and `NeoDELib_GlbSrvGrdtLimn`, because they smooth and limit it.
3. If the set point is right, look at the controller. `NeoDELib_ElecActrVdPosnGovrInpLib` prepares the inputs. Then
   `NeoDELib_ElecActrVdPosnGovrLib` calls `NeoDELib_ElecActrGovrLib` for the calculation.
4. `NeoDELib_ElecActrGovrLib` can use `NeoDELib_GlbSrvGovrOutpRamp`. A slow ramp there is another cause.
5. `NeoDELib_GovrDeMonLib` is the last stop. It does not move the flap, but it shows how long the position stays away from the set point.

Do not change the library first, because all devices of the class share it. The calibration of the one flap is the safer place.

#### 4. Elsewhere
In AUTOSAR terms, such a library function is not a component, because it has no ports. The other design is in
[note 19](19_device_library_components.md): there each step is a component with ports. A shared library needs less description, but the
connections are only visible in the code. Object-oriented languages would use one class per device type and one object per device.

**Related**
- [Device library components](19_device_library_components.md) · [How to read the function map](01_how_to_read_the_map.md)
- Package pages: [NeoDELib](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/04_NeoDELib.md) · [NeoDASrvLib](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/03_NeoDASrvLib.md)
- [Device encapsulation layer](../../12_Application-Software/01_Application-Architecture/01_learning/03_device_encapsulation_layer.md)
- [Device diagnosis](../../11_Basic-Software/11_IO-Services/01_learning/04_device_diagnosis.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
