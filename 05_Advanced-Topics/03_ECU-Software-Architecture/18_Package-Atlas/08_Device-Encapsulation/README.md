# Device Encapsulation

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Device Encapsulation cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoAirSnsr — Device encapsulation of the sensors of the air path: air mass flow, charge air pressure, ambient pressure and humidity.
- NeoDALibEnhd — Generator that writes one copy of a helper function for each configured actuator; the function tells whether a tester controls the actuator.
- NeoDASrvLib — Library of single steps for device components, such as reading an input, range and noise checks, and offset correction.
- NeoDELib — Framework that builds standard sensors and actuators from templates, generators and common libraries, with a set of AUTOSAR component building blocks.
- NeoEGSDia — Diagnosis of the signals of exhaust-gas sensors, with common building blocks for oxygen and NOx signals.
- NeoElDev — Device encapsulation of the electrical supply: battery voltage with correction factors, and the standby supply.
- NeoExhDvP — Device encapsulation of exhaust pressure sensors, such as a differential pressure sensor.
- NeoExhDvT — Device encapsulation of exhaust temperature sensors, and a field with temperatures for other functions.
- NeoFlDev — Device encapsulation of the fuel level sensor and of the sensor for water in the fuel filter.
- NeoHEGN — Device encapsulation of the heated NOx sensor with its lambda signal.
- NeoOil — Device encapsulation of the oil pressure and oil level sensors, and the control of the oil pressure.
- NeoPtDev — Device encapsulation of the starting system (starter, start signal).
- NeoSCRDev — Device encapsulation of the sensors and heaters of the urea system.
- NeoTDev — Device encapsulation of temperature sensors and temperature models for coolant, oil and air.
- NeoThDev — Device encapsulation of the thermal system: fan, coolant valve and cabin heater.
- NeoVehDev — Device encapsulation of the vehicle movement (speed, longitudinal and transverse acceleration), with shared data for the pedal signals.

## The common pattern
A control function wants to read "coolant temperature" or "oil pressure". It should not care which sensor is fitted, how the
sensor is connected, or whether it works at the moment. The packages of this cluster hide these questions. They all
follow one pattern, so the package pages describe only what is special.

```mermaid
flowchart LR
  subgraph SEN["Sensor: from left to right"]
    direction LR
    RAW["Raw value<br/>pin, SENT or bus"] --> CNV["Driver part _DD<br/>convert, check the<br/>electrical state"]
    CNV --> PLA["Virtual device _VD<br/>is it plausible?"]
    MOD["Model or<br/>fixed value"] --> SUB
    PLA --> SUB["Choose measured or<br/>substitute value"]
    SUB --> OUT["Value and quality<br/>for all functions"]
  end
  subgraph ACT["Actuator: from left to right"]
    direction LR
    SP["Set points of<br/>several functions"] --> COO["Coordination:<br/>who wins?"]
    COO --> DRV["Virtual device<br/>and driver part"]
    DRV --> PST["Power stage<br/>or bus message"]
  end
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  class CNV,PLA,MOD,SUB,OUT,SP,COO,DRV app
  class RAW,PST ecu
```
*Sensor: the value becomes more reliable from step to step. Actuator: it works in the other direction and needs a coordination first.*

- The **driver part** (`_DD`, device driver) knows the sensor. It turns the raw value into a physical value and finds
  electrical faults, such as a broken wire.
- The **virtual device** (`_VD`) knows the meaning of the value. It asks whether the value can be true.
- If not, a **substitute value** takes over: the last good value, a fixed value or a value from a model.
- The **signal quality** travels with the value. A reader can see whether the value was measured or replaced.

AUTOSAR describes the same layers in a design pattern (TR_AIDesignPatternsCatalogue 3.4).
[Application architecture](../../12_Application-Software/01_Application-Architecture/README.md) explains the steps in detail.

What the device packages have in common:

| Subject | Usual form |
|---|---|
| Code | One `.c` file for each folder, often generated from a function model on the PC of the developer |
| Description | `*_neoparvar.xml` with variables, parameters, interfaces and processes, and XML files for configuration items and faults |
| `__` folders | Shared headers and data of the package or of one device |
| Configuration | System constants select parts when the software is built. Calibration data holds curves and times. A folder in `NeoConf` is the exception |
| Scheduling | A process for the initialisation, one or more periodic processes, often one for a cleared fault memory. The entries are in the schedule file of `NeoConf/NeoOsShell` |
| AUTOSAR form | Application components of the older kind, with messages and processes |

### Which package for which device?

| Kind of device | Package |
|---|---|
| Air mass flow, charge air pressure, ambient pressure, humidity | `NeoAirSnsr` |
| Temperature of coolant, oil and air | `NeoTDev` |
| Temperature in the exhaust | `NeoExhDvT` |
| Pressure in the exhaust | `NeoExhDvP` |
| NOx sensor with lambda signal | `NeoHEGN` |
| Fuel level, water in the fuel filter | `NeoFlDev` |
| Pressure and level of the oil | `NeoOil` |
| Sensors and heaters of the urea system | `NeoSCRDev` |
| Battery voltage, standby supply | `NeoElDev` |
| Starter, start signal | `NeoPtDev` |
| Fan, coolant valve, cabin heater | `NeoThDev` |
| Vehicle speed and acceleration | `NeoVehDev` |

