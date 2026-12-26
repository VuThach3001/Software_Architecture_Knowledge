# Exhaust System

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the Exhaust System cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoDnoxCtl — Control of the SCR dosing system: operating states, dosing quantity, pressure and heating, with diagnosis and service functions.
- NeoEGSPM — Soot sensor (particulate matter): signals, model, control and diagnosis.
- NeoEGSPrepn — Prepares the NOx and oxygen signals of exhaust-gas sensors and offers them for each place in the exhaust line.
- NeoEGTaDet — Tampering detection for the exhaust system, with emission law as background.
- NeoExhMgT — Control of the exhaust temperature: desired value, control, coordination of the outputs and monitoring.
- NeoExhMod — Models temperatures, flows and composition of the exhaust gas along the exhaust line.
- NeoIndcMngt — Prepares status information for the driver inducement that emission law requires.
- NeoNSC — Shared definitions and a service function for a NOx storage catalyst.
- NeoOxiCat — Model values for an oxidation catalyst, and a service value for a diagnostic tester.
- NeoPFlt — Functions for a particulate filter: desired temperatures, soot model, diagnosis, driver information and service values.
- NeoSCRCat — Interfaces and helper functions for an SCR catalyst: NOx signals, efficiency values, service values and a diagnosis part.
- NeoSCRCtl — Diagnostic data and support functions of the SCR system.

## Map
Engines leave soot and nitrogen oxides (NOx) in the exhaust gas. The packages of this cluster know the state of the gas,
prepare the sensor signals and control the devices that clean the gas.

```mermaid
flowchart TB
  subgraph KNOW["Know the exhaust gas"]
    direction LR
    MOD["NeoExhMod<br/>model"]
    PRE["NeoEGSPrepn<br/>NOx and oxygen signals"]
    PM["NeoEGSPM<br/>soot sensor"]
  end
  subgraph DEV["Work for a device"]
    direction LR
    TMP["NeoExhMgT<br/>temperature"]
    PAR["NeoOxiCat, NeoPFlt<br/>oxidation catalyst, filter"]
    NOX["NeoNSC, NeoSCRCat, NeoDnoxCtl<br/>reduction of NOx"]
  end
  subgraph LAW["Report, and duties from emission law"]
    direction LR
    DAT["NeoSCRCtl<br/>diagnostic data"]
    IND["NeoIndcMngt<br/>inducement"]
    TAD["NeoEGTaDet<br/>tampering detection"]
  end
  KNOW --> DEV
  DEV --> LAW
  classDef app fill:#cfe8ff,color:#152f43
  classDef law fill:#e6d9ff,color:#302448
  class MOD,PRE,PM,TMP,PAR,NOX app
  class DAT,IND,TAD law
```
*Read it from top to bottom: first know the gas, then act, then report. The map shows what the packages can support. A project chooses its devices.*

The pages are maps of the packages. They do not describe strategies, conditions or limits. For the chemistry, the physics
and the public law, read [Exhaust aftertreatment](../../12_Application-Software/05_Exhaust-Aftertreatment/README.md).

## How these packages are built
The packages of this cluster have a common form. The package pages describe only what is special.

| Subject | Usual form |
|---|---|
| Folder | One folder for each component. The prefix of the name shows the package and often the group |
| `__` folders | Shared headers and descriptions of a group or of the whole package |
| Code | Usually one `.c` file for each component. It is written by hand or generated from a function model on the PC of the developer |
| Headers | Often one header. Some packages use a set: `_pub` for everybody, `_prot` for the package, `_priv` for the component, `_inf` for the list of imports, `_inl` for inline functions |
| Description | `*_neoparvar.xml`: variables, parameters, interfaces and processes |
| Configuration items | `*_confdata.xml`: what the component needs from others, such as a process in a task or a place in the memory |
| Diagnosis | `*_neospecdata.xml`: entries of the component for the fault management or for the diagnostic tester |
| Generated headers | `<component>_dat.h` with the data of the component. The build writes them to `_neogen` |
| Two times to choose | System constants select parts when the software is built. Calibration data is changed later, without a build |
| Service value | A value that a diagnostic tester reads or writes. The component offers one function for each direction |
| Schedule | A component names its processes. The project schedule in `NeoConf/NeoOsShell` puts them into tasks |
| AUTOSAR form | Components of the older kind, with messages and processes |

