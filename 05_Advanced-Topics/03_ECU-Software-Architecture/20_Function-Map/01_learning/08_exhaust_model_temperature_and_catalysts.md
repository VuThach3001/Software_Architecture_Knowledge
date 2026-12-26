---
id: ecu-function-map-n-08-exhaust-model-temperature-and-catalysts
title: Exhaust model, exhaust temperature and catalysts
kind: concept
packages: [NeoExhMod, NeoExhMgT, NeoPFlt, NeoOxiCat, NeoNSC, NeoSCRCat, NeoSCRCtl]
sources:
  code:
    - { package: NeoExhMod, path: "NeoExhMod" }
    - { package: NeoExhMgT, path: "NeoExhMgT" }
    - { package: NeoPFlt, path: "NeoPFlt" }
    - { package: NeoOxiCat, path: "NeoOxiCat" }
    - { package: NeoNSC, path: "NeoNSC" }
    - { package: NeoSCRCat, path: "NeoSCRCat" }
    - { package: NeoSCRCtl, path: "NeoSCRCtl" }
status: reviewed
---

# Cornell Notes

## Topic: Exhaust model, exhaust temperature and catalysts

### Cue Column
- Which component do most exhaust functions read first?
- Where does the wanted temperature for the particulate filter come from?
- Which components form the control of the exhaust temperature?
- Which components only exchange values with the workshop?
- Where do I find the data of the SCR system for a scan tool?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  IN["Air, fuel,<br/>temperatures"] --> RAW["Raw emission and<br/>pipe models"]
  RAW --> COL["Collection of<br/>exhaust values"]
  COL --> SNS["Sensor support:<br/>water in the pipe"]
  COL --> FLT["Particulate filter:<br/>wanted temperature"]
  COL --> CTL["Exhaust temperature<br/>control"]
  FLT --> CTL
  CTL --> INJ["Injection"]
  COL --> CAT["Catalyst values"]
  CAT --> DIA["Diagnosis and<br/>tester data"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  class RAW,COL,SNS,FLT,CTL,CAT,INJ app
  class IN ecu
  class DIA svc
```
*The models fill one collection of values. The filter, the temperature control and the catalyst functions read from it.*

Behind the engine the gas passes catalysts and filters. They clean it, but they work well only when they are warm enough. Sensors cannot sit everywhere in the hot pipe, so the software **calculates** much of
what it needs: how much gas flows, how hot it is, and what it contains.

This area has three jobs:

1. **Model.** It describes the gas at several places of the exhaust line and offers the result to everybody.
2. **Temperature.** A device such as the particulate filter wishes a temperature. The temperature control turns this wish into requests to the engine, for example to the injection.
3. **Catalysts.** Small components offer values about the catalysts, exchange service values with the workshop, and prepare data for a scan tool.

The physics is explained in [Exhaust model](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/01_exhaust_model.md) and
[Exhaust temperature management](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/02_exhaust_temperature_management.md). This note only shows which component has which job. For emission
functions it stops at purpose and data flow.

#### 2. In the Reference Package

A row does not mean that a project uses the component. The software supports several kinds of exhaust lines, and a project chooses.

##### NeoExhMod: model of the exhaust gas
Most values meet in common fields: one array per quantity, one position per place in the exhaust line. The fields belong to `NeoExhMod_Co`, so readers find them there. Other components fill
the positions, mainly `NeoExhMod_If` and the pipe model `NeoASMod_TempPipeSlw`.

| Component | What it does | Works with |
|---|---|---|
| `NeoASMod_Eng` | Models flow and composition of the gas that leaves the engine | from `NeoExhMod_Co`, `NeoInjCtl_qCo`, to `NeoExhMod_If` |
| `NeoExhMod_Co` | Provides the common fields and prepares the fuel quantities for the exhaust model | from `NeoAFS_VD`, `NeoInjSys_CtlQnt`, to `NeoETCtl_InrLp` |
| `NeoExhMod_TiEngOff` | Provides the time since the engine stopped for the models | from `NeoEngDa_tiEngOffCalc`, to `NeoASMod_TempStrtCalc` |
| `NeoASMod_TempStrtCalc` | Estimates the temperatures of the exhaust line at the engine start | from `NeoExhMod_TiEngOff`, to `NeoASMod_TempPipeSlw` |
| `NeoASMod_TempPipeSlw` | Models how gas and pipe wall exchange heat along a pipe | from `NeoExhMod_Co`, `NeoASMod_TempStrtCalc` |
| `NeoExhMod_Lib` | Offers shared calculations for pipe and start temperatures to the models | from `NeoEnvT_VD`, to `NeoASMod_TempPipeSlw`, `NeoASMod_TempStrtCalc` |
| `NeoExhMod_TSnsrCorrnMdl` | Corrects measured exhaust temperatures with a model of the sensor | from `NeoTOxiCatUs_DD`, `NeoTPFltDs_DD`, `NeoExhMod_Co` |
| `NeoExhMod_LamMod` | Models oxygen and hydrocarbons at the place of the oxygen sensors | from `NeoExhMod_Co`, to `NeoEGSSig_O2Sig` |
| `NeoExhMod_DewDetRels` | Estimates whether water may still be in the exhaust pipe | from `NeoExhMod_Co`, to `NeoHegn_VdHtrCtrl`, `NeoEGSPMIf_InpSigEcu` |
| `NeoExhMod_TspSnsrRels` | Prepares heating information for sensors protected against thermal shock | from `NeoExhMod_DewDetRels`, to `NeoExhMod_DewDetRels` |
| `NeoExhMod_If` | Writes single model and sensor values into the common fields and forms status values | from `NeoASMod_Eng`, `NeoTTrbnUs_DD`, to `NeoFBC_Equal` |
| `NeoExhMod_TstrCom` | Prepares an exhaust mass flow for the diagnostic tester | from `NeoExhMod_Co` |

`__NeoExhMod` holds only shared headers.

##### NeoExhMgT: control of the exhaust temperature
The components with `NeoETCtl` in the name form one controller with an outer and an inner loop, as in the textbook cascade.

| Component | What it does | Works with |
|---|---|---|
| `NeoETCtl_Ini` | Sets the start state of the exhaust temperature control | to `NeoETCtl_Rls` |
| `NeoETCtl_Rls` | Provides the state of the control to its other parts | from `NeoCoEOM_RmpCalc`, to `NeoETCtl_InrLp`, `NeoETCtl_OutrLp` |
| `NeoETCtl_CalcTempDes` | Provides the desired temperature for the outer loop | from `NeoPFlt_TempDesVal`, to `NeoETCtl_OutrLp` |
| `NeoETCtl_OutrLp` | Calculates the correction of the outer temperature loop | from `NeoETCtl_CalcTempDes`, `NeoExh_TFld`, to `NeoETCtl_Coorr` |
| `NeoETCtl_InrLp` | Calculates the correction of the inner temperature loop | from `NeoPFlt_TempDesVal`, `NeoExh_TFld`, to `NeoETCtl_Coorr` |
| `NeoETCtl_Coorr` | Combines the results of the loops into requests to the engine | from `NeoETCtl_InrLp`, `NeoETCtl_OutrLp`, to `NeoInjCrv_PoI2AddCor` |
| `NeoETCtl_Mon` | Belongs to the monitoring of the exhaust temperature control | from `NeoETCtl_InrLp`, to `NeoDFC` |
| `NeoCSERS_Rels` | Belongs to the monitoring of the heating measures after a cold start | from `NeoCoEOM_RmpCalc` |

`__NeoCSERS` and `__NeoETCtl` hold only shared headers.

##### NeoPFlt: particulate filter

| Component | What it does | Works with |
|---|---|---|
| `NeoPFlt_Ini` | Sets the common status of the filter functions at the start | to `NeoPFlt_TempDesVal`, `NeoPFlt_MonSotSim` |
| `NeoPFlt_TempDesVal` | Calculates the temperatures that the filter wishes from the exhaust | from `NeoExhMod_Co`, to `NeoETCtl_CalcTempDes`, `NeoETCtl_InrLp` |
| `NeoPFltRgn_Co` | Prepares the driver information about the regeneration of the filter | to `NeoComScl_NetMtrx` |
| `NeoPFlt_MonSotSim` | Models the soot from the engine for the filter diagnosis | from `NeoExhMod_Co`, `NeoEGSSig_Dpf`, to `NeoPFlt_MonEffPS` |
| `NeoPFlt_MonEffPS` | Belongs to the diagnosis of the filter efficiency | from `NeoPFlt_MonSotSim`, `NeoEGSPMIf_OutpSig`, to `NeoDFC` |
| `NeoPFltSrv_Lib` | Exchanges service values of the filter with a diagnostic tester | to `NeoBasSvrAppl_Ifc`, `NeoPFlt_MonEffPS` |

`__NeoPFlt`, `__NeoPFltRgn` and `__NeoPFltSrv` hold only shared headers.

##### NeoOxiCat: oxidation catalyst

| Component | What it does | Works with |
|---|---|---|
| `NeoOxiCat_HCCnvRatCalc` | Calculates how much of the hydrocarbons the catalyst converts | from `NeoExhMod_Co`, `NeoExh_TFld` |
| `NeoOxiCat_Adapt` | Offers status and temperature values of the catalyst under fixed names | to `NeoETCtl_InrLp` |
| `NeoOxiCat_CalcAge` | Exchanges the ageing value of the catalyst with a diagnostic tester | to `NeoBasSvrAppl_Ifc` |

`__NeoOxiCat` holds only a shared header.

##### NeoNSC: NOx storage catalyst

| Component | What it does | Works with |
|---|---|---|
| `NeoNSCSrv_Lib` | Exchanges the ageing value of the storage catalyst with a tester | to `NeoBasSvrAppl_Ifc`, `NeoEGSDCmn_Srv` |

`__NeoNSC` and `__NeoNSCS` hold only shared headers.

##### NeoSCRCat: SCR catalyst

| Component | What it does | Works with |
|---|---|---|
| `NeoSCRCat_If` | Offers the prepared NOx signals to the functions of this package | from `NeoEGSSig_Scr`, to `NeoSCRChk_NoxSnsrComp` |
| `NeoSCRCat_AdprToObj` | Offers efficiency and ageing values of the catalyst to other packages | to `NeoEGSSig_NoxSig`, `NeoHEGN_VdSlfDiag`, `NeoBasSvrAppl_Ifc` |
| `NeoSCRCat_Srv` | Offers helper functions such as delays, integrators and logarithms | – |
| `NeoSCRChk_NoxSnsrComp` | Belongs to the diagnosis of the NOx sensor signals | from `NeoSCRCat_If`, to `NeoDFC` |

`__NeoSCRCat` holds only a shared header.

##### NeoSCRCtl: diagnostic data of the SCR system
The name sounds like the dosing control, but that is in [note 09](09_dosing_control.md). The package also has a few support
components for tester services and for the inducement. The map does not list them.

| Component | What it does | Works with |
|---|---|---|
| `NeoSCRCtl_PID9B` | Prepares level, temperature and concentration in the urea tank for scan tools | from `NeoUrTLCSnsr_Vd`, to `NeoSignals_Std` |
| `NeoSCRCtl_PIDA5` | Prepares the dosed quantity of urea solution for scan tools | from `NeoUDC_QntIfc`, `NeoUrTLCSnsr_Vd` |
| `NeoSCRCtl_SrvResp` | Prepares the answer to a status question of a diagnostic tester | – |

`__NeoSCRCtl` holds only a shared header.

#### 3. Worked Example

**Task:** the desired temperature in the exhaust temperature control looks wrong. Which components do you open?

1. The wrong value is a result of `NeoETCtl_CalcTempDes`. Open it first. The map says: from `NeoPFlt_TempDesVal`.
2. `NeoPFlt_TempDesVal` calculates the wish of the filter. Compare its result with the value one step later. If both are wrong, the fault is here or before.
3. Its row names `NeoExhMod_Co` as a source. This component owns the fields, but others fill them. So look at the position in the field, and then open `NeoExhMod_If`, which writes single model and
   sensor values into the fields.
4. In the other direction, `NeoETCtl_OutrLp` reads the desired temperature, and `NeoETCtl_Coorr` forms the requests to the injection. They notice the fault, but they do not cause it.

The way back is short: control, wish, collection. You do not need the catalyst packages at all for this task.

#### 4. Elsewhere
In AUTOSAR terms the model is a software component with many provided ports, and each reader has a required port for the value it needs. AUTOSAR names the engine functions as one composition and leaves the
inner split to the project. Another design gives every device its own temperature control. Then the wishes can disagree, because the engine has only one stream of exhaust gas.

**Related**
- [How to read the function map](01_how_to_read_the_map.md)
- [Dosing control](09_dosing_control.md)
- [Particulate filter](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/05_particulate_filter.md)
- [SCR catalyst and control](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/07_scr_catalyst_and_control.md)
- [Package Atlas: exhaust system](../../18_Package-Atlas/04_Exhaust-System/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