The table says what a package can support. A project chooses which devices a product has.

### Three libraries for the others
Three packages encapsulate no device. Their names are close to each other, but they work in different ways.

| Library | What you get | How it serves many devices | Choose it when |
|---|---|---|---|
| `NeoDELib` | A complete device | A generator writes the code from a list of devices and features | The device is a standard sensor or actuator |
| `NeoDASrvLib` | One single step, for example a range check | One function for all, each caller passes its own data | You write a special device and need a proven step |
| `NeoDALibEnhd` | One small helper function about tester access | A generator writes one copy for each actuator | A function must know whether a tester controls an actuator |

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoAirSnsr — air mass, air pressure and humidity as physical values](01_learning/01_NeoAirSnsr.md) · [practice](04_practice/01_NeoAirSnsr.toml) | `01_learning/01_NeoAirSnsr.md` | reviewed |
| 02 | [NeoDALibEnhd — one helper function for each configured actuator](01_learning/02_NeoDALibEnhd.md) · [practice](04_practice/02_NeoDALibEnhd.toml) | `01_learning/02_NeoDALibEnhd.md` | reviewed |
| 03 | [NeoDASrvLib — a tool box of single steps for devices](01_learning/03_NeoDASrvLib.md) · [practice](04_practice/03_NeoDASrvLib.toml) | `01_learning/03_NeoDASrvLib.md` | reviewed |
| 04 | [NeoDELib — the framework that builds standard sensors and actuators](01_learning/04_NeoDELib.md) · [practice](04_practice/04_NeoDELib.toml) | `01_learning/04_NeoDELib.md` | reviewed |
| 05 | [NeoEGSDia — checking the signals of exhaust-gas sensors](01_learning/05_NeoEGSDia.md) · [practice](04_practice/05_NeoEGSDia.toml) | `01_learning/05_NeoEGSDia.md` | reviewed |
| 06 | [NeoElDev — battery voltage and standby supply](01_learning/06_NeoElDev.md) · [practice](04_practice/06_NeoElDev.toml) | `01_learning/06_NeoElDev.md` | reviewed |
| 07 | [NeoExhDvP — exhaust pressure as a checked value](01_learning/07_NeoExhDvP.md) · [practice](04_practice/07_NeoExhDvP.toml) | `01_learning/07_NeoExhDvP.md` | reviewed |
| 08 | [NeoExhDvT — exhaust temperatures and the temperature field](01_learning/08_NeoExhDvT.md) · [practice](04_practice/08_NeoExhDvT.toml) | `01_learning/08_NeoExhDvT.md` | reviewed |
| 09 | [NeoFlDev — fuel level and water in the fuel filter](01_learning/09_NeoFlDev.md) · [practice](04_practice/09_NeoFlDev.toml) | `01_learning/09_NeoFlDev.md` | reviewed |
| 10 | [NeoHEGN — the NOx sensor with its lambda signal](01_learning/10_NeoHEGN.md) · [practice](04_practice/10_NeoHEGN.toml) | `01_learning/10_NeoHEGN.md` | reviewed |
| 11 | [NeoOil — oil pressure, oil level and the pressure control](01_learning/11_NeoOil.md) · [practice](04_practice/11_NeoOil.toml) | `01_learning/11_NeoOil.md` | reviewed |
| 12 | [NeoPtDev — starter and start signal](01_learning/12_NeoPtDev.md) · [practice](04_practice/12_NeoPtDev.toml) | `01_learning/12_NeoPtDev.md` | reviewed |
| 13 | [NeoSCRDev — sensors and heaters of the urea system](01_learning/13_NeoSCRDev.md) · [practice](04_practice/13_NeoSCRDev.toml) | `01_learning/13_NeoSCRDev.md` | reviewed |
| 14 | [NeoTDev — temperatures of coolant, oil and air](01_learning/14_NeoTDev.md) · [practice](04_practice/14_NeoTDev.toml) | `01_learning/14_NeoTDev.md` | reviewed |
| 15 | [NeoThDev — fan, coolant valve and cabin heater](01_learning/15_NeoThDev.md) · [practice](04_practice/15_NeoThDev.toml) | `01_learning/15_NeoThDev.md` | reviewed |
| 16 | [NeoVehDev — vehicle speed and acceleration](01_learning/16_NeoVehDev.md) · [practice](04_practice/16_NeoVehDev.toml) | `01_learning/16_NeoVehDev.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoAirSnsr` | Air mass flow, air pressures, humidity | A wrong air mass or ambient pressure | Air temperature: `NeoTDev`; use of the values: `NeoAirMod`, `NeoBstCtl` |
| `NeoDALibEnhd` | Template and generator of one helper function | The flag "a tester controls this actuator" | Complete devices: `NeoDELib` |
| `NeoDASrvLib` | Single steps for devices | The method of a check or an offset correction | The limits: in the calibration data of the device |
| `NeoDELib` | Framework for standard devices | The method of all standard sensors and actuators | The list of devices: `NeoConf/NeoDELib` |
| `NeoEGSDia` | Diagnosis of exhaust-gas sensor signals | Structure of the signal checks | The sensor: `NeoHEGN`; the prepared value: `NeoEGSPrepn` |
| `NeoElDev` | Battery voltage, standby supply | Voltage and correction factors | Generator and energy: `NeoElSS` |
| `NeoExhDvP` | Exhaust pressure | Offset and filter of the pressure | Exhaust temperature: `NeoExhDvT` |
| `NeoExhDvT` | Exhaust temperatures, temperature field | A temperature that is read by index | Models: `NeoExhMod`; other temperatures: `NeoTDev` |
| `NeoFlDev` | Fuel level, water in the filter | Level and its plausibility | Fuel pressure, fuel temperature and pumps: `NeoFlSply` |
| `NeoHEGN` | NOx sensor with lambda signal | Messages, heater and status of the sensor | Values for control functions: `NeoEGSPrepn` |
| `NeoOil` | Pressure and level of the oil, pressure control | Set point and control of the oil pressure | Temperature of the oil: `NeoTDev`; oil service: `NeoEngM` |
| `NeoPtDev` | Starter and start signal | Is the starter active? | The decision to start: `NeoPwrTrn` and `NeoEngStrt` |
| `NeoSCRDev` | Sensors and heaters of the urea system | Tank sensor, pressure sensor, heater | Dosing components: `NeoDosCpt`; coordination: `NeoDnoxCtl` |
| `NeoTDev` | Temperatures of coolant, oil, air | "How warm is the engine?" | Exhaust: `NeoExhDvT`; fuel: `NeoFlSply` |
| `NeoThDev` | Fan, coolant valve, cabin heater | State of one of these devices | A thermal reason that keeps the engine running: `NeoThS` |
| `NeoVehDev` | Speed and acceleration of the vehicle | Offset of an acceleration signal | The messages: `NeoComVeh` |

