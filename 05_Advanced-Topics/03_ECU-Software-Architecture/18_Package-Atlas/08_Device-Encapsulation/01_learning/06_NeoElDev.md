---
id: atlas-device-encapsulation-n-06-neoeldev
title: "NeoElDev — battery voltage and standby supply"
kind: package
packages: [NeoElDev, NeoElSS, NeoIoSrv]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.3" }
  code:
    - { package: NeoElDev, path: "NeoElDev/NeoBattU_DD" }
    - { package: NeoElDev, path: "NeoElDev/NeoBattU_VD" }
    - { package: NeoElDev, path: "NeoElDev/__NeoBattU" }
status: reviewed
---

# Cornell Notes

## Topic: NeoElDev — battery voltage and standby supply

### Cue Column
- Which values does the package provide?
- Why does the driver part run in two tasks?
- What is the correction factor for?
- What is the difference between `NeoElDev` and `NeoElSS`?
- Which folder deals with a lost standby supply?

### Notes Section

#### 1. Essence
The battery voltage changes all the time, and it changes how fast a valve opens or how much current flows through a
coil. Many functions therefore need it. AUTOSAR also treats the battery voltage as a common value for the engine
functions (EXP_AIPowertrain 5.3.3).
General topic: [Sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoElDev` measures the **electrical supply**. It provides the battery voltage, a filtered form of it, and correction
factors for actuators. It also watches the **standby supply**, the supply that keeps a small memory alive while the
ECU sleeps.

It measures, but it does not decide. Generator and energy management are in `NeoElSS`.

##### Position
Cluster *Device Encapsulation*. The package has few inputs and very many readers.

```mermaid
flowchart LR
    ADC["Analogue input"] --> DD["NeoBattU_DD<br/>sample and convert"]
    DD --> VD["NeoBattU_VD<br/>filter and<br/>correction factors"]
    FLAG["Flag from<br/>the start-up"] --> SB["Standby supply<br/>folders"]
    DD --> INJ["NeoFlSply,<br/>NeoGlwSys"]
    VD --> ACT["Functions that drive<br/>valves and heaters"]
    DD --> SS["NeoElSS:<br/>decides about energy"]
    SB --> DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class DD,VD,SB,INJ,ACT,SS app
    class ADC,FLAG,DSM ecu
```
*The upper path is the battery voltage, the lower path is the standby supply. Both are independent of each other.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoBattU_DD` | Samples the battery voltage, picks a good sample and converts it into volts |
| `NeoBattU_VD` | Filtered voltage and correction factors |
| Folder for power loss | Finds out at start-up whether the standby supply was lost |
| Folder for standby diagnosis | Observes the standby supply over time and stores a result in non-volatile memory |
| `__NeoBattU` | Shared header with the names of the voltage values |
| Other `__` folders | Shared data of the package and of the generator device |

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). `NeoBattU_DD` contains two process
functions in one C file: a very short one for the sampling and a longer one for the conversion. A component that needs
the battery voltage includes the shared header from `__NeoBattU`.

##### Configuration and generated output
The package has no folder in `NeoConf`. The analogue channel is a signal of the IO services and is configured there.
The curve from raw value to volt is calibration data of `NeoBattU_DD`. So a wrong channel and a wrong curve are
corrected in two different places.

##### Interfaces in and out
- **In**: the analogue value of the battery voltage, a flag about the last loss of the standby supply, the state of
  the system.
- **Out**: the battery voltage for everyone. Readers are for example `NeoFlSply`, `NeoGlwSys`, `NeoDosCpt`,
  `NeoPwrTrn`, `NeoEngM` and the device library `NeoDELib`.
- **Out**: correction factors. A function multiplies its duty cycle with such a factor. The mean voltage at the coil
  then stays about the same when the battery voltage changes.

##### Scheduling
- **Very fast task**: take a sample and write it into a small buffer.
- **Fast task**: choose a sample from the buffer, convert it, then filter it and calculate the factors.
- **Slow task**: observe the standby supply.
- **Initialisation**: evaluate the loss of the standby supply, and provide first values before the other functions
  start.

##### AUTOSAR mapping
The two parts match the device driver and the virtual device of the AUTOSAR sensor pattern. The standby part has no
counterpart in the pattern. It is a small function for the memory and the start-up.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): measurement and
  energy management together
- [Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md): non-volatile data
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md) of this atlas

#### 4. Elsewhere
Small controllers measure the supply voltage in the same way, through a voltage divider and an analogue input, and
correct the opening time of a valve with it.

### Summary Section
<!-- Written by me, from memory, after practising. -->
