---
id: ecu-asw-vehicle-and-powertrain-n-08-thermal-system
title: Thermal system
kind: concept
packages: [NeoThS, NeoThDev]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.3, 6.3.4" }
  code:
    - { package: NeoThS, path: "NeoThS/NeoCoTS_EnaSSE/neocots_enasse.c" }
    - { package: NeoThS, path: "NeoThS/NeoTSDa_tClnt/neotsda_tclnt.c" }
    - { package: NeoThDev, path: "NeoThDev/NeoFan_DD/neofan_dd.c" }
status: reviewed
---

# Cornell Notes

## Topic: Thermal system

### Cue Column
- Where does the heat of an engine go?
- Which actuators can change the cooling?
- How do `NeoThS` and `NeoThDev` share the work?
- How do you calculate the temperature rise in a coolant flow?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    E["Engine<br/>gives heat"] -->|"hot coolant"| V["Valve"]
    V -->|"warm-up: short way"| P["Pump"]
    V -->|"hot: long way"| R["Radiator<br/>gives heat to air"]
    R --> P
    P -->|"cool coolant"| E
    F["Fan and shutter"] -.->|"air flow"| R
    classDef eab fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    class E,V,P,R,F eab
```
*Two ways for the coolant: a short one while the engine warms up, and a long one through the radiator.*

Roughly one third of the energy in the fuel becomes mechanical work. A large part of the rest leaves with the
exhaust gas, and another large part goes into the coolant. The **thermal system** must do two opposite things:

- **Warm up fast.** Cold oil means friction, and a cold engine needs more fuel.
- **Never get too hot.** Metal, seals and oil have limits.

Between the two there is a range in which the software can choose. It has a few levers: the coolant flow, the
path of the coolant, and the air flow through the radiator. Each lever costs something. A fan needs electrical
power. An open radiator shutter increases the air resistance of the vehicle.

AUTOSAR names the engine temperature as common data for the operation of the engine (`EXP_AIPowertrain`
5.3.3). The coordination of thermal energy belongs to the vehicle level (6.3.4), because the cabin, the
battery and the gearbox also need heat or cooling.

#### 2. In the Reference Package

##### System and devices

The two packages repeat the pattern of the electrical supply. `NeoThS` is the **system** level and answers
questions. `NeoThDev` is the **device** level and knows single devices. They hold parts of a thermal system, not a
complete coolant temperature control. Three examples:

| Component | Package | Job |
|---|---|---|
| `NeoCoTS_EnaSSE` | `NeoThS` | One thermal answer for the start-stop function |
| `NeoTSDa_tClnt` | `NeoThS` | Coolant temperature under system names |
| `NeoFan_DD` | `NeoThDev` | Device driver of a fan |

The table shows what the software can support. It does not say what a vehicle has. A project chooses its parts.

##### One answer from many temperatures

`NeoCoTS_EnaSSE` is a small coordinator. Before a start-stop function switches the engine off, somebody must ask the
thermal side: is there a thermal reason to keep the engine running? In general there can be many reasons, for example an engine
that is still cold or a cabin that needs heat. The component gives **one** answer for all of them. Which reasons count is a
decision of the project.

```mermaid
flowchart LR
    A["Reason 1"] --> C["Thermal<br/>coordinator"]
    B["Reason 2"] --> C
    D["Reason 3"] --> C
    C -->|"one answer"| S["Start-stop<br/>logic"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class A,B,D,C,S app
```
*The start-stop logic knows one signal, not each reason.*

This is a design pattern. Without the component, the start-stop logic would have to know each thermal function. A new
thermal reason changes only `NeoCoTS_EnaSSE`.

A temperature near a limit moves up and down a little. A simple comparison would switch the answer all the
time. The usual cure is a **hysteresis**: one threshold for "on" and a different one for "off". The worked
example shows the effect.

##### Fan: drive is not speed, and speed is not power

`NeoFan_DD` is the device driver of a fan. The drive of a fan is usually given as a percentage. Such a value is easy to
compare: 100 % means "as much as possible" for each fan type.

Be careful with the meaning of a percentage. The share of the drive, the share of the speed and the share of the
power are three different numbers. The relation between speed and power is strongly curved, as the next part
shows.

##### Why a thermal device needs a virtual device

This part is general knowledge. A function that wants cooling thinks in shares: "open the valve to 40 %". A valve
thinks in angles, end positions and voltages. A virtual device stands between them. It turns the share into an
angle and knows the valve. When another valve type is chosen, the wish stays the same.

Such a device often keeps some data over a power cycle, for example learned end positions, because a mechanical
part wears.

#### 3. Worked Example

All values are invented.

**Step 1: temperature rise in the engine.** The engine gives 40 kW to the coolant. The flow is 1.0 kg/s. The
mixture of water and glycol stores 3.6 kJ per kg and kelvin.

`ΔT = heat flow / (mass flow × specific heat) = 40 / (1.0 × 3.6) = 11.1 K`

The coolant enters with 79 °C and leaves with about **90 °C**. With half the flow the rise would be 22.2 K.
That puts more stress on the metal.

**Step 2: a balance that does not fit.** The radiator can give away only 36 kW. 4 kW stay in the system. The
coolant (10 kg × 3.6 = 36 kJ/K) and the metal around it (50 kg × 0.5 = 25 kJ/K) store 61 kJ/K together.

`temperature rise = 4 / 61 = 0.066 K/s ≈ 3.9 K per minute`

The system is slow. A task with 100 ms would be fast enough, because in 100 ms this temperature changes by less
than 0.01 K.

**Step 3: the fan.** The power that a fan needs grows with the third power of its speed.

| Relative speed | Relative power |
|---|---|
| 50 % | 12.5 % |
| 80 % | 51.2 % |
| 100 % | 100 % |

A fan at 80 % speed needs only about half of the full power. Running a fan early and slowly is cheaper than
late and at full speed.

**Step 4: hysteresis.** A function switches on above 95 °C and off below 91 °C. The temperature is 94, 96, 94,
96, 94, 90 °C.

- With one threshold at 95 °C: off, on, off, on, off, off. The state changes four times.
- With hysteresis: off, on, on, on, on, off. The state changes **twice**.

#### 4. Elsewhere

Older engines use a wax thermostat. It opens by itself at a fixed temperature and needs no software. An
electrical valve or a pump with variable speed lets the software choose the temperature, for example warmer at
low load to save friction.

Newer vehicles often have one thermal manager for the whole vehicle. It moves heat between drive, cabin and
battery and gives set points to pumps and valves.

**Related**
- [07 · Electrical supply](07_electrical_supply.md)
- [09 · Temperature devices](09_temperature_devices.md)
- [Air System](../../02_Air-System/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