## In the Reference Package
- Layer: device-encapsulation.
- `NeoAirSnsr`: 42 module folders; 3 arxml, 35 c, 31 h, 144 xml.
- `NeoDALibEnhd`: 3 module folders; 2 arxml, 7 java, 3 tpl, 1 xml.
- `NeoDASrvLib`: 22 module folders; 34 c, 36 h, 25 xml.
- `NeoDELib`: 161 module folders; 230 arxml, 86 c, 184 h, 17 java, 7 tpl, 64 xml.
- `NeoEGSDia`: 17 module folders; 16 c, 5 h, 72 xml.
- `NeoElDev`: 7 module folders; 4 c, 5 h, 17 xml.
- `NeoExhDvP`: 7 module folders; 4 c, 7 h, 24 xml.
- `NeoExhDvT`: 10 module folders; 8 c, 4 h, 31 xml.
- `NeoFlDev`: 8 module folders; 5 c, 7 h, 30 xml.
- `NeoHEGN`: 18 module folders; 2 arxml, 17 c, 4 h, 76 xml.
- `NeoOil`: 20 module folders; 1 arxml, 17 c, 6 h, 55 xml.
- `NeoPtDev`: 7 module folders; 1 arxml, 4 c, 2 h, 21 xml.
- `NeoSCRDev`: 14 module folders; 13 c, 4 h, 69 xml.
- `NeoTDev`: 49 module folders; 42 c, 66 h, 208 xml.
- `NeoThDev`: 6 module folders; 1 arxml, 5 c, 22 xml.
- `NeoVehDev`: 10 module folders; 6 c, 2 h, 32 xml.
- Package pages: [NeoAirSnsr](01_learning/01_NeoAirSnsr.md), [NeoDALibEnhd](01_learning/02_NeoDALibEnhd.md), [NeoDASrvLib](01_learning/03_NeoDASrvLib.md), [NeoDELib](01_learning/04_NeoDELib.md), [NeoEGSDia](01_learning/05_NeoEGSDia.md), [NeoElDev](01_learning/06_NeoElDev.md), [NeoExhDvP](01_learning/07_NeoExhDvP.md), [NeoExhDvT](01_learning/08_NeoExhDvT.md), [NeoFlDev](01_learning/09_NeoFlDev.md), [NeoHEGN](01_learning/10_NeoHEGN.md), [NeoOil](01_learning/11_NeoOil.md), [NeoPtDev](01_learning/12_NeoPtDev.md), [NeoSCRDev](01_learning/13_NeoSCRDev.md), [NeoTDev](01_learning/14_NeoTDev.md), [NeoThDev](01_learning/15_NeoThDev.md), [NeoVehDev](01_learning/16_NeoVehDev.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
