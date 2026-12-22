---
id: ecu-asw-fuel-and-injection-n-06-fuel-devices
title: Fuel devices
kind: concept
packages: [NeoFlDev, NeoFlSply]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4, 3.8.4, 3.8.5" }
  code:
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlLvl_DD/neofllvl_dd.c" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlLvl_VD/neofllvl_vd.c" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlLvl_VDPlaus/neofllvl_vdplaus.c" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlFWLvl_DD/neoflfwlvl_dd.c" }
    - { package: NeoFlDev, path: "NeoFlDev/NeoFlFWLvl_VD/neoflfwlvl_vd.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoFuelT_DD/neofuelt_dd.c" }
status: draft
---

# Cornell Notes

## Topic: Fuel devices

### Cue Column
- What is the difference between a device driver and a virtual device?
- Why should a function never read a sensor voltage directly?
- Why does the tank level need a slow filter?
- How can fuel consumption check a level sensor?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Sensor or<br/>other source"] --> D["Device driver (DD)<br/>physical value"]
  D --> V["Virtual device (VD)<br/>value to rely on"]
  R["Replacement<br/>value"] --> V
  V --> F["Functions and<br/>display"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef hw fill:#ffd6d6,color:#512321
  class D,V,R,F app
  class S hw
```
*The device driver knows the sensor. The virtual device knows what the rest of the software needs.*

A function wants to know "how much fuel is in the tank?". It should not know the type of sensor, its voltage or its faults. **Device
encapsulation** hides these details in two layers:

| Layer | Question | Typical work |
|---|---|---|
| Device driver (DD) | What does the sensor say? | Read the raw value, check the electrical range, convert it to a physical value |
| Virtual device (VD) | Which value should be used? | Filter, check plausibility, switch to a replacement value, report the quality |

If a project changes the sensor, only the device driver changes. If the project needs another replacement strategy, only
the virtual device changes.

AUTOSAR describes the same idea as *Sensor and Actuator Pattern* (TR_AIDesignPatternsCatalogue 3.4). It has three layers. An extra **electrical
driver** layer below handles the raw electrical value. Conversion belongs to the device driver (3.8.5), and substitution to
the virtual device driver (3.8.4). Filters that delay a value are drawn in the device driver there (3.8.5.1). In the reference
package the virtual device can filter too.

#### 2. In the Reference Package

`NeoFlDev` is a small package with five C files. It covers two devices:

| Component | Device | Layer |
|---|---|---|
| `NeoFlLvl_DD` | Tank level | Device driver |
| `NeoFlLvl_VD` | Tank level | Virtual device |
| `NeoFlLvl_VDPlaus` | Tank level | Virtual device, plausibility |
| `NeoFlFWLvl_DD` | Water in the fuel filter | Device driver |
| `NeoFlFWLvl_VD` | Water in the fuel filter | Virtual device |

All of them do their main work in the 100 ms task `NeoTask_C0_Q1_100ms`. A tank does not change quickly.

##### Water in the filter

Diesel fuel can contain water. It damages the high-pressure pump, so the filter collects it, and a sensor reports when it must be
drained. `NeoFlFWLvl_DD` is a good first example of a device driver. It supports two kinds of sensors, and a project
chooses one:

- **Digital:** read a pin and invert the value if necessary.
- **Analog:** read a voltage, check the range, convert it with a curve, and form a yes/no value with a **hysteresis**. The value
  switches on at one limit and off at another one, so noise does not make it flicker.

Both ways end in the same output: water yes or no. `NeoFlFWLvl_VD` does not see the difference. It debounces the value, which means that the value must
be stable for some time. If the signal is faulty, a default value can be used.

##### Tank level: hide the source

`NeoFlLvl_DD` publishes the level as a volume, together with the information if it is valid.

A device driver does not have to read a pin. In general, a value can come from an own sensor, from another ECU or from shared
software. A project chooses. The layers above do not notice the choice. This is the best argument for the encapsulation: if the source changes, the
interface stays the same.

`NeoFlLvl_VD` then forms the value to rely on:

1. A **low-pass filter** removes the movement of the fuel in the tank. A second, faster filter can be selected, so that refuelling is seen
   early.
2. The last good value is kept while the signal is not usable.
3. The result also gives simple states such as "full" and "empty".

##### Plausibility from another source

`NeoFlLvl_VDPlaus` compares the level with the **fuel consumption**. The consumption is known very well: `NeoFlSys_FlCons` in `NeoFlSply` adds up the
injected quantities. If the engine used several litres and the level did not move, the sensor may be stuck. This
note gives only the purpose, not the limits of the check.

##### Not all fuel devices are here

The names `_DD` and `_VD` also appear in `NeoFlSply`: `NeoFuelT_DD` and `NeoFuelT_VD` for the fuel temperature, `NeoFuelP_DD` and `NeoFuelP_VD` for the fuel
pressure. They follow the same pattern but belong to the function that needs them most. When you look for a sensor, search for the
ending and not only in the device packages.

#### 3. Worked Example

All numbers are **invented**. We use the engine of the other notes: 40 mg per combustion, 50 combustions per second, density 0.8 mg/mm³.

**Consumption.**

| Step | Calculation | Result |
|---|---|---|
| Mass per second | 40 mg · 50 | 2 g |
| Volume per second | 2,000 mg ÷ 0.8 mg/mm³ | 2,500 mm³ = 2.5 cm³ |
| Per hour | 2.5 cm³ · 3,600 | 9 litres |
| In 30 minutes | 9 ÷ 2 | 4.5 litres |

**Plausibility.** The filtered level was 40.0 litres and is now 35.6 litres. The sensor says 4.4 litres, the injection says 4.5 litres. This fits well. If the level still
showed 40.0 litres, 4.5 litres would be missing in the balance.

**Filter.** The driver brakes. The fuel moves, and for 1 s the raw level shows 30 instead of 35 litres. The filter runs every 0.1 s with a time constant of
10 s. In each step it takes over 0.1 ÷ 10 = 1 % of the difference. After 10 steps:

$$30 + (35 - 30) \cdot 0.99^{10} = 30 + 5 \cdot 0.904 = 34.5 \text{ litres}$$

The display moves by only half a litre.

**Refuelling.** The raw level jumps from 35 to 60 litres. After 10 s (100 steps) the same filter shows only

$$60 - 25 \cdot 0.99^{100} = 60 - 25 \cdot 0.366 = 50.8 \text{ litres}$$

A filter that is right for driving is too slow at the petrol station. With a time constant of 1 s (10 % for each step), the value is above 59.9 litres
after 10 s.

#### 4. Elsewhere

| Approach | Where | Difference |
|---|---|---|
| Three layers of the AUTOSAR pattern | New projects with exchangeable suppliers | More components, clearer borders |
| One component per sensor | Small ECUs | Less code, but a sensor change touches everything |
| Smart sensor with a digital protocol | Pressure and mass flow sensors | The sensor converts and checks. The device driver becomes thin |

In Linux the same idea is known from the industrial I/O subsystem: a driver for each chip, and a uniform interface for the programs above.

**Related**
- [05 · Fuel supply and rail pressure](05_fuel_supply_and_rail_pressure.md)
- [Sensors](../../../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md)
- [IO services](../../../11_Basic-Software/11_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
