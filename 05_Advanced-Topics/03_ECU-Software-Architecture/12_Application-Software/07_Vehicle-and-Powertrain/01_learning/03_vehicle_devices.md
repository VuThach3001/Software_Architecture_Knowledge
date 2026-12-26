---
id: ecu-asw-vehicle-and-powertrain-n-03-vehicle-devices
title: Vehicle devices
kind: concept
packages: [NeoVehDev, NeoPtDev]
sources:
  spec:
    - { release: R19-11, document: EXP_AIChassis, section: "2.5.4, 4.14" }
  code:
    - { package: NeoVehDev, path: "NeoVehDev/NeoVehV_VD/neovehv_vd.c" }
    - { package: NeoPtDev, path: "NeoPtDev/NeoStrt_VD/neostrt_vd.c" }
status: reviewed
---

# Cornell Notes

## Topic: Vehicle devices

### Cue Column
- What does a device component hide?
- How do you get an acceleration from a speed?
- Why is the difference between two neighbouring samples a bad acceleration?
- Why does an acceleration sensor show a value on a hill when the vehicle stands still?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Sensor"] --> D["Device driver<br/>raw value to<br/>physical value"]
    D --> V["Virtual device<br/>one trusted value"]
    V --> A["Speed"]
    V --> B["Acceleration"]
    A --> F["Many functions"]
    B --> F
    classDef eab fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class S,D eab
    class V,A,B,F app
```
*Functions read a physical value from a virtual device. They do not know the source.*

A **device component** stands between a sensor or actuator and the functions that use it. Two levels are
common:

- The **device driver** (DD) knows the electrical side. It makes a physical value out of a raw value.
- The **virtual device** (VD) offers the value that all functions shall use.

The functions depend only on the virtual device. When the sensor changes, only the device component changes.
The topic [Air System](../../02_Air-System/README.md) explains the pattern in detail. The sensors themselves are
in [Sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md).

AUTOSAR has a similar idea for the chassis domain. It names several processing levels of a sensor signal: raw
signal, base signal, standard signal and fused signal (`EXP_AIChassis` 2.5.4). Raw signals depend on the
hardware and shall not be used as an interface. The vehicle speed is given as an example of a fused signal.
The acceleration sensors belong to a component that serves the chassis domain, and other domains may use them
too (4.14).

#### 2. In the Reference Package

##### What is in the packages

`NeoVehDev` holds devices of the vehicle, `NeoPtDev` holds devices of the starting system. Two examples:

| Component | Package | Job |
|---|---|---|
| `NeoVehV_VD` | `NeoVehDev` | Virtual device of the vehicle speed |
| `NeoStrt_VD` | `NeoPtDev` | Virtual device of the starter |

The suffixes `_DD` and `_VD` show the level. A folder shows what the software can support. A project chooses its
devices.

##### Vehicle speed

`NeoVehV_VD` provides the vehicle speed for the whole software. Two questions must be answered once, in this one
place:

- **With or without a sign?** Most functions want to know only "how fast". A few must know the direction.
- **Which unit and which resolution?** All readers must use the same ones.

##### From speed to acceleration

Many functions also need the change of the speed. The textbook way is a **difference quotient**: a new speed
value minus an older one, divided by the time between them. For this, software keeps a few old values. The worked
example shows why the two values should not be direct neighbours.

Both values must belong to the same movement. If the older value comes from before a stop or from a time without a valid signal,
the difference looks like a huge acceleration. A good function therefore knows when its old values are no longer useful.

##### Acceleration sensors and the hill

A sensor can measure an acceleration directly. This part is general knowledge about such sensors.

An acceleration sensor cannot tell a hill from a change of speed. On a slope, gravity pulls a small mass in the
sensor in the same direction as acceleration does. A sensor along the vehicle axis therefore shows:

`sensor value = change of speed + slope part + sensor error`

This is a problem and a chance. If you know the change of speed from the wheels, you can remove it. What
remains is the slope and the error.

The two are hard to separate. A single measurement cannot do it, because a small error looks exactly like a small
slope. Two measurements can. Let the vehicle stand on a hill, measure, turn it around and measure again at the same
place. The slope part changes its sign, the error does not. With the invented values 0.59 and −0.39 m/s² the error is
(0.59 − 0.39) / 2 = 0.10 m/s², and the slope part is 0.49 m/s².

This shows the general rule for learning an error: find a property that the wanted signal has and the error does not have.

#### 3. Worked Example

All values are invented. A vehicle accelerates with exactly 1.0 m/s². The speed is delivered every 40 ms with
a resolution of 0.1 m/s, and smaller parts are cut off.

| Sample | True speed | Delivered speed | Difference to the previous one | Acceleration from it |
|---|---|---|---|---|
| 0 | 20.00 | 20.0 | – | – |
| 1 | 20.04 | 20.0 | 0.0 | 0.0 m/s² |
| 2 | 20.08 | 20.0 | 0.0 | 0.0 m/s² |
| 3 | 20.12 | 20.1 | 0.1 | 2.5 m/s² |
| 4 | 20.16 | 20.1 | 0.0 | 0.0 m/s² |
| 5 | 20.20 | 20.2 | 0.1 | 2.5 m/s² |

The difference between neighbours jumps between 0 and 2.5 m/s². The correct value 1.0 never appears.

Now take samples 0 and 5: (20.2 − 20.0) / (5 × 0.040 s) = 0.2 / 0.2 = **1.0 m/s²**.

The price is a delay. The result describes the average of the last 200 ms, so it fits to a moment 100 ms ago.
More distance between the two samples gives a calmer signal and a longer delay.

**With a sensor.** At the same time an acceleration sensor along the vehicle axis shows 1.49 m/s². The slope part is 1.49 − 1.00 =
0.49 m/s². With g = 9.81 m/s² this is 0.49 / 9.81 = 0.05, so the road climbs about **5 %** if the sensor has
no error.

#### 4. Elsewhere

An alternative to the difference is an observer, for example a Kalman filter. It combines the speed of the
wheels and the acceleration sensor. The result is calm and fast, but it needs a model and more tuning. Brake
and stability systems often work this way.

In a service-oriented architecture, a vehicle speed service replaces the virtual device. The idea stays the
same: one provider, many users, and no user knows the sensor.

**Related**
- [04 · Vehicle motion](04_vehicle_motion.md)
- [09 · Temperature devices](09_temperature_devices.md)
- [Application Architecture](../../01_Application-Architecture/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