[Application architecture](../../12_Application-Software/01_Application-Architecture/README.md) and
[Description formats](../../04_Description-Formats/README.md) explain the general ideas.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoDnoxCtl — control of the urea dosing system](01_learning/01_NeoDnoxCtl.md) · [practice](04_practice/01_NeoDnoxCtl.toml) | `01_learning/01_NeoDnoxCtl.md` | reviewed |
| 02 | [NeoEGSPM — the soot sensor](01_learning/02_NeoEGSPM.md) · [practice](04_practice/02_NeoEGSPM.toml) | `01_learning/02_NeoEGSPM.md` | reviewed |
| 03 | [NeoEGSPrepn — from a sensor signal to a value for a place](01_learning/03_NeoEGSPrepn.md) · [practice](04_practice/03_NeoEGSPrepn.toml) | `01_learning/03_NeoEGSPrepn.md` | reviewed |
| 04 | [NeoEGTaDet — tampering detection of the exhaust system](01_learning/04_NeoEGTaDet.md) · [practice](04_practice/04_NeoEGTaDet.toml) | `01_learning/04_NeoEGTaDet.md` | reviewed |
| 05 | [NeoExhMgT — control of the exhaust temperature](01_learning/05_NeoExhMgT.md) · [practice](04_practice/05_NeoExhMgT.toml) | `01_learning/05_NeoExhMgT.md` | reviewed |
| 06 | [NeoExhMod — the model of the exhaust line](01_learning/06_NeoExhMod.md) · [practice](04_practice/06_NeoExhMod.toml) | `01_learning/06_NeoExhMod.md` | reviewed |
| 07 | [NeoIndcMngt — inducement management](01_learning/07_NeoIndcMngt.md) · [practice](04_practice/07_NeoIndcMngt.toml) | `01_learning/07_NeoIndcMngt.md` | reviewed |
| 08 | [NeoNSC — shared parts for a NOx storage catalyst](01_learning/08_NeoNSC.md) · [practice](04_practice/08_NeoNSC.toml) | `01_learning/08_NeoNSC.md` | reviewed |
| 09 | [NeoOxiCat — model values for the oxidation catalyst](01_learning/09_NeoOxiCat.md) · [practice](04_practice/09_NeoOxiCat.toml) | `01_learning/09_NeoOxiCat.md` | reviewed |
| 10 | [NeoPFlt — functions for the particulate filter](01_learning/10_NeoPFlt.md) · [practice](04_practice/10_NeoPFlt.toml) | `01_learning/10_NeoPFlt.md` | reviewed |
| 11 | [NeoSCRCat — interfaces and helpers for the SCR catalyst](01_learning/11_NeoSCRCat.md) · [practice](04_practice/11_NeoSCRCat.toml) | `01_learning/11_NeoSCRCat.md` | reviewed |
| 12 | [NeoSCRCtl — diagnostic data of the SCR system](01_learning/12_NeoSCRCtl.md) · [practice](04_practice/12_NeoSCRCtl.toml) | `01_learning/12_NeoSCRCtl.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in |
|---|---|---|---|
| `NeoDnoxCtl` | Control of the urea dosing system | State, quantity, pressure or heating of the system | Sensors and heaters: `NeoSCRDev`; drivers: `NeoDosCpt` |
| `NeoEGSPM` | Soot sensor | Messages, model and states of the soot sensor | The judgement of the filter: `NeoPFlt` |
| `NeoEGSPrepn` | Prepared NOx and oxygen signals | "Which value does a control function read?" | The sensor: `NeoHEGN`; its diagnosis: `NeoEGSDia` |
| `NeoEGTaDet` | Tampering detection | Purpose and legal background | Security mechanisms: `NeoSecServices` |
| `NeoExhMgT` | Control of the exhaust temperature | The way from a wanted temperature to the engine | The temperature itself: `NeoExhMod`, `NeoExhDvT` |
| `NeoExhMod` | Model of the exhaust line | Flow, temperature or composition at a place without a sensor | Measured values: `NeoExhDvT`, `NeoExhDvP` |
| `NeoIndcMngt` | Inducement management | Purpose and legal background | Faults: `NeoDSMBas` |
| `NeoNSC` | Shared parts for a NOx storage catalyst | Definitions and the service value | Signals: `NeoEGSPrepn`; temperature: `NeoExhMgT` |
| `NeoOxiCat` | Model values for the oxidation catalyst | Conversion model, adapter, service value | Temperature model: `NeoExhMod` |
| `NeoPFlt` | Functions for the particulate filter | Desired temperature, soot model, diagnosis | Pressure sensor: `NeoExhDvP`; heat: `NeoExhMgT` |
| `NeoSCRCat` | Interfaces and helpers for the SCR catalyst | NOx values and efficiency of the catalyst | Dosing: `NeoDnoxCtl` |
| `NeoSCRCtl` | Diagnostic data of the SCR system | A value that a scan tool shows | Control of the dosing: `NeoDnoxCtl` |

## In the Reference Package
- Layer: application.
- `NeoDnoxCtl`: 74 module folders; 1 arxml, 70 c, 23 h, 250 xml.
- `NeoEGSPM`: 25 module folders; 1 arxml, 24 c, 101 xml.
- `NeoEGSPrepn`: 12 module folders; 11 c, 1 h, 63 xml.
- `NeoEGTaDet`: 2 module folders; 1 c, 1 h, 5 xml.
- `NeoExhMgT`: 13 module folders; 8 c, 32 h, 40 xml.
- `NeoExhMod`: 16 module folders; 12 c, 28 h, 60 xml.
- `NeoIndcMngt`: 3 module folders; 2 c, 8 xml.
- `NeoNSC`: 3 module folders; 1 c, 5 h, 5 xml.
- `NeoOxiCat`: 5 module folders; 3 c, 7 h, 12 xml.
- `NeoPFlt`: 10 module folders; 6 c, 19 h, 28 xml.
- `NeoSCRCat`: 5 module folders; 4 c, 4 h, 13 xml.
- `NeoSCRCtl`: 7 module folders; 6 c, 3 h, 20 xml.
- Package pages: [NeoDnoxCtl](01_learning/01_NeoDnoxCtl.md), [NeoEGSPM](01_learning/02_NeoEGSPM.md), [NeoEGSPrepn](01_learning/03_NeoEGSPrepn.md), [NeoEGTaDet](01_learning/04_NeoEGTaDet.md), [NeoExhMgT](01_learning/05_NeoExhMgT.md), [NeoExhMod](01_learning/06_NeoExhMod.md), [NeoIndcMngt](01_learning/07_NeoIndcMngt.md), [NeoNSC](01_learning/08_NeoNSC.md), [NeoOxiCat](01_learning/09_NeoOxiCat.md), [NeoPFlt](01_learning/10_NeoPFlt.md), [NeoSCRCat](01_learning/11_NeoSCRCat.md), [NeoSCRCtl](01_learning/12_NeoSCRCtl.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
