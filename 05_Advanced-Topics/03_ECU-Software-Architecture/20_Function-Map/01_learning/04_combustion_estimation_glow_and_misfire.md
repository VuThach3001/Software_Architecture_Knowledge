---
id: ecu-function-map-n-04-combustion-estimation-glow-and-misfire
title: Combustion estimation, glow and misfire
kind: concept
packages: [NeoCmbEst, NeoGlwSys, NeoMisfDet]
sources:
  code:
    - { package: NeoCmbEst, path: "NeoCmbEst" }
    - { package: NeoGlwSys, path: "NeoGlwSys" }
    - { package: NeoMisfDet, path: "NeoMisfDet" }
status: reviewed
---

# Cornell Notes

## Topic: Combustion estimation, glow and misfire

### Cue Column
- Which component describes the planned injections for the cylinder pressure model?
- Which three components form the control part of the glow system, and what does each one do?
- Which component drives the glow output, and which one reads the feedback?
- What are the main steps of the misfire detection?
- Which component connects the misfire statistics with the fault management?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  INJ["Planned<br/>injections"] --> MOD["Cylinder pressure<br/>model"]
  AIR["Air mass"] --> MOD
  TMP["Temperature,<br/>engine state"] --> GC["Glow control"]
  GC --> GD["Glow device<br/>functions"]
  GD -.->|"feedback"| GC
  CRK["Crankshaft<br/>signal"] --> MS["Misfire signal<br/>and learning"]
  MS --> ME["Misfire<br/>evaluation"]
  ME --> ST["Misfire<br/>statistics"]
  ST --> FM["Fault<br/>management"]
  GD --> FM
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  class INJ,MOD,GC,MS,ME,ST app
  class AIR,TMP,GD,CRK ecu
  class FM svc
