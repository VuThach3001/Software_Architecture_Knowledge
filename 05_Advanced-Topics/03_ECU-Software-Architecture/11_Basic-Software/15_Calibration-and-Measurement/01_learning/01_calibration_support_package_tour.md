---
id: ecu-bsw-calibration-and-measurement-n-01-calibration-support-package-tour
title: Calibration support package tour
kind: concept
packages: [NeoCalSup, NeoConf, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_XCP, section: "1" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.1.2, 4.2.9.3.4, 4.9" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup" }
    - { package: NeoConf, path: "NeoConf/NeoCalSup" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme.h" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Distab/neo_Distab.h" }
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: draft
---

# Cornell Notes

## Topic: Calibration support package tour

### Cue Column
- Which four jobs does the package do for a calibration engineer?
- Which module owns the overlay RAM, and which one uses it?
- Where does the generic code end and the project configuration begin?
- Why is there no XCP code in this package?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Measure<br/>What is the value now?"] --> C["Calibrate<br/>Change a constant"]
  C --> B["Bypass<br/>Replace a calculation"]
  W["Wake-up<br/>Work with the engine off"] --> M
  W --> C
  classDef drv fill:#fff3b0,color:#4a4010
  class M,C,B,W drv
```
*Four jobs of calibration support. Each one answers a different wish of the engineer.*

An engineer at the test bench wants to see a value, change a constant and try a new idea, all
without a new build. AUTOSAR covers the way in: the XCP module defines access for a tool to
measure, stimulate and calibrate. It does not define what happens behind that access. The RTE
specification says it openly: redirecting a flash address to RAM depends on the hardware, and the
bypass itself belongs to a complex driver or to integration code.

This topic is about that second half. The general half is in [Measurement and
Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md).

> [!NOTE]
> Access protection exists and is a subject of its own. These notes do not cover it.

#### 2. In the Reference Package

```mermaid
flowchart TB
  X["XCP module<br/>in NeoComPtc"] --> D["neo_Dme<br/>software redirection"]
  P["Emulation probe<br/>driver"] --> R["Overlay hardware"]
  D --> R
  E["neo_Eec<br/>owner of the overlay RAM"] --> D
  T["neo_Distab<br/>measurement tables"] --> P
  S["neo_Svbb<br/>bypass"] --> T
  S --> X
  U["neo_CalWup<br/>wake-up mode"] --> X
  U --> P
  classDef svc fill:#e6d9ff,color:#302448
  classDef drv fill:#fff3b0,color:#4a4010
  classDef mcal fill:#ffd6d6,color:#512321
  class X svc
  class D,P,E,T,S,U drv
  class R mcal
```
*Who uses whom in the generic code. The XCP module lives in another package. It is one client of the redirection.*

`NeoCalSup` holds 383 files: 134 C files, 59 headers, 94 Java files, 44 templates, 30 AUTOSAR XML
files and 22 others. They sit in eleven module folders plus one small folder with package data.

| Module | Job | C files | Java files | Note |
|---|---|---:|---:|---|
| `neo_Dme` | dynamic memory emulation: serves write requests, redirects flash blocks | 31 | 14 | 03, 04 |
| `neo_Eec` | prepares, checks and shares the overlay RAM | 19 | 6 | 04 |
| probe driver | handles an emulation probe on the debug interface | 17 | 20 | 03 |
| `neo_Distab` | copies measured values into tables for the probe | 5 | 8 | 03 |
| `neo_Svbb` | bypass, common part | 16 | 27 | 05, 06 |
| `neo_Svbb`, four add-on folders | bypass over the probe, over XCP, inside the ECU, and by a hook tool | 35 | 0 | 05, 06 |
| `neo_BypAdapt` | maps names of an older bypass interface to the new ones | 0 | 11 | 06 |
| `neo_CalWup` | calibration wake-up | 11 | 8 | 07 |

The C column adds up to 134 and the Java column to 94, so the table is complete.

##### Three places for one module

| Place | Content | Example |
|---|---|---|
| `NeoCalSup/<module>` | generic C code, generator (Java and templates), parameter definition | `neo_Dme/neo_Dme_Write.c` |
| `NeoConf/NeoCalSup/<module>` | values of this project | 7 folders |
| `_neoout` | generated headers, C files and reports | 48 files of these modules |

Only seven of the eleven modules have a configuration folder. The four bypass add-ons are missing:
the configuration of `neo_Svbb` covers them too.

The package delivers code for many variants: several chip families, several access paths and several
kinds of bypass. The configuration selects a part of it, and preprocessor switches remove the rest. So
a function in `NeoCalSup` is no proof that it runs. Always read the generated files next to the
generic code. Which variants a real project selects is project data and not part of these notes.

##### Two paths, one goal

The XCP module and the emulation probe are two separate paths to the same overlay hardware.

- **XCP**: the tool sends commands over a network. ECU software executes them.
- **Probe**: extra hardware on the debug interface writes the memory. ECU software only cooperates.

This split explains the module list. `neo_Dme` exists for the first path, the probe driver and
`neo_Distab` for the second. The bypass has an add-on for each path.

The calibration code is part of the normal schedule. For example, each of the six cores has a small
`neo_Dme` process in a 10 ms task. Note 03 shows what it is for.

#### 3. Worked Example

One invented parameter goes through all notes of this topic. It limits the torque of a demo engine.

| Property | Invented value |
|---|---|
| Name | `Demo_trqLim_MAP` |
| Input x | engine speed, 4 points |
| Input y | coolant temperature, 3 points |
| Output | torque limit in Nm |
| Operating point | 2,500 rpm and 65 °C |
| Goal | raise the cell at 3,000 rpm and 40 °C from 220 to 240 Nm |

The path through the package:

1. Note 02: the map lies in flash. The application reads 195 Nm at the operating point.
2. Note 03: a client asks `neo_Dme` to write one cell. That is a request for two bytes.
3. Note 04: a block moves to overlay RAM. The application now reads 200 Nm, with the same code.
4. Note 05: a prototype replaces the result with 188 Nm in the same cycle.
5. Note 06: a hook does something similar, but one cycle later.
6. Note 07: the engine is off, and the engineer goes on working.

Steps 1 to 3 change **data**. Steps 4 and 5 change **behaviour**. This is the border between
calibration and bypass.

#### 4. Elsewhere

A small ECU often gets by with an XCP module and a fixed RAM copy of all parameters. That needs no
overlay driver, no probe and no special wake-up. The price is RAM for every parameter, changed or
not. Large powertrain controllers have too many parameters for this, so they pay with software
complexity instead.

**Related**

- [Measurement and Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md): the AUTOSAR view.
- [Transport and measurement protocols](../../05_Transport-and-Measurement-Protocols/README.md): the XCP module of the package.
- [Post-build](../../../07_Post-Build/README.md): the A2L file and the preparation for a hook tool.
- [Parameters, curves and maps](02_parameters_curves_maps.md): where the example starts.
- [Infrastructure packages](../../../18_Package-Atlas/12_Infrastructure/README.md): the package in the atlas.

### Summary Section

<!-- Written by me, from memory, after practising. -->
