---
id: atlas-io-services-n-01-neodedia
title: "NeoDEDia — library functions that judge the diagnosis of a device"
kind: package
packages: [NeoDEDia, NeoIoSrv, NeoDELib, NeoDSMBas, NeoDosCpt]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.11.2" }
  code:
    - { package: NeoDEDia, path: "NeoDEDia" }
    - { package: NeoDEDia, path: "NeoDEDia/NeoDiaActr_ElecPsDiag" }
    - { package: NeoDEDia, path: "NeoDEDia/NeoDevLib_TransStage" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoDiagAdapt" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdActrVdMonLib" }
status: reviewed
---

# Cornell Notes

## Topic: NeoDEDia — library functions that judge the diagnosis of a device

### Cue Column
- Who reads the raw fault bits, who judges them and who stores the result?
- Which folder do you open for a power stage, and which one for a sensor voltage?
- Why is there no project folder for this package in `NeoConf`?

### Notes Section

#### 1. Essence
Every sensor and every output of an ECU can fail electrically: short circuit, broken wire, too much heat, voltage out
of range. The hardware reports raw bits or a raw voltage. Software must decide if this is a real fault.
General topic: [IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoDEDia` is a library for this decision. A device driver calls it with its own fault checks and with a signal name, a raw
result or a raw voltage. The library evaluates the input and reports to the fault checks. Where a test pulse helps, it asks for
one. It does not know which device it serves.

##### Position
Cluster *IO Services*. The package sits between the diagnosis services of `NeoIoSrv` and the device layer.

```mermaid
flowchart TB
  DEV["Device drivers<br/>NeoTDev, NeoFlSply, ..."]
  LIB["NeoDELib<br/>standard device parts"]
  CDD["NeoDosCpt<br/>complex driver"]
  DIA["NeoDEDia<br/>judges the bits"]
  DSM["NeoDSMBas<br/>fault checks"]
  SRV["NeoIoSrv<br/>raw bits"]
  DEV --> DIA
  LIB --> DIA
  CDD --> DIA
  DIA -->|"faulty or good"| DSM
  DIA -->|"reads, asks for test pulse"| SRV
  classDef app fill:#cfe8ff,color:#152f43
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#3a3000
  class DEV,LIB app
  class DSM srv
  class SRV,DIA ecu
  class CDD cdd
```
*The callers are above. `NeoDEDia` reads raw bits from one side and gives a judgement to the other side.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `NeoDiaActr_ElecPsDiag` | Newer diagnosis object for power stages, one kind of object for all output types | How do the raw bits of an output become a report? |
| `NeoDiaActr_ElecHBrdgDiag` | The same idea for H-bridges | How is a bridge judged? |
| `NeoDevLib_DigOutErrHndlr`, `NeoDevLib_PWMOutErrHndlr` | Older handlers, one folder per output type | How does an older hand-written driver do it? |
| `NeoDevLib_PsDiag` | Common part below the older handlers. Some complex drivers call it directly | Which code do the older handlers share? |
| `NeoDevLib_DiaCtlLine` | Diagnosis of an actuator that reports on its control line | How can an actuator with own electronics report a fault? |
| `NeoDevLib_SRC` | Signal range check of a raw voltage | Is the sensor voltage possible at all? |
| `NeoDevLib_PhysRngChk` | Range check of the physical value | Is the converted value possible? |
| `NeoDevLib_TransStage` | Smooth change between the measured and the substitute value | How is a jump between two sources of a value avoided? |
| `NeoDevLib_ActrPrt`, `NeoDevLib_PwrStgState` | Common states: actuator protection, general conditions for power-stage diagnosis | Which common state do many drivers read? |
| `__NeoDEDia` | Common headers and component description | Which header do I include? |

One more folder with the prefix `NeoDevLib_` is in `NeoTDev`. It belongs to the temperature devices.

##### Files by role
- **C code**: one or a few files per folder. There are no generators and no build action manifests in this package.
- **Headers**: `_pub.h` for callers, `_priv.h` for the folder itself, `_inf.h` for inline functions.
- **Descriptions**: one component description in XML per folder.

##### Configuration and generated output
| What | Where |
|---|---|
| Which signal, which fault checks | Parameters of the caller |
| Tuning values | Calibration data of the caller and of the library |
| Folder in `NeoConf` | None. A library has no signals of its own. Build switches are with the settings of the device layer |
| Output in `_neoout` | None of its own. Generated device files call the library |

So for a wrong setting open the **caller**, not `NeoDEDia`.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Called by | `NeoDELib` and its generated device files | The object for power stages, range checks, transitions |
| Called by | Hand-written device drivers, for example in `NeoTDev` or `NeoFlSply` | Older handlers and range checks |
| Called by | `NeoDosCpt` | Power-stage diagnosis of a complex driver |
| Calls | `neo_IoDiagAdapt` in `NeoIoSrv` | Reads the raw word, asks for a test pulse. In some older handlers the caller reads the word |
| Calls | Fault checks in `NeoDSMBas` | Reports the result and reads the debounced state |

##### Scheduling
The functions run in the task of the **caller**. Only the two folders with common states have own processes: one at
initialisation and one in a periodic task.

##### AUTOSAR mapping
No AUTOSAR module has this job. The specification of the IO hardware abstraction shows an example of failure
monitoring (7.11.2) and puts the protection strategy into the integration code. Here the work is split: `NeoIoSrv` delivers the bits, `NeoDEDia`
judges them, and the device layer reacts.

##### Related topics
- [IO Services](../../../11_Basic-Software/11_IO-Services/README.md): diagnosis bits, test pulses and the state machine of the object
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md): what happens after a fault check
- [NeoIoSrv](03_NeoIoSrv.md): where the raw bits come from
- [Device Encapsulation](../../08_Device-Encapsulation/README.md): the cluster of the main callers

#### 4. Elsewhere
A small project can check the fault bits directly in each driver, but then every driver needs its own evaluation.

### Summary Section
<!-- Written by me, from memory, after practising. -->
