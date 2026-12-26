---
id: atlas-communication-stack-n-08-neofrstack
title: "NeoFrStack — the FlexRay bus modules"
kind: package
packages: [NeoFrStack, NeoComServices, NeoComPtc, NeoComVeh, NeoOs, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FlexRayInterface, section: "7.1, 7.6" }
    - { release: R19-11, document: SWS_FlexRayDriver, section: "7.1" }
    - { release: R19-11, document: SWS_FlexRayStateManager, section: "7.2, 7.3" }
  code:
    - { package: NeoFrStack, path: "NeoFrStack" }
    - { package: NeoFrStack, path: "NeoFrStack/Fr/neo_Fr.c" }
    - { package: NeoFrStack, path: "NeoFrStack/FrIf" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: NeoConf, path: "NeoConf/NeoFrStack/FrTrcv" }
    - { package: configuration_output, path: "_neoout/FrIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_auto_fr.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoFrStack — the FlexRay bus modules

### Cue Column
- Which module knows the time slots of the bus?
- Who starts the job list: this package or another one?
- Which three FlexRay parts are *not* in this package?
- Where do the values of `FrIf` come from?

### Notes Section

#### 1. Essence
FlexRay sends frames at fixed times in a repeating cycle. Software must fill and read the buffers in step with the bus. The
FlexRay interface does this with a *job list*: a table that says at which time which frame is handled. General topics:
[FlexRay](../../../../../03_Interfaces-and-Protocols/05_Automotive/04_FlexRay/README.md) and
[Communication Stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoFrStack` holds everything that is specific to the bus type FlexRay and works on single frames. It has the same five roles
as `NeoCanStack`: driver, interface, state manager, network management and transceiver.

##### Position
Cluster *Communication Stack*. The driver belongs to the microcontroller layer, `FrIf` and `FrTrcv` to the ECU abstraction,
`FrSM` and `FrNm` to the services.

```mermaid
flowchart TB
  UP["NeoComServices<br/>PduR, ComM, Nm"]
  TP["NeoComPtc<br/>FrArTp, Xcp"]
  CO["NeoComScl_Coor<br/>starts the job tasks"]
  SM["FrSM"]
  NM["FrNm"]
  IF["FrIf<br/>job list"]
  DR["Fr<br/>controller driver"]
  TR["FrTrcv"]
  UP --- IF
  TP --- IF
  UP --> SM --> IF
  UP --> NM --- IF
  DR -->|"timer interrupt"| CO
  CO -->|"tasks"| IF
  IF --- DR
  IF --> TR
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#3a3000
  class UP,TP,SM,NM srv
  class IF,TR ecu
  class DR mcal
  class CO cdd
```
*The bus itself is the clock: its timer interrupt starts the tasks in which `FrIf` works.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `Fr` | Driver: buffers, timer, start of the controller | Is the controller synchronised? |
| `FrIf` | Job list, PDUs in frames, calls to the upper layers | In which job is this frame handled? |
| `FrSM` | Starts and stops the cluster | Why is there no communication? |
| `FrNm` | Network management on FlexRay | Who keeps the bus awake? |
| `FrTrcv` | Mode of the transceiver | Which mode does the transceiver have? |

`FrIf` has many generator files for the job list. The list is calculated during the build, and at run time the module only
follows the table.

##### Files by role
- **Static C**: few files in `Fr`, `FrIf`, `FrSM` and `FrTrcv`; `FrNm` has one file per service.
- **Generators**: `Fr` uses Java with FreeMarker templates in a subfolder. The other modules use Xpand (`.xpt`, `.ext`, `.chk`).
- **Samples to complete**: `*.h_tpl` for time base, exclusive areas and device access, and `*.c_tpl` for application
  callbacks.
- **Descriptions**: one `.neobam` manifest and one parameter definition per module.

##### Configuration and generated output
| Values | Where |
|---|---|
| Pins and mode of the transceiver | `NeoConf/NeoFrStack/FrTrcv`, the only module folder there |
| Switches and values of all five modules | `NeoComVeh/NeoComScl_NetMtrx` |
| Frames, slots and PDUs | derived from the network database by `neo_Nds` |
| PDUs for diagnosis and XCP | values files in `NeoComPtc` |

| Generated in `_neoout` | Content |
|---|---|
| `FrIf_PBcfg.c` | Job list, frames, PDUs and callbacks |
| `Fr_PbCfg.c`, `Fr_Cfg.h` | Buffers and bus timing for the driver |
| `FrSM_PBCfg.c`, `FrNm_PBcfg.c`, `FrTrcv_Cfg.*` | Tables of the other modules |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Up, data | `PduR`, `FrArTp`, `Xcp` | Receive indication, trigger transmit, confirmation |
| Up, control | `ComM`, `Nm`, `BswM` | Requested mode in, state out |
| Sideways | `NeoComScl_Coor` | Is told about each timer interrupt and activates the job tasks |

*Trigger transmit* means: the upper layer first announces a PDU, and `FrIf` fetches the bytes shortly before the slot.

##### Scheduling
All FlexRay work stays on one core. Job tasks run once per bus cycle, each at a fixed point of the cycle. They share the
work like this:

| Work | Why at its own point of the cycle |
|---|---|
| Reception | Right after the slots of the received frames |
| Transport | Between reception and sending |
| Sending, then `FrNm`, `FrSM` and the main function of `FrIf` | Before the slots of the own frames |

##### AUTOSAR mapping
| AUTOSAR module | In the package |
|---|---|
| Fr, FrIf, FrSM, FrNm, FrTrcv | folders with the same names |
| FrArTp | not here: `NeoComPtc/FrArTp` |
| Synchronisation of OS schedule tables | not here: `NeoOs/neo_FrOsSync` |
| Start of the job tasks | not here: `NeoComVeh/NeoComScl_Coor` |

##### Related topics
- [Other Buses](../../../11_Basic-Software/06_Other-Buses/README.md): FlexRay stack, synchronisation with the OS
- [Transport and Measurement Protocols](../../../11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md)
- [OS and Scheduling](../../../09_OS-and-Scheduling/README.md)

#### 4. Elsewhere
Time-Sensitive Networking on Ethernet solves a similar task. There a list of gate times decides when each queue may send
(IEEE 802.1Q). Network cards and switches can run this list in hardware, so the software needs no job for each frame.

### Summary Section
<!-- Written by me, from memory, after practising. -->
