---
id: atlas-powertrain-and-vehicle-n-01-neodras
title: "NeoDrAs — the slope of the road for the application"
kind: package
packages: [NeoDrAs, NeoComVeh]
sources:
  spec:
    - { release: R19-11, document: EXP_AIChassis, section: "4.5" }
    - { release: R19-11, document: EXP_AIPowertrain, section: "6.3.5" }
  code:
    - { package: NeoDrAs, path: "NeoDrAs/NeoACCI_FrcRoad" }
    - { package: NeoDrAs, path: "NeoDrAs/__NeoDrAs" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDrAs — the slope of the road for the application

### Cue Column
- Which value does this package provide?
- Why does a function need the slope of the road?
- Where do you look for cruise control, and where not?
- Why does a received value pass through a component of its own?

### Notes Section

#### 1. Essence
A driver assistance function, such as a cruise control, thinks in speed and distance. An engine understands torque.
Between the two, a function has to know how much torque a movement needs. The **slope of the road** is an important
part of this answer: uphill, a part of the weight pulls the vehicle back, and downhill it pushes the vehicle forward.
General topic: [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDrAs` provides one piece of information: the **inclination of the road** as an angle, in the number format that
the application uses.

The name stands for *driver assistance*, and it can mislead. The package serves such functions with a value. It is not
the place of a cruise control or of a distance control. This page describes the structure only.

##### Position
Cluster *Powertrain and Vehicle*, between the vehicle communication and the functions that need the slope.

```mermaid
flowchart LR
    NET["Vehicle network"] --> COM["NeoComVeh:<br/>vehicle signals"]
    COM -->|"inclination<br/>and its status"| ACC["NeoACCI_FrcRoad:<br/>road inclination"]
    ACC -->|"angle"| USE["Functions that need<br/>the slope"]
    ACC -->|"result of<br/>signal checks"| DSM["Fault management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class ACC,USE app
    class NET,COM,DSM ecu
```
*One value goes from left to right. The component in the middle checks the signal and publishes the value.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoACCI_FrcRoad` | The component. It takes the received inclination and provides the angle |
| `__NeoDrAs` | Header and description of the package as a whole |

*FrcRoad* stands for the force of the road. This is the use of the value, not its content: the output is an angle.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). The C file was generated from a
function model. In such code start with the description file `*_neoparvar.xml`. It names the inputs, the output and
the parameters on one page.

##### Configuration and generated output
The package has no folder in `NeoConf`. The signal itself is defined in the network data of `NeoComVeh`. The parameters
of the component are calibration data. The build creates two headers for the component in `_neogen`: one with
the data and one with the messages.

##### Interfaces in and out
- **In**: the inclination and the status of this signal, from `NeoComVeh`.
- **Out**: the road inclination as an angle, for functions that need the slope of the road.
- **Out**: results of the signal checks for the fault management.

Why does one signal get a component? The signal on the network has the number format of the network. The component
converts it once, reports faults of the signal and gives the value a fixed name. If the signal changes, only this
component changes, and the readers stay as they are.

##### Scheduling
One process in a cyclic task that is neither very fast nor slow. The slope of a road changes slowly compared with an
engine. Nothing is bound to the crank angle.

##### AUTOSAR mapping
AUTOSAR describes a software component for vehicle longitudinal control. It turns a wanted acceleration into torque
commands (EXP_AIChassis 4.5). How such a request meets the request of the driver is shown as an example in
EXP_AIPowertrain 6.3.5. The road inclination is an input for this kind of function. The component itself has the older
form with a process and messages.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): the general idea
  behind the driver assistance interface
- [NeoVehDev](../../08_Device-Encapsulation/README.md) in the device cluster: speed and acceleration of the vehicle
- [NeoVehM](08_NeoVehM.md): desired torque at the wheels

#### 4. Elsewhere
In many architectures the slope is not measured but estimated, from the difference between a measured acceleration and
the change of the speed.

### Summary Section
<!-- Written by me, from memory, after practising. -->
