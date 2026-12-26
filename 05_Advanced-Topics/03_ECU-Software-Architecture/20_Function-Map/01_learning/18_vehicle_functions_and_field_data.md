---
id: ecu-function-map-n-18-vehicle-functions-and-field-data
title: "Function map: vehicle functions and field data"
kind: concept
packages: [NeoVehDev, NeoVehC, NeoVehM, NeoFieDataMngt]
sources:
  code:
    - { package: NeoVehDev, path: "NeoVehDev" }
    - { package: NeoVehC, path: "NeoVehC" }
    - { package: NeoVehM, path: "NeoVehM" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: vehicle functions and field data

### Cue Column
- Which component provides the vehicle speed for the whole software?
- Where is the total distance formed, and who reads it?
- Which package coordinates special vehicle modes?
- Which components take a measurement job from the request to the result?
- What is the difference between the job framework and the basic statistics?

### Notes Section

#### 1. Essence
The engine control unit also needs to know the vehicle around the engine: how fast it moves, how far it has driven, and
which mode it is in. Most of these values arrive over the vehicle network. A few components receive them, check them and
offer one clean value to all other functions.

The area has two halves:

- **Vehicle functions.** Speed, acceleration, distance, desired wheel torque and special modes, for example for the
  production of the vehicle.
- **Field data.** Statistics and measurements about how the product is used. They help engineers to design the next
  product for real use and not for assumed use. One part keeps a fixed set of statistics. The other part is a small
  framework that runs **measurement jobs**: lists of instructions that say what to sample, calculate and send.

The two halves meet at simple values. The statistics, for example, read the speed and the total distance.

```mermaid
flowchart LR
    NET["Vehicle network<br/>signals"] --> DEV["Speed and<br/>acceleration"]
    NET --> MOT["Wheel torque,<br/>load, modes"]
    DEV --> DIST["Distance and<br/>run-in"]
    DEV --> USE["Engine, oil and<br/>exhaust functions"]
    DIST --> USE
    DEV --> STAT["Basic<br/>statistics"]
    DIST --> STAT
    REQ["Job request"] --> COM["Field data<br/>communication"]
    COM --> JOB["Job management<br/>and execution"]
    SMP["Data sampling"] --> JOB
    JOB -->|"results"| COM
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef dev fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    classDef ext fill:#e0e0e0,stroke:#777777,color:#222222
    class MOT,DIST,USE,STAT,COM,JOB,SMP app
    class DEV dev
    class NET,REQ ext
```
*Top: vehicle signals become shared values. Bottom: the job framework of the field data works on its own.*

#### 2. In the Reference Package
The tables list every component with code. A component in the software does not mean that a project uses it.

##### NeoVehDev: vehicle devices
These components receive vehicle signals and provide them in one fixed form.

| Component | What it does | Works with |
|---|---|---|
| `NeoVehV_VD` | Provides vehicle speed and an acceleration value for the whole software | from `NeoComScl_NetMtrx`, to `NeoGlbDa_LSum`, to `NeoVehFDE_RecBasc` |
| `NeoLAS_VD` | Receives the longitudinal acceleration and checks the signal | from `NeoComScl_NetMtrx`, to `NeoLAS_Adapt` |
| `NeoLAS_Adapt` | Provides the longitudinal acceleration and can correct it by a learned sensor offset | from `NeoLAS_VD`, to `NeoOilPCtl_PreCtrl` |
| `NeoTAS_VD` | Receives the transverse acceleration and checks the signal | from `NeoComScl_NetMtrx`, to `NeoTAS_Adapt` |
| `NeoTAS_Adapt` | Provides the transverse acceleration and can correct it by a learned sensor offset | from `NeoTAS_VD`, to `NeoOilP_VD`, to `NeoLub_PtnClg` |
| `NeoDrvPrg_Coorr` | Passes on the request of the vehicle to prepare the engine for strong acceleration | from `NeoComScl_NetMtrx` |

`__NeoAPP` and `__NeoBrkPedlEvln` hold shared headers for the pedal signals only.

##### NeoVehC: vehicle data
These components provide central values that exist only once in the vehicle.

| Component | What it does | Works with |
|---|---|---|
| `NeoGlbDa_LSum` | Sums up the total distance from the vehicle speed | from `NeoVehV_VD`, to `NeoEngDa_LRunIn`, to `NeoVehFDE_RecBasc` |
| `NeoEngDa_LRunIn` | Provides the run-in distance and the run-in state of the engine | from `NeoGlbDa_LSum`, to `NeoOilPCtl_VD`, to `NeoLub_PtnClg` |
| `NeoGlbDa_ActrActvn` | Provides a common vehicle state for the activation of actuators | from `NeoCoEng_StEng`, from `NeoComScl_NetMtrx` |
| `NeoPIDA6_OdoCalc` | Calculates the distance values for a standard diagnostic service | from `NeoComScl_NetMtrx`, from `NeoVehV_VD`, from `NeoGlbDa_LSum` |
| `NeoPID51_FuTyp` | Provides the fuel type for a standard diagnostic service | – |
| `NeoDsplCtl_SvsCoorr` | Forms the display request for the service lamp | from `NeoSVSLmp_DD` |

`__NeoDsplCtl` and `__NeoGlbDa` hold shared headers only.

##### NeoVehM: vehicle motion and modes
Two components belong to motion, two to the modes of the vehicle.

| Component | What it does | Works with |
|---|---|---|
| `NeoCoVMD_TrqDesCoord` | Provides the desired drive torque at the wheels | from `NeoComScl_NetMtrx` |
| `NeoVMD_CalcTrqRat` | Provides the relative load value of the combustion engine | from `NeoComScl_NetMtrx` |
| `NeoCoVeh_ModeCoord` | Coordinates special vehicle modes such as production and transport | from and to `NeoComScl_NetMtrx`, from `NeoPT_SetData` |
| `NeoCoVeh_CustExtn` | Manages additional vehicle settings that a diagnostic tester can read and write | from `NeoVehV_VD`, to `NeoBasSvrAppl_Ifc` |

`__NeoCoVeh` and `__NeoVMD` hold shared headers only.

##### NeoFieDataMngt: communication of the field data
This group receives requests and sends results. It also keeps the time and the state of the framework.

| Component | What it does | Works with |
|---|---|---|
| `NeoFieDataCom_PtcolLyr` | Decodes received requests and sends responses, results, events and triggers | from `NeoFieDataCom_DataHndlg`, from `NeoFieDataCom_EveNotif`, to `NeoFieDataCom_CmdHndlg` |
| `NeoFieDataCom_CmdHndlg` | Checks received job commands and passes them to the job management | from `NeoFieDataCom_PtcolLyr`, to `NeoFieDataAcqn_CfgMgr` |
| `NeoFieDataCom_DataHndlg` | Stores results in queues by priority until they are sent | from `NeoFieDataAcqn_CmdHndlg`, to `NeoFieDataCom_PtcolLyr` |
| `NeoFieDataCom_EveNotif` | Collects events of the framework and keeps them for sending | to `NeoFieDataCom_PtcolLyr` |
| `NeoFieDataCom_TrigHndlg` | Exchanges triggers between running jobs and the communication | from `NeoFieDataAcqn_CmdHndlg`, to `NeoFieDataCom_PtcolLyr` |
| `NeoFieDataCom_StMgr` | Coordinates start, operation and stop of the whole framework | from `NeoFieDataAcqn_MemMgr`, from `NeoFieDataCom_DataHndlg` |
| `NeoFieDataCom_TimeBasMgr` | Provides time stamps and timers for the framework | to `NeoFieDataSample_Mem`, to `NeoFieDataAcqn_Sdl` |

##### NeoFieDataMngt: jobs and sampling
This group manages the jobs, runs them and reads the data that a job asks for.

| Component | What it does | Works with |
|---|---|---|
| `NeoFieDataAcqn_CfgMgr` | Adds, lists, estimates and removes measurement jobs | from `NeoFieDataCom_CmdHndlg`, to `NeoFieDataAcqn_MemMgr`, to `NeoFieDataAcqn_Sdl` |
| `NeoFieDataAcqn_MemMgr` | Stores the jobs in non-volatile memory and manages their buffers | from `NeoFieDataAcqn_CfgMgr`, to `NeoFieDataAcqn_CmdHndlg` |
| `NeoFieDataAcqn_Sdl` | Plans the execution of the jobs within a run-time budget | from `NeoFieDataAcqn_CfgMgr`, to `NeoFieDataAcqn_CmdHndlg` |
| `NeoFieDataAcqn_CmdHndlg` | Checks and executes the instructions of a job, for example sampling and arithmetic | from `NeoFieDataAcqn_Sdl`, from `NeoFieDataSample_Mem`, to `NeoFieDataCom_DataHndlg` |
| `NeoFieDataSample_Mem` | Reads a memory value with a time stamp for a job | to `NeoFieDataAcqn_CmdHndlg` |
| `NeoFieDataSample_Diag` | Reads the state of a diagnostic event for a job | to `NeoFieDataAcqn_CmdHndlg` |
| `NeoFieDataSample_Misc` | Provides general information such as run-time load for a job | to `NeoFieDataAcqn_CmdHndlg` |

##### NeoFieDataMngt: basic statistics
This group works without the job framework.

| Component | What it does | Works with |
|---|---|---|
| `NeoVehFDE_RecBasc` | Records a fixed set of basic statistics about the use of the product | from `NeoVehV_VD`, from `NeoGlbDa_LSum`, from `NeoEpm_Spd` |
| `NeoVehFDE_BascLib` | Offers helper functions for sorting values into classes and storing them | to `NeoVehFDE_RecBasc` |

`__NeoFieDataMngt` holds the shared headers of the package.

#### 3. Worked Example
**Task:** a statistic about driven distance looks implausible. The person who reports it suspects the statistics.

1. The statistics are formed in `NeoVehFDE_RecBasc`. It does not calculate a distance of its own. It reads the total
   distance from `NeoGlbDa_LSum`.
2. `NeoGlbDa_LSum` forms the sum from the vehicle speed. Its input comes from `NeoVehV_VD`.
3. `NeoVehV_VD` receives the speed through `NeoComScl_NetMtrx`, the interface to the vehicle network.

So there are four stops. On a new engine, a quick test saves time: `NeoEngDa_LRunIn` forms the run-in distance and also reads
`NeoGlbDa_LSum`. If it is wrong too, the error is probably in the shared value or before it. If it is right, look at the
statistics first. On an older engine the run-in is over and its distance no longer grows. Then choose another reader of the
total distance.

The second reader is a good trick with any map. Two readers of one value split the search into "before" and "after".

#### 4. Elsewhere
In AUTOSAR terms the vehicle values would be ports of a sensor component, and each reader would connect to them. For the
transport of development messages AUTOSAR has the module Dlt (Diagnostic Log and Trace), but the content of field
statistics stays a matter of the application.

**Related**
- [Vehicle coordinator](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/02_vehicle_coordinator.md)
- [Vehicle devices](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/03_vehicle_devices.md)
- [Vehicle motion](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/04_vehicle_motion.md)
- [Field data management](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/10_field_data_management.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
