---
id: ecu-asw-vehicle-and-powertrain-n-06-driver-assistance-interface
title: Driver assistance interface
kind: concept
packages: [NeoDrAs]
sources:
  spec:
    - { release: R19-11, document: EXP_AIChassis, section: "4.1, 4.1.3, 4.1.4, 4.5" }
    - { release: R19-11, document: EXP_AIPowertrain, section: "6.3.5" }
  code:
    - { package: NeoDrAs, path: "NeoDrAs/NeoACCI_FrcRoad/neoacci_frcroad.c" }
status: reviewed
---

# Cornell Notes

## Topic: Driver assistance interface

### Cue Column
- What does a driver assistance function ask from the powertrain?
- Why does it need the slope of the road?
- Who decides between the driver and the assistance function?
- What does `NeoDrAs` hold, and what is general knowledge?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Assistance function<br/>wants an acceleration"] --> L["Longitudinal control<br/>acceleration to torque"]
    R["Slope of<br/>the road"] --> L
    L --> X["Arbitration"]
    D["Driver<br/>pedal request"] --> X
    X --> P["Powertrain"]
    L -.-> B["Brake"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class A,L,R,D,X,P,B app
```
*The assistance function speaks about movement, the powertrain speaks about torque. Something has to translate.*

A cruise control or a distance control thinks in speed and distance. Its result is a wish such as "accelerate
with 0.5 m/s²". An engine cannot understand this. It understands torque. The **driver assistance interface**
connects the two worlds:

1. The assistance function gives a wanted **acceleration**.
2. A longitudinal control turns it into a **force** and then into a **torque**.
3. An **arbitration** compares this torque with the request of the driver.
4. The powertrain, and if needed the brake, carry it out.

AUTOSAR uses the same steps. The free cruise control calculates a target acceleration from the set speed
(`EXP_AIChassis` 4.1.3). With distance control, a second component calculates its own target, and the two are
arbitrated (4.1.4). The software component for vehicle longitudinal control receives the acceleration command
and distributes torque commands to the powertrain or the brake system (4.5).

This cut has a big advantage. The assistance function needs no knowledge about engine, gear or ratio. The same
function works in another vehicle.

#### 2. In the Reference Package

##### A small package with a big name

`NeoDrAs` holds one value, the inclination of the road, and no assistance function. Everything else in this note
about cruise control, distance control and arbitration is general knowledge.

##### What the component does

`NeoACCI_FrcRoad` provides the **inclination of the road** as an angle in the unit that the application uses. The
name says what the value is for: *FrcRoad* stands for the force that the road adds.

The calculation is only a change of unit and offset. Still, it is worth a component of its own, for two
reasons:

- **One place for the unit.** An inclination can be given as a percentage, in degrees or in radians. Without the
  component each user would have to convert it again.
- **One place for the sign.** Is "uphill" positive? The component decides this once.

##### Why the slope matters

A slope of a few per cent needs as much force as a clear acceleration. Without the slope, the controller would
first be too weak on a hill. The speed would drop until the error is large enough. With the slope force as a
**pre-control**, the torque changes together with the road, and the controller corrects only small errors.

```mermaid
flowchart LR
    A["Wanted<br/>acceleration"] --> S(("+"))
    R["Road inclination<br/>as an angle"] --> G["Slope force"]
    G --> S
    W["Roll and air<br/>resistance"] --> S
    S --> T["Torque at<br/>the wheels"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class A,R,G,W,S,T app
```
*The textbook use of the inclination: the slope force is added before the controller sees an error.*

The devices of [note 03](03_vehicle_devices.md) show the other direction: there the slope follows from an
acceleration sensor.

##### The arbitration idea

The usual rule between driver and assistance is simple: the **larger** of the two torque requests wins.

- The driver presses the pedal more than the assistance needs: the driver wins and the vehicle becomes faster.
- The driver takes the foot off the pedal: the request of the assistance is larger, so it keeps the speed.

A comparison is only possible when both requests use the same quantity at the same place, for example torque
at the wheels. This is the reason for all the conversions before.

AUTOSAR shows such an arbitration as an example: first the maximum of the driver request and the request of
the longitudinal control, later the requests of the stability control. The text says clearly that it is not a
standard for the behaviour (`EXP_AIPowertrain` 6.3.5).

#### 3. Worked Example

An invented assistance function wants 0.5 m/s². The vehicle has a mass of 1,500 kg and a wheel radius of 0.30
m. Roll and air resistance are together 300 N at this speed. All values are invented.

**Step 1: slope as an angle.** A slope of 3 % means 3 m of height on 100 m of flat distance. The angle is
atan(0.03) = 1.72° or 0.030 rad.

**Step 2: forces.**

| Force | Uphill 3 % | Flat | Downhill 3 % |
|---|---|---|---|
| Acceleration: 1,500 × 0.5 | 750 N | 750 N | 750 N |
| Slope: 1,500 × 9.81 × sin(1.72°) | +441 N | 0 N | −441 N |
| Roll and air | 300 N | 300 N | 300 N |
| Sum | **1,491 N** | **1,050 N** | **609 N** |
| Torque at the wheels (× 0.30 m) | **447 Nm** | **315 Nm** | **183 Nm** |

The same wish needs between 183 Nm and 447 Nm. The slope alone makes 132 Nm in each direction.

**Step 3: arbitration, uphill case.**

- The driver asks for 380 Nm: max(380, 447) = 447 Nm. The assistance function decides.
- The driver asks for 600 Nm: max(600, 447) = 600 Nm. The driver decides.

**A unit mistake.** If a reader takes the value 3 as degrees and not as a percentage, the slope force becomes
1,500 × 9.81 × sin(3°) = 770 N. This is 329 N too much. That is why the conversion belongs in one component.

#### 4. Elsewhere

Some systems send a torque request from the assistance unit straight to the engine. The conversion then lies
in the other unit, which must know mass, ratio and wheel radius. The acceleration interface is easier to
reuse.

In a central vehicle computer, a motion service receives all wishes as accelerations and does the arbitration
before anything is sent to engine or brake. The engine software then sees one request only.

**Related**
- [04 · Vehicle motion](04_vehicle_motion.md)
- [05 · Speed control](05_speed_control.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
