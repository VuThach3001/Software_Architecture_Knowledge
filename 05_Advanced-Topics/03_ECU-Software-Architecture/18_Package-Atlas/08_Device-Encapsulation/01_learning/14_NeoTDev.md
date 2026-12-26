---
id: atlas-device-encapsulation-n-14-neotdev
title: "NeoTDev — temperatures of coolant, oil and air"
kind: package
packages: [NeoTDev, NeoDELib, NeoExhDvT, NeoEngM]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_DD" }
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_VD" }
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_VDReplMdl" }
    - { package: NeoTDev, path: "NeoTDev/NeoOilSwmpT_VD" }
    - { package: NeoTDev, path: "NeoTDev/NeoEngDa_TEng" }
    - { package: NeoTDev, path: "NeoTDev/NeoEnvT_DD" }
    - { package: NeoTDev, path: "NeoTDev/NeoIntkAirT_AdprOutp" }
status: reviewed
---

# Cornell Notes

## Topic: NeoTDev — temperatures of coolant, oil and air

### Cue Column
- How do I read a folder name of this package?
- Which temperature do I use for "the engine is warm"?
- What does a replacement model do?
- Which temperatures are in other packages?
- Why are most processes slow?

### Notes Section

#### 1. Essence
Temperatures decide about much in an engine: how much fuel a cold engine needs, how much load a hot engine may take.
They change slowly, so a **model** can often replace a failed sensor for a while.
General topic: [Sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoTDev` encapsulates the **temperatures of coolant, oil and air**, with sensors and with models. It is one of the
packages with the most readers, because nearly every function depends on a temperature.

Two groups are elsewhere: exhaust temperatures are in `NeoExhDvT`, and the fuel temperature belongs to the fuel
system.

##### Position
Cluster *Device Encapsulation*, between the inputs and almost all application domains.

```mermaid
flowchart LR
    IN["Analogue inputs,<br/>bus signals"] --> DD["Driver parts,<br/>such as NeoCEngDsT_DD"]
    LIB["NeoDELib:<br/>standard sensors"] --> AD["NeoIntkAirT_AdprOutp"]
    DD --> VD["Virtual devices,<br/>such as NeoCEngDsT_VD"]
    MD["Models and other<br/>temperatures"] --> VD
    VD --> ENG["NeoEngDa_TEng:<br/>one engine temperature"]
    ENG --> USE["NeoEngStrt, NeoInjSet,<br/>NeoCmbCtl and others"]
    VD --> USE2["NeoEngM, NeoThS,<br/>NeoOil"]
    AD --> USE3["NeoAirMod,<br/>NeoAirSnsr"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class DD,LIB,AD,VD,MD,ENG,USE,USE2,USE3 app
    class IN ecu
```
*If a sensor fails, the virtual device uses a substitute. Depending on the variant, this is a model value or another
temperature. One component makes a general engine temperature from the results.*

##### Folder tree
The package has many folders, but the names follow a scheme: **device**, then **job**.

| Device | Folders |
|---|---|
| Coolant | `NeoCEngDsT_*` and others |
| Engine oil | `NeoOilSwmpT_*` and others |
| Ambient air | `NeoEnvT_*` |
| Air path | Several folders. `NeoIntkAirT_AdprOutp` publishes the results of generated sensors |
| Engine as a whole | `NeoEngDa_TEng` |

| Ending | Job |
|---|---|
| `_DD` | Driver part: raw value to temperature |
| `_VD` | Virtual device: checked value or substitute |
| `_VDReplMdl`, `_VDMdl` | Model that calculates the temperature |
| `_VDPlaus` and similar | Plausibility |
| `_AdprInp`, `_AdprOutp` | Adapters for names and number formats |

The remaining folders hold libraries for the common monitoring of several temperatures, axis points and shared
headers.

##### Files by role
The file roles are those of the [common pattern](../README.md#the-common-pattern). Some older components include one
private header several times to create code for more than one device of the same kind. The real code is then in the
file with the ending `_priv.h`, and the `.c` file looks almost empty.

##### Configuration and generated output
The package has no folder in `NeoConf`. Sensors that are built with the framework are entries in `NeoConf/NeoDELib`.
For the others a curve in the calibration data converts the voltage into a temperature. System constants select which
devices exist and whether a temperature comes from a pin or from a bus.

##### Interfaces in and out
- **In**: raw values, bus signals, and values for the models, such as engine speed, injected fuel, air flow and the
  time since the engine was stopped.
- **Out**: one temperature for each device with a quality, and the general engine temperature. Typical readers are
  `NeoEngM`, `NeoAirSnsr`, `NeoEngStrt`, `NeoFlSply`, `NeoExhDvT`, `NeoOil` and `NeoThS`.
- **Stored**: some temperatures of the last trip are kept in non-volatile memory.

For the question "is the engine warm?", read the general engine temperature and not a single sensor. The source behind
it can then change without a change in your function.

##### Scheduling
Most processes run in a slow task. A few run faster, where a reader needs a smoother value. The slowest
parts run about once per second or less. They belong to the models and to the checks. Several components also have a process for the
start of a new trip.

##### AUTOSAR mapping
Sensor, model and selection are the parts that the AUTOSAR pattern describes for a virtual device
(TR_AIDesignPatternsCatalogue 3.4). Here they are often separate folders, so each part can be exchanged alone.

##### Related topics
- [Vehicle and powertrain](../../../12_Application-Software/07_Vehicle-and-Powertrain/README.md): thermal system
- [NeoExhDvT](08_NeoExhDvT.md): exhaust temperatures
- [NeoThDev](15_NeoThDev.md): fan, valve and heater

#### 4. Elsewhere
Temperature sensors with a changing resistance and a curve in the software are used in almost every controller, from
heating systems to battery chargers.

### Summary Section
<!-- Written by me, from memory, after practising. -->
