---
id: atlas-communication-stack-n-10-neosentstack
title: "NeoSentStack — receiving digital sensors with SENT"
kind: package
packages: [NeoSentStack, NeoDELib, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5, 7.1, 7.5" }
  code:
    - { package: NeoSentStack, path: "NeoSentStack" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentDrv/neo_SentDrv_Isr.c" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentIf/neo_SentIf_GetChData.c" }
    - { package: NeoSentStack, path: "NeoSentStack/neo_SentAdapt" }
    - { package: NeoConf, path: "NeoConf/NeoSentStack" }
    - { package: configuration_output, path: "_neoout/neo_SentDrv_report.txt" }
    - { package: configuration_output, path: "_neoout/neo_SentIf_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: NeoSentStack — receiving digital sensors with SENT

### Cue Column
- Why is SENT in this cluster, although it is not a network?
- Which module reads registers, and which one does a sensor function call?
- Where do you see all configured sensors at a glance?
- What is the job of a module that consists of one header?

### Notes Section

#### 1. Essence
SENT (Single Edge Nibble Transmission, SAE J2716) connects **one sensor to one input**. The sensor sends its value as a series
of pulses, and the length of a pulse stands for four bits. There is no address and no answer. AUTOSAR R19-11 has no SENT
module, so a project adds it as a complex driver. General topics:
[SENT](../../../../../03_Interfaces-and-Protocols/05_Automotive/05_SENT/README.md) and
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSentStack` receives the messages of digital sensors and offers their values to the device functions. It is in the
communication cluster because SENT is a protocol. But it does **not** belong to the PDU world: there is no PduR, no Com, no
ComM and no network management. Its users are sensor functions, not signals of a network matrix.

##### Position
Cluster *Communication Stack*. In function it is an input path, like an analog input: hardware, driver, interface, sensor
function.

```mermaid
flowchart TB
  S(["Digital sensor"]) --> HW["SENT receiver<br/>in the chip"]
  HW --> D["neo_SentDrv<br/>driver, interrupts"]
  D --> I["neo_SentIf<br/>interface, status"]
  I --> L["NeoDELib<br/>sensor readers"]
  A["neo_SentAdapt<br/>older names"] --- I
  L -.->|"includes"| A
  L --> F["Device functions"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  classDef hw fill:#e0e0e0,color:#222222
  class S,HW hw
  class D mcal
  class I,A cdd
  class L,F app
```
*A value goes straight from the driver to the sensor function. No module of the bus stacks takes part.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `neo_SentDrv` | Registers, interrupts, raw messages. A second receiver variant uses a timer unit instead of the SENT hardware | How is a message received? |
| `neo_SentIf` | Functions for the user: channel values, slow messages, status, counters | How do I read my sensor? |
| `neo_SentAdapt` | One header that maps older function names to the present ones | Why does old code call another name? |
| `__NeoSentStack` | Package level: metadata only | – |

SENT sends two kinds of data. *Fast* data is the measured value in every message. *Slow* data is spread over many messages and
carries, for example, the identification of the sensor. `neo_SentIf` has separate functions for both.

##### Files by role
- **Static C**: driver and interface, mostly one file per function.
- **Generators**: Xpand templates (`.xpt`) with rules (`.chk`) and workflows (`.mwe`).
- **Manifests**: here they are ARXML files (`*_NEOBAM.arxml`), not `.neobam` files as in the bus packages.
- **Descriptions**: port interfaces for the RTE in `neo_SentIf`, and a metadata file (`*_MetaInfo.yaml`) per module.
- **Samples to complete**: `*.h_tpl` for device settings and exclusive areas.

##### Configuration and generated output
All project values are in `NeoConf/NeoSentStack`. This is simpler than for the bus packages, because no network database is
involved.

| Folder | Content |
|---|---|
| `neo_SentIf` | Values file with all sensors, their pins and callbacks; two headers and a C file of the project |
| `neo_SentDrv` | A header for the driver |

One values file serves both modules. The driver takes its sensor data from the configuration of the interface.

| Generated in `_neoout` | Content |
|---|---|
| `neo_SentDrv_PBcfg.c`, `neo_SentIf_PBcfg.c` | Sensors, channels, callbacks |
| `neo_SentDrv_report.txt` | Readable list of all sensors and settings. **Start here** |
| `neo_SentIf_SWCD.arxml` | Description of the ports for the RTE |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | SENT receiver | Interrupt for a new message or an error |
| Out | `NeoDELib` | Callback per channel; the reader then calls `neo_SentIf_GetChData` |
| Out | Any function | Stored value on request, also through ports of the RTE |

##### Scheduling
| Work | Context |
|---|---|
| Reception and callbacks | SENT interrupts, core 3 |
| Sorting of slow messages | 1 ms task, core 1 |
| Update of the channel status | 2 ms task, core 2 |

A callback runs inside the interrupt, so it must be short.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Complex driver near the MCAL (guideline, 7.5) | `neo_SentDrv` |
| Complex driver with an RTE interface (guideline, 7.1) | `neo_SentIf` |
| Standard module for SENT | none in R19-11 |

##### Related topics
- [Other Buses](../../../11_Basic-Software/06_Other-Buses/README.md): SENT stack
- [Complex Drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md)
- [Application Software](../../../12_Application-Software/README.md): device functions

#### 4. Elsewhere
A small project can decode SENT with one timer channel in capture mode: measure the time between falling edges, divide by the
tick length and check the CRC. This costs an interrupt per edge, which a hardware receiver avoids.

### Summary Section
<!-- Written by me, from memory, after practising. -->
