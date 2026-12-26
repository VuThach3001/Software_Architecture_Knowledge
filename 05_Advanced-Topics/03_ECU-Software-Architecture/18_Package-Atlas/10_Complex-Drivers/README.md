# Complex Drivers

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Complex Drivers cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoCDShdG — Library of timer functions for complex drivers: event lists for outputs and inputs, and the programs that execute them in the timer module.
- NeoDosCpt — Complex driver for the actuators of the dosing system in the exhaust after-treatment.
- NeoEpm — Crank and cam signal processing, engine position and speed.
- NeoESVlv — Complex driver for a solenoid valve of the high-pressure fuel supply, with adaptation of its switching times.
- NeoInjVlv — Complex driver that drives the injector power stages.

## Map
```mermaid
flowchart TB
  APP["Application<br/>injection, rail pressure, dosing control"]
  INJ["NeoInjVlv<br/>injectors"]
  ESV["NeoESVlv<br/>valve of the fuel supply"]
  DOS["NeoDosCpt<br/>dosing actuators"]
  EPM["NeoEpm<br/>position and speed"]
  LIB["NeoCDShdG<br/>event lists"]
  GTM["Mcal<br/>neo_Gtm"]
  APP -->|"set points"| INJ
  APP -->|"set points"| ESV
  APP -->|"set points"| DOS
  EPM -->|"position, speed"| APP
  INJ --> LIB
  ESV --> LIB
  DOS --> LIB
  DOS --> GTM
  INJ --> EPM
  ESV --> EPM
  LIB --> EPM
  LIB --> GTM
  EPM --> GTM
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef mcal fill:#ffd6d6,color:#512321
  class APP app
  class INJ,ESV,DOS,EPM,LIB cdd
  class GTM mcal
```
*Three packages move actuators, one reads sensors, one is a library. All of them end at the timer module.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoCDShdG — the shared timer library of the complex drivers](01_learning/01_NeoCDShdG.md) · [practice](04_practice/01_NeoCDShdG.toml) | `01_learning/01_NeoCDShdG.md` | reviewed |
| 02 | [NeoDosCpt — drivers for the actuators of a dosing system](01_learning/02_NeoDosCpt.md) · [practice](04_practice/02_NeoDosCpt.toml) | `01_learning/02_NeoDosCpt.md` | reviewed |
| 03 | [NeoEpm — where is the crankshaft, and how fast does it turn](01_learning/03_NeoEpm.md) · [practice](04_practice/03_NeoEpm.toml) | `01_learning/03_NeoEpm.md` | reviewed |
| 04 | [NeoESVlv — a valve driver that learns the switching times of its valve](01_learning/04_NeoESVlv.md) · [practice](04_practice/04_NeoESVlv.toml) | `01_learning/04_NeoESVlv.md` | reviewed |
| 05 | [NeoInjVlv — from a planned injection to an exact pulse at the injector](01_learning/05_NeoInjVlv.md) · [practice](04_practice/05_NeoInjVlv.toml) | `01_learning/05_NeoInjVlv.md` | reviewed |

### Which package do I open?

| Package | Holds | Set points from | Open it for | Not here, but in |
|---|---|---|---|---|
| `NeoInjVlv` | Injector driver | `NeoInjHyd` | Order, start and end of the injection pulses | Quantity and duration: `NeoInjSys`, `NeoInjHyd` |
| `NeoESVlv` | Driver for a solenoid valve of the high-pressure fuel supply | Pressure control of the application | Pulse and switching times of this valve | Simple actuators and sensors of the fuel supply: `NeoFlSply` |
| `NeoDosCpt` | Drivers for dosing valves and pumps | `NeoDnoxCtl` | Pulses and current measurement of these parts | Decision to dose: `NeoDnoxCtl` |
| `NeoEpm` | Crank and camshaft driver | None, it reads sensors | Position, speed, start of angle-based tasks | Content of these tasks: `NeoESC` |
| `NeoCDShdG` | Timer library | None, callers pass ready values | How an event list is executed | Timer channels: `neo_Gtm` in `Mcal` |

Two traps:

- Folders with the prefix `NeoInjVlv_` are also in `NeoInjHyd`. Those belong to the application.
- `NeoESVlv` sounds like a driver for every solenoid valve, but it serves only the fuel supply. Simple solenoid valves are driven by the device layer with a PWM signal.

### Why are these no standard drivers?

| Reason | Example |
|---|---|
| The moment is a crank angle | Injection |
| Every pulse is different | Injections with different durations |
| Several hardware parts must work together | Timer, converter and DMA in a dosing driver |
| Very short reaction to each edge | Crank signal |

## In the Reference Package
- Layer: complex-driver.
- `NeoCDShdG`: 2 module folders; 2 c, 6 h, 2 xml.
- `NeoDosCpt`: 24 module folders; 2 arxml, 23 c, 30 h, 64 xml.
- `NeoEpm`: 63 module folders; 7 arxml, 47 c, 173 h, 82 xml.
- `NeoESVlv`: 19 module folders; 15 c, 25 h, 59 xml.
- `NeoInjVlv`: 40 module folders; 4 arxml, 41 c, 125 h, 71 xml.
- Package pages: [NeoCDShdG](01_learning/01_NeoCDShdG.md), [NeoDosCpt](01_learning/02_NeoDosCpt.md), [NeoEpm](01_learning/03_NeoEpm.md), [NeoESVlv](01_learning/04_NeoESVlv.md), [NeoInjVlv](01_learning/05_NeoInjVlv.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
