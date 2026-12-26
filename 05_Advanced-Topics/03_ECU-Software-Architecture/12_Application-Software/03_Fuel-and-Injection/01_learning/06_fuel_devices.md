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
status: reviewed
---

# Cornell Notes

## Topic: Fuel devices

### Cue Column
- What is the difference between a device driver and a virtual device?
- Why should a function never read a sensor voltage directly?
- Why does the tank level need a slow filter?
- Why is a second, independent source useful for a plausibility check?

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
the virtual device driver (3.8.4). Filters that delay a value are drawn in the device driver there (3.8.5.1). Existing
software often draws this border in another way.

#### 2. In the Reference Package

`NeoFlDev` is a small package with five C files. It covers two devices:

| Component | Device | Layer |
|---|---|---|
| `NeoFlLvl_DD` | Tank level | Device driver |
| `NeoFlLvl_VD` | Tank level | Virtual device |
| `NeoFlLvl_VDPlaus` | Tank level | Virtual device, plausibility |
| `NeoFlFWLvl_DD` | Water in the fuel filter | Device driver |
| `NeoFlFWLvl_VD` | Water in the fuel filter | Virtual device |

The endings `_DD` and `_VD` show the layer at once. The rest of this part uses the two devices as examples for the general method. It does
not describe the calculation of the product.

##### Water in the filter

Diesel fuel can contain water. It damages the high-pressure pump, so the filter collects it, and a sensor reports when it must be
drained. The function behind it needs only one answer: water, yes or no. The way to this answer depends on the sensor:

- **Digital signal:** read a pin. The driver must know which level means "water".
- **Analog signal:** read a voltage, check the range and form a yes/no value with a **hysteresis**. The value
  switches on at one limit and off at another one, so noise does not make it flicker.

This is the job of a device driver such as `NeoFlFWLvl_DD`: whatever the sensor delivers, the output looks the same. The virtual device
`NeoFlFWLvl_VD` does not see the difference. A typical task at this level is **debouncing**: a value counts only after it has been stable for
some time.

##### Tank level: hide the source

`NeoFlLvl_DD` has the same role for the tank level. A device driver does not have to read a pin. In general, a value can come from an own
sensor, from another ECU or from shared software. A project chooses. The layers above do not notice the choice. This is the best argument for
the encapsulation: if the source changes, the interface stays the same.

`NeoFlLvl_VD` offers the value to rely on. A tank level is a good example of why a raw value is not enough. Fuel moves in every bend and at
every braking. The general remedy is a **low-pass filter**: it follows slow changes and ignores quick ones. But a filter also has a
price. It is late when the level really changes quickly, for example at the petrol station. Part 3 calculates both cases.

##### Plausibility from another source

`NeoFlLvl_VDPlaus` is the place for the plausibility check of the level. An electrical check finds a broken wire, but not a float that is
stuck. For this, a value must be compared with something **independent**. For a tank, the fuel consumption is a textbook example: an
engine ECU knows how much it has injected. If much fuel was used and the level did not move, one of the two is wrong. `NeoFlSys_FlCons` in
`NeoFlSply` is the place of the consumption. This note gives only the idea, not the rules of a check.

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
