---
id: atlas-io-services-n-02-neoioextdev
title: "NeoIoExtDev — drivers for the chips around the microcontroller"
kind: package
packages: [NeoIoExtDev, NeoIoSrv, Mcal, NeoCanStack, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.11.3" }
  code:
    - { package: NeoIoExtDev, path: "NeoIoExtDev" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev/neo_IoExtLib" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev/neo_IoExtNull" }
    - { package: NeoConf, path: "NeoConf/NeoIoExtDev" }
status: reviewed
---

# Cornell Notes

## Topic: NeoIoExtDev — drivers for the chips around the microcontroller

### Cue Column
- Which jobs do external chips have on an ECU board?
- Who writes the signals into the configuration of a chip driver?
- When does a driver chip need its own small program?
- What is the empty driver good for?

### Notes Section

#### 1. Essence
A microcontroller pin can switch only a very small current. Valves, relays and heaters therefore need **output stages** in
separate chips. Other chips make the supply voltages or measure on the board. The microcontroller
talks to them over a serial link. General topic:
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoIoExtDev` holds one driver per external chip. A driver sets the outputs of its chip, reads its diagnosis and
offers both in the form that `NeoIoSrv` expects. The application uses `NeoIoSrv` and needs no chip driver.

##### Position
Cluster *IO Services*, below the signal services and above the serial drivers.

```mermaid
flowchart TB
  SRV["NeoIoSrv<br/>signal and diagnosis services"]
  CDD["Complex drivers<br/>injectors, valves"]
  TRC["NeoCanStack<br/>CanTrcv"]
  subgraph EXT["NeoIoExtDev"]
    CHIP["Chip drivers"]
    SEQ["Sequencer modules"]
    NUL["Empty driver"]
  end
  MCAL["Mcal<br/>neo_Msc, Spi, timer"]
  HW["External chips"]
  SRV --> CHIP
  SRV --> SEQ
  SRV --> NUL
  CDD -->|"values"| SRV
  TRC --> CHIP
  CHIP --> MCAL
  SEQ --> MCAL
  MCAL --> HW
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef mcal fill:#ffd6d6,color:#512321
  classDef srv fill:#e6d9ff,color:#302448
  class SRV,CHIP,SEQ,NUL ecu
  class CDD cdd
  class MCAL,HW mcal
  class TRC srv
```
*Requests come through `NeoIoSrv`. A CAN transceiver is an exception, because it can be a part of a larger chip.*

##### Folder tree
The folders of the chip drivers carry the name of the chip. This page describes them by their role.

| Group | Role | Open it when you ask |
|---|---|---|
| Chip drivers | One folder per chip. A chip can hold output stages, bridges, supply voltages, a clock or a sensor | Why does this output not switch? Who makes the supply? |
| Generic output module | Extra functions for simple outputs | What if the stage has no own driver chip? |
| Sequencer modules | A common driver plus one module per kind of load, for example injectors or bridges | How does the current curve get into the chip? |
| `neo_IoExtLib` | Shared helpers, for example the timer for test pulses | Who measures the time of a test pulse? |
| `neo_IoExtNull` | Empty driver for most kinds of signals | Why does a call return `E_OK` without hardware? |

A folder does not mean that the chip is on the board. The configuration of a project decides that.

A **sequencer chip** runs its own small programs. The build translates templates into this program code, and
the common driver loads it into the chip. The microcontroller then only gives the start signal and the values.

##### Files by role
- **Static C**: the driver functions, grouped by set, diagnosis and initialisation.
- **Generators**: Java or Perl, with templates for C, headers and descriptions.
- **Descriptions**: a build action manifest (`.neobam`) and a parameter definition per module.
- **Data files**: command lists of the chips and templates for the programs of the sequencer chip.

##### Configuration and generated output
| Step | Who writes | Into |
|---|---|---|
| 1 | The driver announces its chip as a device | Signal and diagnosis services |
| 2 | The signal service forwards every signal that is connected to this chip | Configuration of the driver |
| 3 | The driver forwards what it needs from the microcontroller | Serial channel and PWM part of `Mcal` |

So a signal is typed in once, in `NeoConf/NeoIoSrv`. The folders in `NeoConf/NeoIoExtDev` hold the general settings
of the chips. A chip driver can also **reserve** a stage for a complex driver. The timer then switches this stage
directly, and the chip only delivers the diagnosis.

Output in `_neoout`: `neo_IoExt*_Cfg*`, `neo_IoExt*_PBcfg*`, descriptions, reports and the programs for the sequencer chip.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Called by | `NeoIoSrv` | Set, get, switch off, read diagnosis |
| Called by | `CanTrcv` in `NeoCanStack` | Mode of a transceiver inside the chip |
| Calls | `neo_Msc`, `Spi` in `Mcal` | Data and commands to the chip |
| Calls | Pin and timer functions in `Mcal` | Stages that are switched directly, test pulses |

##### Scheduling
| Work | Context |
|---|---|
| Set an output | Task of the caller |
| Main process of a chip driver: communication and diagnosis | Periodic task |
| Work that needs a shorter period | Faster periodic task |
| End of a test pulse | Timer interrupt of the shared library |

##### AUTOSAR mapping
AUTOSAR does not standardise a module for such a chip. The specification of the IO hardware abstraction shows a driver for an
output power stage as an example (7.11.3): it calls the PWM, DIO and SPI drivers and passes on the diagnosis. Here each chip has a
separate module with one common interface, so a project can change the chip and keep the signals.

##### Related topics
- [IO Services](../../../11_Basic-Software/11_IO-Services/README.md): chip drivers, test pulses, lost communication
- [MCAL](../../../11_Basic-Software/10_MCAL/README.md): the serial channel and the timer below
- [Other Buses](../../../11_Basic-Software/06_Other-Buses/README.md): serial links to companion chips
- [NeoIoSrv](03_NeoIoSrv.md): the normal door for the application

#### 4. Elsewhere
In a general operating system, a chip with many functions can register with several driver frameworks, which is the same idea as step 1 above.

### Summary Section
<!-- Written by me, from memory, after practising. -->
