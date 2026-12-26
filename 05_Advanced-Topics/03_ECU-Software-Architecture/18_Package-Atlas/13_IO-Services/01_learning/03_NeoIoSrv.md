---
id: atlas-io-services-n-03-neoiosrv
title: "NeoIoSrv — one name for every signal, whatever hardware is behind it"
kind: package
packages: [NeoIoSrv, NeoIoExtDev, NeoDEDia, NeoDELib, Mcal, NeoEpm, NeoDosCpt, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "1" }
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.2.1" }
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.4.2" }
  code:
    - { package: NeoIoSrv, path: "NeoIoSrv" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigDio" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoDiagPs" }
    - { package: NeoConf, path: "NeoConf/NeoIoSrv" }
    - { package: NeoConf, path: "NeoConf/NeoDosCpt" }
    - { package: configuration_output, path: "_neoout/neo_IoDiagPs_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoIoSrv — one name for every signal, whatever hardware is behind it

### Cue Column
- What does the application know about a pin?
- Where do you connect a signal to another chip?
- Where does `Mcal` end, and where does `NeoDEDia` begin?
- Which direction does a forward step have for a chip driver, and which for a complex driver?

### Notes Section

#### 1. Essence
The IO hardware abstraction hides the board. The application asks for a **signal**, such as a relay or a temperature
voltage. It does not know if the signal is a pin of the microcontroller or a stage in another chip. General topic:
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoIoSrv` gives every signal a name and finds the right driver for it. It has two families: `neo_IoSig…` modules
move values, `neo_IoDiag…` modules collect the electrical diagnosis of outputs.

##### Position
Cluster *IO Services*. The package is the hub between the device layer, the chip drivers and `Mcal`.

```mermaid
flowchart TB
  DEV["Device layer<br/>NeoDELib, device packages"]
  DIA["NeoDEDia<br/>judges faults"]
  SIG["neo_IoSig…<br/>values"]
  DG["neo_IoDiag…<br/>raw fault bits"]
  EXT["NeoIoExtDev<br/>chip drivers"]
  NUL["Empty driver<br/>in NeoIoExtDev"]
  MCAL["Mcal<br/>neo_IoMcuDio, ..."]
  DEV --> SIG
  DEV --> DIA --> DG
  SIG --> EXT
  SIG --> NUL
  SIG --> MCAL
  DG --> EXT
  EXT --> MCAL
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class DEV app
  class DIA,SIG,DG,EXT,NUL ecu
  class MCAL mcal
```
*Values take the left way, faults take the way through `NeoDEDia`. Each signal ends at exactly one driver.*

**The borders:**

| Package | Knows | Does not know |
|---|---|---|
| `Mcal` | Registers, pins, converter channels | Names of signals |
| `NeoIoSrv` | Name of a signal, its driver, its inversion, raw fault bits | If a fault is real |
| `NeoDEDia` | How to evaluate raw bits and what to report to the fault check | Which chip delivered the bits |

##### Folder tree
| Group | Module folders | Open it when you ask |
|---|---|---|
| Digital and PWM | `neo_IoSigDio`, `neo_IoSigPwm` | Which driver serves this output? |
| Analog and capture | `neo_IoSigAdc`, `neo_IoSigIcu` | Where does this voltage or edge time come from? |
| Bridges and motors | `neo_IoSigHbr`, `neo_IoSigHlfBr`, `neo_IoSigStepr`, `neo_IoSigStm` | H-bridge, half bridge, stepper motor, starter |
| Board | `neo_IoSigPwr`, `neo_IoSigRtc`, `neo_IoSigObs` | Supply voltages, clock, sensors on the board |
| Sequencer chip | One service | How does a complex driver give values to the sequencer chip? |
| Diagnosis | `neo_IoDiagPs`, `neo_IoDiagHbr`, `neo_IoDiagHlfBr`, `neo_IoDiagStepr`, `neo_IoDiagPwr` | Which raw fault does the chip report? |
| Adapters | `neo_IoSigIfAdapt`, `neo_IoDiagAdapt` | Who offers the older interface for existing code? |

##### Files by role
- **Static C**: small functions, because the work is done by tables.
- **Generators**: Java with templates, started by a manifest (`.neobam`) in each folder.
- **Parameter definition**: `*_EcucParamDef_confrules.arxml`. It says what a signal container may hold.
- **Samples**: `*_tpl` files, for example for the memory map.

##### Configuration and generated output
Most modules have a folder in `NeoConf/NeoIoSrv` with a values file. The most important entry of a signal is
**connected to**: device type, device number and pin. To move a signal to another chip, change this entry only.

| Forward step | From | Into |
|---|---|---|
| Signal to driver | Signal service | Chip driver in `NeoIoExtDev`, or a pin driver in `Mcal` |
| Signal to diagnosis | Signal service | `neo_IoDiagPs` and its relatives |
| Input of a complex driver | `NeoEpm` | A digital signal in this package |

The last row goes the other way: a complex driver creates its input signal here. A complex driver can also bring the signal
in its own values file, as `NeoDosCpt` does for analog values in `NeoConf/NeoDosCpt`. So a signal that is missing in
`NeoConf/NeoIoSrv` may come from such a driver.

Output in `_neoout`, per module: `neo_IoSig*_Cfg.*`, `neo_IoSig*_PBcfg.*` and descriptions, and the same for `neo_IoDiag*`. The signal table
and the device table are the best place to see what is connected.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Called by | `NeoDELib`, device packages, complex drivers | Set and get by signal name |
| Called by | `NeoDEDia` | Raw fault word, through `neo_IoDiagAdapt` |
| Calls | `NeoIoExtDev` | Set, get, switch off, diagnosis |
| Calls | `neo_IoMcuDio`, `neo_IoMcuAdc`, `neo_IoMcuIcu` in `Mcal` | Pins and converters |

##### Scheduling
Most services have no task. They run where the caller runs. `neo_IoSigRtc` and `neo_IoDiagPwr` have own processes in periodic
tasks. The initialisation is called from the startup list of `EcuM`, after the drivers below.

##### AUTOSAR mapping
| AUTOSAR | Here |
|---|---|
| IO hardware abstraction (IoHwAb), section 1 | `NeoIoSrv`, together with `NeoIoExtDev` |
| ECU signal, 7.2.1 | Signal container |
| Component with ports, 7.4.2 | Component descriptions are generated, but callers use direct C calls |

##### Related topics
- [IO Services](../../../11_Basic-Software/11_IO-Services/README.md): device tables, forwarding and diagnosis in detail
- [Configuration Process](../../../03_Configuration-Process/README.md): what a forward step is
- [MCAL](../../../11_Basic-Software/10_MCAL/README.md): the drivers below
- [NeoDEDia](01_NeoDEDia.md) and [NeoIoExtDev](02_NeoIoExtDev.md): the two neighbours in this cluster

#### 4. Elsewhere
Other systems describe the board in one hardware description file where a driver looks up a pin by its function name, so the name stays and the pin can change.

### Summary Section
<!-- Written by me, from memory, after practising. -->