```
*Three independent subjects around the combustion: predict it, help it, and watch it.*

The three packages of this note do not form one chain. They share only the subject, the combustion in the cylinder.

**Estimate.** Some values in a cylinder are hard to measure. A model calculates the pressure from the air in the cylinder and the planned injections. A second function estimates the **centre of combustion**. This is the crank
angle at which half of the heat has been released.

**Help.** A diesel engine ignites its fuel only by the heat of compressed air. In a cold engine this heat can be too low. A **glow plug** is an electrical heater in the combustion chamber. It helps before, during and after
the start.

**Watch.** If the fuel in a cylinder does not burn, this is a **misfire**. Unburned fuel then goes into the exhaust. It raises the emissions and can damage a catalyst. The law therefore requires a monitor. A common principle
uses the crankshaft: each combustion speeds it up a little, and a missing combustion does not.

The methods are explained in [Combustion](../../12_Application-Software/04_Combustion/README.md).

#### 2. In the Reference Package

A component in this map does not mean that a project uses it. The software supports more variants than one engine has.

##### NeoCmbEst: estimates of the combustion

The first three components belong to the pressure model. The last one is independent of them.

| Component | What it does | Works with |
|---|---|---|
| `NeoCmbPMdl_InjChartc` | Describes the planned injections in the form that the pressure model needs | from `NeoInjCrv_PiI`, `NeoInjCrv_MI1`, to `NeoCmbPMdl_PCalcn` |
| `NeoCmbPMdl_PCalcn` | Calculates the cylinder pressure and gas temperature with a model | from `NeoCmbPMdl_InjChartc`, `NeoAFS_VD`, to `NeoCmbPMdl_Adpr` |
| `NeoCmbPMdl_Adpr` | Collects the requested crank angles and hands out the calculated pressures | from `NeoCmbPMdl_PCalcn`, to `NeoCmbPMdl_PCalcn`, `NeoCmbPMdl_InjChartc` |
| `NeoCmbPosn_CalcPosn` | Estimates the centre of combustion for each cylinder | from `NeoCmbSig_CoorrTq`, to `NeoCmbSig_CoorrAg` |

`__NeoCmbPMdl` and `__NeoCmbCond` contain only shared headers.

##### NeoGlwSys: glow system

Names with NeoGlwCtl belong to the control part, names with NeoGlwPlg to the device part.

| Component | What it does | Works with |
|---|---|---|
| `NeoGlwCtl_StM` | Decides the phase of glowing and calculates its time | from `NeoEngDa_TEng`, `NeoCoEng_StAdpr`, to `NeoGlwCtl_PwrCtl` |
| `NeoGlwCtl_PwrCtl` | Calculates how strongly the glow plugs are heated in each phase | from `NeoGlwCtl_StM`, to `NeoGlwCtl_ActrCtl` |
| `NeoGlwCtl_ActrCtl` | Hands the glow request to the device part and controls the glow lamp and its time | from `NeoGlwCtl_PwrCtl`, `NeoGlwCtl_StM`, to `NeoGlwPlg_DD`, `NeoSignals_Std` |
| `NeoGlwPlg_DD` | Turns the request into an output signal and checks the output electrically | from `NeoGlwCtl_ActrCtl`, to `NeoGlwPlg_DD_DigIn`, `NeoGlwPlg_HwDrvr` |
| `NeoGlwPlg_HwDrvr` | Writes the pulse signal to the hardware and starts its measurement | from `NeoGlwPlg_DD` |
| `NeoGlwPlg_DD_DigIn` | Reads the feedback of the glow electronics and reports faults of the plugs | from `NeoGlwPlg_DD`, to `NeoGlwCtl_PwrCtl`, `NeoDFC` |

`__NeoGlwSys` contains the shared headers of both parts.

##### NeoMisfDet: signal and learning

This group prepares the input signal of the misfire detection and learns corrections for it.

| Component | What it does | Works with |
|---|---|---|
| `NeoMisfDet_CmnMisc` | Collects common inputs and provides them for the whole package | from `NeoEpm_Spd`, `NeoInjCrv_Co`, to `NeoMisfDet_DnCalcn` |
| `NeoMisfDet_SegTiCalcn` | Provides the time signal of the crankshaft for the misfire detection | from `NeoEpmSyn_CrSPos`, to `NeoMisfDet_DnCalcn`, `NeoMisfDet_SegTiAdpn` |
| `NeoMisfDet_SegTiCalcnByTooth` | Offers a second way to provide this time signal | from `NeoEpmCrS_Seg`, to `NeoMisfDet_SegTiCalcn` |
| `NeoMisfDet_SegTiAdpn` | Learns the errors of the crankshaft wheel for the misfire detection | from `NeoMisfDet_SegTiCalcn`, to `NeoMisfDet_DnCalcn` |
| `NeoMisfDet_DnCalcn` | Prepares the signal that the evaluation uses | from `NeoMisfDet_SegTiCalcn`, to `NeoMisfDet_DnEvln` |
| `NeoMisfDet_DnAdpn` | Learns corrections for the prepared signal | from `NeoMisfDet_DnCalcn`, to `NeoMisfDet_ThdCalcn` |

##### NeoMisfDet: evaluation and statistics

How the product decides belongs to its diagnosis strategy. The table names only the jobs.

| Component | What it does | Works with |
|---|---|---|
| `NeoMisfDet_RelsCdn` | Provides status information about the operating state to the other components | from `NeoMisfDet_CmnMisc`, to `NeoMisfDet_DnEvln`, `NeoMisfDet_StcExh` |
| `NeoMisfDet_ThdMapSeln` | Selects the calibration data for the evaluation | from `NeoMisfDet_CmnMisc`, to `NeoMisfDet_ThdCalcn` |
| `NeoMisfDet_ThdCalcn` | Prepares the reference values for the evaluation | from `NeoMisfDet_ThdMapSeln`, to `NeoMisfDet_DnEvln` |
| `NeoMisfDet_DnEvln` | Evaluates the prepared signal with regard to misfires | from `NeoMisfDet_DnCalcn`, `NeoMisfDet_ThdCalcn`, to `NeoMisfDet_SigSeln` |
| `NeoMisfDet_SigSeln` | Selects the result that goes into the statistics | from `NeoMisfDet_DnEvln`, to `NeoMisfDet_StcExh`, `NeoMisfDet_StcMisc` |
| `NeoMisfDet_StcExh` | Counts misfires with regard to their effect on the exhaust gas | from `NeoMisfDet_SigSeln`, to `NeoMisfDet_StcIfDSM` |
| `NeoMisfDet_StcMisc` | Keeps additional misfire statistics, such as long-term counters | from `NeoMisfDet_SigSeln` |
| `NeoMisfDet_StcIfDSM` | Connects the misfire statistics with the fault management | from `NeoMisfDet_StcExh`, to `NeoDFC` |
| `NeoMisfDet_ObdObsvr` | Passes a result of the misfire statistics to the central observer of the diagnosis | from `NeoMisfDet_StcExh`, to `NeoSysDiag_ObdObsvr` |
| `NeoMisfDet_Srv06` | Provides misfire counters for the diagnostic service with test results | from `NeoMisfDet_SigSeln`, to `NeoDTR` |

##### NeoMisfDet: diesel evaluation and helpers

| Component | What it does | Works with |
|---|---|---|
| `NeoMisfDet_PrmSel` | Selects the parameter set for the diesel misfire evaluation | to `NeoMisfDet_Misfire`, `NeoMisfDet_MisfireEn` |
| `NeoMisfDet_MisfireEn` | Provides the status of the diesel misfire evaluation | from `NeoCoEng_StAdpr`, to `NeoMisfDet_Misfire` |
| `NeoMisfDet_Misfire` | Evaluates misfires per cylinder for diesel engines and reports the result | from `NeoEpmCrS_Seg`, `NeoMisfDet_PrmSel`, to `NeoDFC` |
| `NeoMisfDet_MisfGenr` | Generates artificial misfires for tests of the detection | from `NeoEpmSeq_StateMn` |
| `NeoMisfDet_Lib` | Offers common calculation functions for the whole package | to `NeoMisfDet_DnAdpn`, `NeoMisfDet_DnCalcn` |
| `NeoMisfDet_GlbDef` | Holds the definitions that the whole package shares | from `NeoEpm_Ini` |

`__NeoMisfDet` and `__NeoMisfDetD` contain only shared headers.

#### 3. Worked Example

**Task:** the glow lamp in the instrument cluster stays on too long. Where do you look?

1. The table of `NeoGlwSys` says that `NeoGlwCtl_ActrCtl` controls the lamp. Measure the lamp status there first.
2. If the status is already off, the glow system is innocent. Search on the way to the instrument cluster. `NeoSignals_Std` offers the same status to the diagnostic tester, so the tester can confirm it.
3. If the status is on, stay in this component, because it also determines the time of the lamp. Its inputs are the phase and the engine temperature from `NeoGlwCtl_StM` and the ambient pressure from `NeoEnvP_VD`.
4. If the phase or the temperature looks wrong, go one step back. `NeoGlwCtl_StM` reads the engine temperature from `NeoEngDa_TEng` and the engine state from `NeoCoEng_StAdpr`.
5. The device part is not on this way. `NeoGlwPlg_DD` and `NeoGlwPlg_DD_DigIn` are interesting if the plugs stay cold, but not for the time of the lamp.

The map saves most of the work here: you open two or three components of the package, and not all of them.

#### 4. Elsewhere
In AUTOSAR terms, the glow control is an application component and the glow driver a sensor and actuator component above the ECU abstraction. The misfire detection is a monitor that reports events to the Diagnostic Event Manager (Dem).
Petrol engines need no glow system, but they need misfire detection too. Some of them measure the ion current at the spark plug instead of the crankshaft speed.

**Related**
- [01 · How to read the function map](01_how_to_read_the_map.md)
- [03 · Combustion control](03_combustion_control.md)
- [Combustion estimation](../../12_Application-Software/04_Combustion/01_learning/02_combustion_estimation.md)
- [Glow system](../../12_Application-Software/04_Combustion/01_learning/03_glow_system.md)
- [Misfire detection](../../12_Application-Software/04_Combustion/01_learning/04_misfire_detection.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
