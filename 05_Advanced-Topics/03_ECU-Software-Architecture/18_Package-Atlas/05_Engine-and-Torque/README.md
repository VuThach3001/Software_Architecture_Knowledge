# Engine and Torque

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Engine and Torque cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoCoEng — Owner of the engine state and of the operating mode, which most functions around the engine read.
- NeoEngDem — Demands of the engine itself on torque and speed, for example for a smooth stop and for special modes.
- NeoEngM — Functions around the engine mechanics, grouped by role: lubrication, crankcase and oil service.
- NeoEngStrt — Coordinates the start on engine level: start torque, start events, and a new start during a stop.
- NeoEngTmr — Total running time of the engine and the times that engine and vehicle were off.
- NeoSysCo — Observer for on-board diagnosis: collects results of monitors and prepares them for the tester.
- NeoTCE — Torque coordination of the engine: converts demands to inner torque and forms one value for the slow and one for the fast path.
- NeoTME — Torque model of the engine: conversion between torque and injection quantity in both directions.

## The common pattern
The packages of this cluster answer three questions: in which state is the engine, how much torque should it give, and
which functions follow from both? The picture shows the main values that they exchange.

```mermaid
flowchart LR
  subgraph STA["State"]
    START["NeoEngStrt<br/>start"] --> CO["NeoCoEng<br/>state and mode"]
  end
  subgraph TRQ["Torque path"]
    DEM["NeoEngDem<br/>own demands"] --> TQC["NeoTCE<br/>coordination"]
    TQC --> TQM["NeoTME<br/>torque model"]
  end
  subgraph HLP["Beside the path"]
    TMR["NeoEngTmr<br/>times"]
    MECH["NeoEngM<br/>mechanics,<br/>oil service"]
    PLAN["NeoSysCo<br/>diagnosis observer"]
  end
  START -->|"start torque"| TQC
  CO --> TQC
  CO --> TQM
  TQM --> INJ["Fuel system"]
  CO --> TMR
  CO --> MECH
  classDef app fill:#cfe8ff,color:#152f43
  class START,CO,DEM,TQC,TQM,TMR,MECH,PLAN,INJ app
```
*State and torque are two chains. `NeoCoEng` is read by nearly everybody, and the torque path ends at the fuel system.*

What the packages have in common:

| Subject | Usual form |
|---|---|
| Code | One `.c` file for each component folder. It is written by hand or generated from a graphical function model on the PC of the developer |
| Description | `*_neoparvar.xml` with variables, parameters, interfaces and processes, and XML files for configuration items and faults |
| Headers | Sorted by visibility: `_pub` for all packages, `_prot` for the own package, `_priv` for the component itself. An `_inf` header collects what the component imports |
| `__` folders | Shared headers and data, in some packages also a generator |
| Axis point folders | Axis points that several maps share |
| Configuration | System constants select parts when the software is built. Calibration data holds maps and times. Some packages also have a folder in `NeoConf` |
| Scheduling | Time-based or **engine-synchronous**: the crankshaft position starts the task, not a clock. The entries are in the schedule file of `NeoConf/NeoOsShell` |
| AUTOSAR form | Application components of the older kind, with messages and processes |

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoCoEng — engine state and operating mode for all functions](01_learning/01_NeoCoEng.md) · [practice](04_practice/01_NeoCoEng.toml) | `01_learning/01_NeoCoEng.md` | reviewed |
| 02 | [NeoEngDem — demands that come from the engine itself](01_learning/02_NeoEngDem.md) · [practice](04_practice/02_NeoEngDem.toml) | `01_learning/02_NeoEngDem.md` | reviewed |
| 03 | [NeoEngM — helpers around the engine mechanics and the oil service](01_learning/03_NeoEngM.md) · [practice](04_practice/03_NeoEngM.toml) | `01_learning/03_NeoEngM.md` | reviewed |
| 04 | [NeoEngStrt — from the start request to the running engine](01_learning/04_NeoEngStrt.md) · [practice](04_practice/04_NeoEngStrt.toml) | `01_learning/04_NeoEngStrt.md` | reviewed |
| 05 | [NeoEngTmr — how long the engine has run and how long it stood](01_learning/05_NeoEngTmr.md) · [practice](04_practice/05_NeoEngTmr.toml) | `01_learning/05_NeoEngTmr.md` | reviewed |
| 06 | [NeoSysCo — the observer for on-board diagnosis](01_learning/06_NeoSysCo.md) · [practice](04_practice/06_NeoSysCo.toml) | `01_learning/06_NeoSysCo.md` | reviewed |
| 07 | [NeoTCE — one torque for the slow path, one for the fast path](01_learning/07_NeoTCE.md) · [practice](04_practice/07_NeoTCE.toml) | `01_learning/07_NeoTCE.md` | reviewed |
| 08 | [NeoTME — the torque model between torque and fuel](01_learning/08_NeoTME.md) · [practice](04_practice/08_NeoTME.toml) | `01_learning/08_NeoTME.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoCoEng` | Engine state, operating mode | "Is the engine running?", "Which mode is active?" | Start events: `NeoEngStrt`; states of the powertrain: `NeoPwrTrn` |
| `NeoEngDem` | Demands of the engine itself | A torque or speed demand that does not come from the driver | The decision between demands: `NeoTCE`; speed control: `NeoSpdCtl` |
| `NeoEngM` | Helpers around mechanics, oil service | Lubrication, crankcase, the next oil service | Oil sensors and oil pressure: `NeoOil`; engine speed: `NeoEpm` |
| `NeoEngStrt` | Start of the engine | Start torque, "end of start" | Request to start: `NeoPwrTrn`; starter: `NeoPtDev` |
| `NeoEngTmr` | Running time and off-times | "How long did the engine stand?" | The clock of the operating system: `NeoOs` |
| `NeoSysCo` | Observer for on-board diagnosis | An overview of monitor results on the tester | Engine states: `NeoCoEng`; the fault memory: diagnostic packages |
| `NeoTCE` | Torque coordination | Torque of the slow and the fast path, overrun | Fuel quantity for a torque: `NeoTME` |
| `NeoTME` | Torque model | Torque to quantity, actual torque | The split into single injections: `NeoInjSys` |

## In the Reference Package
- Layer: application.
- `NeoCoEng`: 24 module folders; 1 arxml, 34 c, 57 h, 80 xml.
- `NeoEngDem`: 8 module folders; 6 c, 9 h, 27 xml.
- `NeoEngM`: 15 module folders; 10 c, 16 h, 44 xml.
- `NeoEngStrt`: 14 module folders; 12 c, 2 h, 45 xml.
- `NeoEngTmr`: 9 module folders; 3 arxml, 7 c, 4 h, 33 xml.
- `NeoSysCo`: 13 module folders; 1 arxml, 10 c, 9 h, 25 xml.
- `NeoTCE`: 6 module folders; 5 c, 17 xml.
- `NeoTME`: 29 module folders; 20 c, 25 h, 54 xml.
- Package pages: [NeoCoEng](01_learning/01_NeoCoEng.md), [NeoEngDem](01_learning/02_NeoEngDem.md), [NeoEngM](01_learning/03_NeoEngM.md), [NeoEngStrt](01_learning/04_NeoEngStrt.md), [NeoEngTmr](01_learning/05_NeoEngTmr.md), [NeoSysCo](01_learning/06_NeoSysCo.md), [NeoTCE](01_learning/07_NeoTCE.md), [NeoTME](01_learning/08_NeoTME.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
