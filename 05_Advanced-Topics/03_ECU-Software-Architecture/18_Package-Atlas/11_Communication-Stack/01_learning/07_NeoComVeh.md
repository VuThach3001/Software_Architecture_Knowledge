---
id: atlas-communication-stack-n-07-neocomveh
title: "NeoComVeh — the vehicle layer and the network database"
kind: package
packages: [NeoComVeh, NeoComServices, NeoComCo, NeoCanStack, NeoFrStack, NeoLinStack, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.2" }
    - { release: R19-11, document: SWS_PDURouter, section: "7.7" }
  code:
    - { package: NeoComVeh, path: "NeoComVeh" }
    - { package: NeoComVeh, path: "NeoComVeh/neo_Nds/neo_Nds.neobam" }
    - { package: NeoComVeh, path: "NeoComVeh/neo_NeoComScl/neo_NeoComScl.neobam" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComVehPduRAcs_Gatewy" }
    - { package: NeoConf, path: "NeoConf/NeoComVeh/NeoComScl_NetMtrx" }
    - { package: configuration_output, path: "_neoout/NeoComScl_Appl_SubSystemProc.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoComVeh — the vehicle layer and the network database

### Cue Column
- Which two different jobs does this package have?
- Which generator writes for Com, PduR and CanIf, and which writes the conversion code?
- What is the difference between the `NeoComScl_*` and the `NeoComCIL_*` folders?
- Why must you look here for the configuration of `CanSM` or `FrIf`?

### Notes Section

#### 1. Essence
Com delivers raw numbers. An application needs values in its own units, with a status, and only for the messages that exist in
this vehicle. In the AUTOSAR picture the RTE and software components do this. Many engine projects have a vehicle layer
instead. General topic: [Communication Stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoComVeh` is the part of communication that **knows the vehicle**. It has two jobs:

1. **At build time** it stores the network database and derives most of the configuration of the communication stack from it.
2. **At run time** it copies, converts and checks signals between Com and the application.

A change of the network matrix starts here. The packages `NeoComServices`, `NeoCanStack`, `NeoFrStack` and `NeoLinStack`
only receive the result.

##### Position
Cluster *Communication Stack*, between Com and the application.

```mermaid
flowchart TB
  DB["NeoComScl_NetMtrx<br/>network data"]
  NDS["neo_Nds<br/>forwarders"]
  SCL["neo_NeoComScl<br/>code generator"]
  BSW["Values for Com, PduR,<br/>CanIf, FrIf, LinIf"]
  SIG["Signal layer<br/>NeoComScl_*"]
  CIL["Interface layer<br/>NeoComCIL_*"]
  COM["Com"]
  APP["Application"]
  DB --> NDS --> BSW --> COM
  DB --> SCL --> SIG
  SCL -->|"callouts, time-outs"| BSW
  COM --- SIG
  SIG --- CIL
  SIG --- APP
  CIL --- APP
  classDef cfg fill:#e0e0e0,color:#222222
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class DB,NDS,SCL,BSW cfg
  class SIG,CIL cdd
  class COM srv
  class APP app
```
*Grey is build time, yellow is run time. One database feeds two tools, and both write for the same model.*

##### Folder tree
| Folder or group | Role |
|---|---|
| `NeoComScl_NetMtrx` | The data: one main file per bus, the signal mapping, overrides, and general values for the stacks |
| `neo_Nds` | Tool one: defines the database and derives values for the AUTOSAR modules |
| `neo_NeoComScl` | Tool two: generates the signal layer and small libraries for conversion, counters and checksums |
| `NeoComScl_Appl`, `NeoComScl_Coor` | Process shells of the signal layer; coordination with the FlexRay clock |
| `NeoComScl_IfFct` | Generator for functions that turn one signal into a value with a status |
| `NeoComScl_MonBusErr`, `NeoComScl_MonPduErr`, `NeoComScl_MonRprt` | Monitoring per bus and per PDU, and the report to fault management |
| `NeoComScl_Lib`, `NeoComScl_Misc` | Shared generator functions and parameter definitions; a small hand-written receive part |
| `NeoComCIL_Adapt`, `NeoComCIL_Lib` | Hand-written adaptation of single values; library for signal status |
| `NeoComCIL_Diag` | Switches PDUs on and off, collects their state |
| Other `NeoComCIL_*` folders | One small vehicle function each, for example collecting identification data of other control units |
| `NeoComVehPduRAcs_Gatewy` | Complex router: routes that need more than PduR offers |
| `__NeoComVeh`, `__NeoComCIL` | Package headers and the process order |

##### Files by role
- **Little static C**: few files, mostly in the `NeoComCIL_*` folders, `NeoComScl_Appl` and the libraries.
- **Many templates**: most run-time code is generated. If a function is not in the folder, look in `_neoout`.
- **Data as ARXML**: the network data uses the ECU configuration format, but with parameters of the tool `neo_Nds`. A
  network signal there is not yet a `ComSignal`.
- **Manifests**: `.neobam` files for the two tools and for each generating module.

##### Configuration and generated output
`NeoComScl_NetMtrx` in the package holds the data. A folder with the same name in `NeoConf/NeoComVeh` holds the headers that
map the exclusive areas of **all** bus modules to locks, not only those of this package.

| Generated in `_neoout` | Content |
|---|---|
| `NeoComScl_NetMtrx_RxSignalCopy.c` | Copies raw values out of Com |
| `NeoComScl_NetMtrx_Scl_Rx.c`, `…_Scl_Tx.c`, and one file per PDU | Conversions |
| `NeoComScl_Appl_SubSystemProc.c` | Processes that call copies and conversions |
| `neocomscl_coor_auto*.c` | Coordinator |
| `neocomscl_monpduerr_auto_*.c`, `neocomscl_monrprt_auto*.c` | Monitoring and reports |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Down | `Com` | Read and write signals; callouts and time-out notifications |
| Down | `PduR` | The complex router and the coordinator are complex drivers above it |
| Up | Application | Global messages with physical values and their status |
| Sideways | `BswM` | Its action lists call functions of `NeoComCIL_Diag` to start and stop sending |
| Sideways | `NeoDSMBas` | Results of the monitoring |

##### Scheduling
The signal layer has one process per bus, direction and raster. A process runs in a task of its bus, so it reads the
signals soon after Com has unpacked them. The `NeoComCIL_*` processes run in rasters from fast to slow, as the data needs
it. `NeoComScl_Coor` has parts in several of these tasks.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Complex driver above PduR (SWS_PDURouter 7.7) | `NeoComVehPduRAcs_Gatewy`, `NeoComScl_Coor` |
| Data scaling of the RTE | generated conversions |
| System description | the tool's own database, not an AUTOSAR system extract |

End-to-end protection is not here: it is in `NeoE2EServices`.

##### Related topics
- [Com Services](../../../11_Basic-Software/04_Com-Services/README.md): network matrix to configuration, vehicle layers
- [Configuration Process](../../../03_Configuration-Process/README.md): forwarders
- [Protected Communication](../../../11_Basic-Software/07_Protected-Communication/README.md)
- [End-to-End Flows](../../../13_End-to-End-Flows/README.md)

#### 4. Elsewhere
Open tools do a part of the build-time job for simple networks: `cantools` reads a DBC file and writes C code that packs and
scales signals. Its output is this code, not the configuration of a router or a bus driver.

### Summary Section
<!-- Written by me, from memory, after practising. -->
