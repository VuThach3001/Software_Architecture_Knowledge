---
id: ecu-asw-vehicle-and-powertrain-n-04-vehicle-motion
title: Vehicle motion
kind: concept
packages: [NeoVehM]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.1, 5.4.1, 6.3.5" }
  code:
    - { package: NeoVehM, path: "NeoVehM/NeoCoVMD_TrqDesCoord/neocovmd_trqdescoord.c" }
    - { package: NeoVehM, path: "NeoVehM/NeoVMD_CalcTrqRat/neovmd_calctrqrat.c" }
    - { package: NeoVehM, path: "NeoVehM/NeoCoVeh_ModeCoord/neocoveh_modecoord.c" }
status: reviewed
---

# Cornell Notes

## Topic: Vehicle motion

### Cue Column
- Which forces act against a moving vehicle?
- Why is the torque at the wheel a good common language?
- What does `NeoVehM` contribute to vehicle motion?
- How do you get from an acceleration wish to an engine torque?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    W["Wish<br/>pedal or acceleration"] --> F["Force at<br/>the vehicle"]
    R["Driving resistance<br/>roll, air, slope"] --> F
    F --> T["Torque at<br/>the wheels"]
    T --> C["Torque at<br/>the crankshaft"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class W,R,F,T,C app
```
*A wish about the movement becomes a force, then a wheel torque, then an engine torque.*

**Vehicle motion** in the powertrain means movement along the road: driving off, accelerating, keeping the
speed and slowing down. Four forces decide what happens:

- **Rolling resistance:** the tyres change their shape. It depends on the weight and hardly on the speed.
- **Air resistance:** it grows with the square of the speed.
- **Slope force:** a part of the weight pulls the vehicle down the hill.
- **Acceleration force:** mass × acceleration.

The powertrain must deliver the sum of the four. The force acts at the wheels, so the **torque at the wheels**
is the natural quantity for a wish: `torque = force × wheel radius`.

The wheel torque has a second advantage. It does not depend on the gear. A driver who holds the pedal still
expects the same push, whatever gear is engaged. AUTOSAR also uses it. The driver request is a requested
torque that the component derives from the pedal position (`EXP_AIPowertrain` 5.4.1), and the example for the
arbitration compares requests as torque at the wheel (6.3.5). A positive value drives the wheels, a negative
one means that the wheels drive the powertrain (3.2).

#### 2. In the Reference Package

##### What the package holds

`NeoVehM` holds a wheel torque request, a load value of the engine and the coordination of special vehicle modes.
It holds no model of the driving resistances. Those are general knowledge from part 1.

| Component | Job |
|---|---|
| `NeoCoVMD_TrqDesCoord` | Provides the desired propulsion torque at the wheels |
| `NeoVMD_CalcTrqRat` | Provides a load value of the engine |
| `NeoCoVeh_ModeCoord` | Coordinates special modes of the vehicle |

Only the first two belong to motion. The third one belongs to the vehicle coordinator of
[note 02](02_vehicle_coordinator.md). A package is a unit of delivery, not always a unit of one topic.

##### An interface at the wheels

`NeoCoVMD_TrqDesCoord` offers one value: the torque that the vehicle wants at the wheels. The value has a sign and
a unit that are fixed in one place. A function that needs the request takes it from this interface.

An interface at the wheels is stable. The gearbox, the engine and the axle ratio can differ between projects.
The meaning of "torque at the wheels" stays the same.

##### Names age

`NeoVMD_CalcTrqRat` shows that names age. "TrqRat" sounds like the ratio between engine and wheel torque. In
fact the component provides a load value of the engine. The ratio between engine and wheel is in `NeoPwrTrn`,
in `NeoPT_TrqRat` ([note 01](01_powertrain_coordination.md)). Read the output of a component before you trust
its name.

##### Three places for one torque

AUTOSAR gives the conversion from the wheels to the clutch and to the crankshaft to the powertrain coordinator
(`EXP_AIPowertrain` 5.1). In the reference package three packages use the torque at different places:

1. `NeoVehM` has a torque at the wheels.
2. `NeoPwrTrn` has the torque ratio and the state of the connection.
3. The torque coordination of the engine works with crankshaft torque and inner torque. See
   [Engine Coordination](../../06_Engine-Coordination/README.md).

When you compare two torque signals, first check the place. A value of 600 Nm at the wheels can be the same
request as 175 Nm at the crankshaft.

#### 3. Worked Example

Which engine torque does an invented vehicle need? It drives 90 km/h on a road with 4 % slope and shall
accelerate with 0.8 m/s². All values are invented.

| Quantity | Value |
|---|---|
| Mass | 1,500 kg |
| Rolling resistance coefficient | 0.010 |
| Air: density × drag area (c_d · A) | 1.2 kg/m³ × 0.70 m² |
| Wheel radius | 0.30 m |
| Total ratio, efficiency | 3.6, 95 % |

**Step 1: forces** at 90 km/h = 25 m/s:

- Roll: 1,500 × 9.81 × 0.010 = 147 N
- Air: 0.5 × 1.2 × 0.70 × 25² = 263 N (262.5)
- Slope: 1,500 × 9.81 × 0.04 = 589 N (for small slopes the sine is close to the slope value)
- Acceleration: 1,500 × 0.8 = 1,200 N
- Sum: **2,198 N**

**Step 2: wheel torque.** 2,198 N × 0.30 m = **659 Nm**.

**Step 3: crankshaft torque.** 659 / (3.6 × 0.95) = **193 Nm**.

**Step 4: look at the parts.** The acceleration needs more than half of the force. Without it the vehicle
needs only 998 N, that is 299 Nm at the wheels and 88 Nm at the crankshaft. On a flat road the engine needs
only 36 Nm to keep the speed.

The numbers show that the wish for acceleration dominates the torque request. They also show why the mass is
important: a loaded vehicle changes three of the four forces.

#### 4. Elsewhere

Many textbooks put the driver request into the engine ECU as a map: pedal position and engine speed give an
engine torque. This is simple, but the push at the wheels then changes with each gear. A wheel-torque map
needs the ratio and gives a more even behaviour.

In vehicles with a central motion controller, one function distributes the wish to all systems that can move
or brake the vehicle. The engine software then sees only its own share.

**Related**
- [01 · Powertrain coordination](01_powertrain_coordination.md)
- [06 · Driver assistance interface](06_driver_assistance_interface.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
