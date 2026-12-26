---
id: atlas-device-encapsulation-n-12-neoptdev
title: "NeoPtDev — starter and start signal"
kind: package
packages: [NeoPtDev, NeoPwrTrn, NeoEngStrt, NeoIoSrv]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.1, 5.3.2" }
  code:
    - { package: NeoPtDev, path: "NeoPtDev/NeoStrt_DD" }
    - { package: NeoPtDev, path: "NeoPtDev/NeoStrt_VD" }
    - { package: NeoPtDev, path: "NeoPtDev/NeoStrt_VDModel" }
    - { package: NeoPtDev, path: "NeoPtDev/NeoT50_DD" }
status: reviewed
---

# Cornell Notes

## Topic: NeoPtDev — starter and start signal

### Cue Column
- Which part of the powertrain does this package encapsulate?
- What is terminal 50?
- Who decides that the starter runs?
- Why do other functions need the status of the starter?
- In which order do the parts run in one cycle?

### Notes Section

#### 1. Essence
The **starter** turns the engine until it runs by itself. In a car the start signal has a traditional name, **terminal
50**. Both are simple switching signals, but many functions depend on them. While the starter runs, for example, the
battery voltage drops and engine speed is uneven.
General topic: [Engine coordination](../../../12_Application-Software/06_Engine-Coordination/README.md).

#### 2. In the Reference Package

##### Purpose
The name `NeoPtDev` means *powertrain devices*. This sounds like gearbox and clutch, but the content is narrower: it
encapsulates the **starting system**. This includes the start signal and the starter with its power stages.

The package does not decide about a start. It reports the start signal, follows the command and reports what really happened.

##### Position
Cluster *Device Encapsulation*. The control of the starter is in `NeoPwrTrn`, so the two packages exchange most values
with each other.

```mermaid
flowchart LR
    KEY["Start signal"] --> T["NeoT50_DD"]
    T --> PT["NeoPwrTrn:<br/>starter control"]
    PT -->|"command"| VD["NeoStrt_VD"]
    PS["Power stages"] -->|"diagnosis"| DD["NeoStrt_DD"]
    VD <--> DD
    PT --> M["NeoStrt_VDModel:<br/>is the starter active?"]
    M --> USE["NeoEngStrt, NeoCoEng,<br/>NeoEpm, NeoESVlv"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class T,PT,VD,DD,M,USE app
    class KEY,PS ecu
```
*The start signal enters on the left. The decision is made in another package, and the result comes back to
this one.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoT50_DD` | Reads the start signal. Depending on the variant, this is the wish of the driver (from a wire or a bus) or the electrical signal that switches the starter on |
| `NeoStrt_VD` | Forms the state of the power stages from the command and checks whether the feedback fits |
| `NeoStrt_DD` | Reads the diagnosis of the power stages |
| `NeoStrt_VDModel` | Tells the other functions whether the starter is active |
| `__` folders | Shared headers and data for the package, the starter and the start signal |

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). In most device packages `_DD` comes
first and `_VD` follows. The starter is an **actuator**, so read the folders in the other direction: the virtual
device takes the command, and the driver part is close to the hardware.

##### Configuration and generated output
The package has no folder in `NeoConf`. System constants select the parts for the starting system when the
software is built. Which system a product has is a project decision. Pins and power stages are configured in the IO
services.

##### Interfaces in and out
- **In**: the start signal, the command from the starter control in `NeoPwrTrn`, the feedback of the power stages, the
  battery voltage from `NeoElDev`.
- **Out**: the start signal, for the starter control in `NeoPwrTrn`.
- **Out**: the starter activity. `NeoEngStrt`, `NeoCoEng`, `NeoEngM`, `NeoEpm`, `NeoGlwSys` and `NeoESVlv` are among
  the readers.

The last list is long for a good reason. Many functions behave differently while the starter turns the engine.

##### Scheduling
All parts run in the same cyclic task. The order in one cycle is: the start signal, the starter activity in
`NeoStrt_VDModel`, the control in `NeoPwrTrn`, then `NeoStrt_VD` and `NeoStrt_DD`. So the devices of the starter see the
command of the same cycle. If the start signal is the wish of the driver, it is also read once during the
initialisation, because the wish can exist before the first cycle.

##### AUTOSAR mapping
The start and stop management belongs to the coordination of the powertrain in the AUTOSAR example architecture
(EXP_AIPowertrain 5.1). The engine has its own modes for start and stop (5.3.2). This package is only the device layer
below them.

##### Related topics
- [NeoElDev](06_NeoElDev.md): the battery voltage
- [Powertrain and vehicle packages](../../07_Powertrain-and-Vehicle/README.md) of this atlas: the starter control
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md): power stages and their diagnosis

#### 4. Elsewhere
In a simple vehicle without electronic control the key switches the starter directly, and no software knows about it.

### Summary Section
<!-- Written by me, from memory, after practising. -->
