---
id: ecu-asw-vehicle-and-powertrain-n-02-vehicle-coordinator
title: Vehicle coordinator
kind: concept
packages: [NeoVehC, NeoVehM]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.4.4, 6.3.4" }
  code:
    - { package: NeoVehC, path: "NeoVehC/NeoGlbDa_LSum/neoglbda_lsum.c" }
    - { package: NeoVehC, path: "NeoVehC/NeoEngDa_LRunIn/neoengda_lrunin.c" }
    - { package: NeoVehC, path: "NeoVehC/NeoGlbDa_ActrActvn/neoglbda_actractvn.c" }
    - { package: NeoVehM, path: "NeoVehM/NeoCoVeh_ModeCoord/neocoveh_modecoord.c" }
status: draft
---

# Cornell Notes

## Topic: Vehicle coordinator

### Cue Column
- What belongs to the vehicle level and not to the engine?
- What does `NeoVehC` really contain?
- Which component coordinates vehicle modes?
- How can an integer variable sum up very small distances without losing them?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    V["Vehicle level"] --> D["Vehicle data<br/>distance, run-in"]
    V --> M["Vehicle modes<br/>special situations"]
    V --> I["Information<br/>displays, service data"]
    D --> F["Engine, thermal and<br/>electrical functions"]
    M --> F
    I --> H["Driver and<br/>workshop"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class V,D,M,I,F,H app
```
*The vehicle level holds what many domains need and none of them owns.*

Some information belongs to no single domain. The distance travelled is not an engine value, but oil, wear and
display functions need it. A transport mode concerns engine, battery and heating at the same time. Such things
belong to the **vehicle level**.

AUTOSAR says that the coordination of vehicle energy, operating modes and personalisation should be done at
the vehicle level, and leaves it out of the powertrain interfaces (`EXP_AIPowertrain` 6.3.4). For open points
it has a collecting composition, which holds interfaces that have no better home yet (5.4.4). Real projects
have such a collecting place as well.

A vehicle coordinator has three typical jobs:

1. **Provide** one value for the whole software instead of many private copies.
2. **Decide** the mode of the vehicle and tell it to all functions.
3. **Collect** requests, for example for a lamp or a message, and produce one answer.

#### 2. In the Reference Package

##### A name that promises something else

Read quickly, the letters in `NeoVehC` look like "vehicle coordinator". The package holds mostly vehicle-wide
data. The mode coordination is in another package, in `NeoVehM/NeoCoVeh_ModeCoord`.

| Component | Package | Job |
|---|---|---|
| `NeoGlbDa_LSum` | `NeoVehC` | Sums up the distance travelled |
| `NeoEngDa_LRunIn` | `NeoVehC` | Provides a distance for the run-in of the engine |
| `NeoGlbDa_ActrActvn` | `NeoVehC` | Provides a common activation state for actuators |
| `NeoCoVeh_ModeCoord` | `NeoVehM` | Coordinates special modes of the vehicle |

`NeoVehC` also prepares some values for the driver display and for standard diagnostic services. So the first
typical job, to *provide*, is the main one in `NeoVehC`. The second job, to *decide*, belongs to `NeoVehM`.

##### One value, many readers

The total distance is a good example of central data. One component writes it, and many functions in other
packages read it. The readers do not integrate the speed on their own. All of them see the same number, and
there is only one place to understand when the number looks wrong.

The value must survive the time without supply, so it also has a place in non-volatile memory. The software
works on a copy in RAM and writes to the memory only in larger steps. This is the usual way to protect a
memory that wears out with each write. See
[Memory Stack](../../../11_Basic-Software/02_Memory-Stack/README.md).

##### Mode coordination

`NeoCoVeh_ModeCoord` coordinates special modes in the life of a vehicle, for example in production or during
transport. A mode is known in one place, and other functions only read the result.

A vehicle mode differs from the operating mode of the engine. The engine mode changes many times on each trip.
Vehicle modes change rarely, some only once. That is why a slow task is enough. The modes themselves and their
conditions are a decision of each project.

##### Two styles in one package

`NeoGlbDa_LSum` is written by hand. `NeoGlbDa_ActrActvn` was generated from a model. Both kinds have the same
outside: a process, inputs and outputs, described in the NeoParVar format. The scheduler does not care who wrote
the inside. When you read generated code, start with the interface description and the model names in the
comments, not with the first line of the function.

#### 3. Worked Example

This example shows how to sum up a distance with integers. All values are invented.

A function runs every 20 ms. The vehicle drives 54 km/h, which is 15 m/s. The distance per call is 15 × 0.020 =
0.3 m. The sum shall be stored in whole metres.

**First try:** add the distance to an integer variable in metres. In each call 0.3 is cut to 0. The sum stays 0 for ever,
even after 100 km.

**Better:** keep a second variable for the remainder in millimetres.

| Call | Remainder + 300 mm | Whole metres added | New remainder | Sum |
|---|---|---|---|---|
| 1 | 300 | 0 | 300 | 0 m |
| 2 | 600 | 0 | 600 | 0 m |
| 3 | 900 | 0 | 900 | 0 m |
| 4 | 1,200 | 1 | 200 | 1 m |
| 5 | 500 | 0 | 500 | 1 m |

After one second there were 50 calls: 50 × 300 mm = 15,000 mm. The sum is **15 m** and the remainder is 0.
Nothing is lost.

`NeoGlbDa_LSum` uses this principle: a fine remainder and a sum in larger units. The same trick helps wherever
small steps are added to a large number, for example for operating time or consumed fuel.

A floating-point variable is not a simple way out. A 32-bit float has about seven decimal digits. At 100,000
km = 100,000,000 m the distance between two neighbouring numbers is 8 m. Adding 0.3 m changes nothing.

#### 4. Elsewhere

AUTOSAR Classic has a standard module for modes, the BSW Mode Manager. It collects mode requests and executes
rules. An application can use it for vehicle modes too, but a mode that depends on physical values usually
still needs a component that prepares the request. See
[Mode Management](../../../11_Basic-Software/01_Mode-Management/README.md).

In newer vehicles a central computer often owns the vehicle data and the vehicle modes. A single owner stays the
important point, also when it moves to another control unit.

**Related**
- [01 · Powertrain coordination](01_powertrain_coordination.md)
- [04 · Vehicle motion](04_vehicle_motion.md)
- [10 · Field data management](10_field_data_management.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
