---
id: ecu-function-map-n-21-function-monitoring
title: "Function map: function monitoring"
kind: concept
packages: [NeoMo]
sources:
  code:
    - { package: NeoMo, path: "NeoMo" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: function monitoring

### Cue Column
- What is the job of function monitoring beside the normal engine functions?
- What do the letters and words in a component name tell you?
- Which components bring bus data into the monitoring?
- Which group belongs to the subject injection, and which to the subject torque?
- Which component holds the state that all monitoring components share?

### Notes Section

#### 1. Essence

An engine controller turns a wish of the driver into torque. A fault in this work can be dangerous, for example when the engine gives more
torque than the driver wants. That is why a second, separate part of the software looks at the work of the first one. This part is called
**function monitoring**. The normal functions are *level 1*, and function monitoring is *level 2*. *Level 3* looks after the controller
itself and is in another package.

This map only shows **which subject each component belongs to**. How a check works in general is explained in
[Three-level monitoring](../../11_Basic-Software/13_Safety/01_learning/01_three_level_monitoring_in_the_package.md) and
[Function monitoring](../../11_Basic-Software/13_Safety/01_learning/02_function_monitoring.md). Methods, limits and reactions are left out
on purpose.

```mermaid
flowchart LR
    BUS["Vehicle bus"] --> RX["Received<br/>frames"]
    RX --> TRQ["Subject:<br/>torque"]
    RX --> STR["Subject:<br/>engine start"]
    SPD["Subject:<br/>engine speed"] --> INJ["Subject:<br/>injection"]
    SPD --> TRQ
    SPD --> STR
    INJ --> MODE["Subject:<br/>operating mode"]
    MODE --> TRQ
    TRQ --> TX["Sent frames"]
    TX --> BUS
    GLB["Common state<br/>and libraries"] -.-> INJ
    GLB -.-> TRQ
    classDef mon fill:#fff3b0,color:#3d3510
    classDef svc fill:#e6d9ff,color:#302448
    class RX,TX,SPD,INJ,MODE,TRQ,STR,GLB mon
    class BUS svc
```
*The groups of components in the monitoring package and the main way of the data between them.*

#### 2. In the Reference Package

The tables leave out a few components on purpose, because of their subject.

All components are in `NeoMo`. A component in this map does not mean that a project uses it.

A name tells you the subject. `MoF` stands for function monitoring and `MoX` for extended monitoring. Then come the subject and the part:
`NeoMoFTrqLos_Co` is function monitoring, subject torque losses, coordinating part.

##### NeoMo: common state and libraries

| Component | What it does | Works with |
|---|---|---|
| `NeoMo_Glbl` | Holds the definitions and the state that all monitoring components share | from `NeoSyC_Vld2Lcy`, to `NeoMoFESpd_Co`, to `NeoMoFIn_Co` |
| `NeoMoFSrv_Lib` | Offers arithmetic, interpolation, filters and delays for the monitoring | to `NeoMoFESpd_Co`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFSrv_LibF` | Offers basic floating-point functions for the monitoring | – |
| `NeoMoFVar_PostBldSel` | Belongs to the monitoring of the selected software variant | – |
| `NeoMoFWDA_Co` | Belongs to the connection between function monitoring and hardware monitoring | from `NeoMo_Glbl` |

##### NeoMo: frames from and to the vehicle bus

| Component | What it does | Works with |
|---|---|---|
| `NeoMoFFrm_Lib` | Offers functions to unpack and pack safety-relevant bus frames | to `NeoMoFFrm_RxFr`, to `NeoMoFFrm_RxFrFast` |
| `NeoMoXFrm_RxFr` | Holds the configuration and buffers of the received frames | to `NeoMoFFrm_RxFr` |
| `NeoMoFFrm_RxFr` | Provides the safety-relevant signals of the received frames | from `NeoMoXFrm_RxFr`, to `NeoMoFStrt_Crash` |
| `NeoMoXFrm_RxFrFast` | Holds the configuration and buffers of the fast received frames | to `NeoMoFFrm_RxFrFast` |
| `NeoMoFFrm_RxFrFast` | Provides the safety-relevant signals of the fast received frames | from `NeoMoXFrm_RxFrFast`, to `NeoMoFRx_Adp` |
| `NeoMoFRx_Adp` | Adapts the fast bus signals to the inputs of the monitoring | from `NeoMoFFrm_RxFrFast`, to `NeoMoFTrqPtd_Eng`, to `NeoMoFStrt_Co` |
| `NeoMoFFrm_TxAdpr` | Collects the monitoring values that go out on the bus | from `NeoMoFTrqLos_Co`, from `NeoMoFValLvl1_TqActEng`, to `NeoMoFFrm_TxGend` |
| `NeoMoFFrm_TxGend` | Builds the safety-relevant signals of the sent frames | from `NeoMoFFrm_TxAdpr`, to `NeoMoXFrm_Tx` |
| `NeoMoFFrm_TxLib` | Offers functions to pack safety-relevant frames for sending | to `NeoMoFFrm_TxGend`, to `NeoMoXFrm_Tx` |
| `NeoMoXFrm_Tx` | Holds the configuration and buffers of the sent frames | from `NeoMoFFrm_TxGend` |

##### NeoMo: inputs, engine speed and temperature

| Component | What it does | Works with |
|---|---|---|
| `NeoMoFVehIfc_IfAdp1` | Adapts vehicle and engine values for several monitoring components | from `NeoMoFTEng_Co`, to `NeoMoFTrqLos_Co`, to `NeoMoFInjDat_GetLvl1Data` |
| `NeoMoFIn_Co` | Provides common input information, such as the state of the control unit | from `NeoSyC_Vld2Lcy`, from `NeoMoFESpd_Co`, to `NeoMoFStrtrRly_Co` |
| `NeoMoXSyncLos_Co` | Belongs to the monitoring of the synchronisation with the engine | from `NeoEpm_Spd`, to `NeoMoFESpd_Co` |
| `NeoMoFESpd_Co` | Belongs to the monitoring of the engine speed, coordinating part | from `NeoMoXSyncLos_Co`, to `NeoMoFTrqPtd_Eng`, to `NeoMoFInjDat_Coorr` |
| `NeoMoFESpd_PlausPreProc` | Belongs to the monitoring of the engine speed, preparing part | to `NeoMoFESpd_Plaus` |
| `NeoMoFESpd_Plaus` | Belongs to the monitoring of the engine speed, plausibility part | from `NeoMoFESpd_PlausPreProc`, to `NeoMoFFrm_TxGend` |
| `NeoMoFTEng_Co` | Belongs to the monitoring of the engine temperature | from `NeoEngDa_TEng`, to `NeoMoFVehIfc_IfAdp1`, to `NeoMoFInjCFA_Corr` |

##### NeoMo: subject injection

| Component | What it does | Works with |
|---|---|---|
| `NeoMoFInjDat_Coorr` | Coordinates the collection of injection data for the monitoring | from `NeoMoFESpd_Co`, to `NeoMoFInjDat_GetInjData`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjDat_GetInjData` | Collects the data of the injections for the monitoring | from `NeoMoFInjDat_Coorr`, to `NeoMoFInjCalcET_Co`, to `NeoMoFMode_Co` |
| `NeoMoFInjDat_GetLvl1Data` | Collects injection values of the normal functions for the monitoring | from `NeoInjCtl_qCo`, from `NeoMoFInjDat_Coorr`, to `NeoMoFInjNCA_Corr` |
| `NeoMoFInjDat_GetRailP` | Collects the rail pressure for the monitoring of the injection | from `NeoRailP_VDCo`, to `NeoMoFInjDat_GetInjData`, to `NeoMoFRailP_Co` |
| `NeoMoFRailP_Co` | Belongs to the monitoring of the rail pressure | from `NeoMoFInjDat_GetRailP` |
| `NeoMoFInjBPP_Corr` | Belongs to the monitoring of the back pressure correction | from `NeoMoFInjDat_GetRailP`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjCFA_Corr` | Belongs to the monitoring of the injection correction for cold starts | from `NeoInjHyd_CFA`, from `NeoMoFTEng_Co`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjITA_Corr` | Belongs to the monitoring of the quantity adjustment of each injector | from `NeoMoFInjDat_GetRailP`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjNCA_Corr` | Belongs to the monitoring of the correction for needle closing | from `NeoMoFInjDat_GetLvl1Data`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjNdlTurnCtrl_Corrn` | Belongs to the monitoring of an injection correction from closed-loop control | from `NeoMoFInjDat_GetLvl1Data`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjQWP_Corr` | Belongs to the monitoring of the pressure wave correction | from `NeoMoFInjDat_GetInjData`, to `NeoMoFInjQWC_Corr`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjQWC_Corr` | Belongs to the monitoring of the quantity-based pressure wave correction | from `NeoMoFInjQWP_Corr`, to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjARLC_Corr` | Belongs to the monitoring of the correction for the remaining actuator stroke | to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjSQA_Corr` | Belongs to the monitoring of the adaptation of small quantities | to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjVCC_Corr` | Belongs to the monitoring of the control of valve closing | to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjVol_Corr` | Belongs to the monitoring of the volume correction | to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjZFC_Corr` | Belongs to the monitoring of the zero quantity correction | to `NeoMoFInjCalcET_Co` |
| `NeoMoFInjCalcET_Co` | Coordinates the injection corrections for the monitoring of the actual torque | from `NeoMoFInjDat_Coorr`, from `NeoMoFInjNCA_Corr`, to `NeoMoFMode_Co` |
| `NeoEngICO_Co` | Belongs to the subject injection quantity, extended monitoring part | to `NeoMoFICO_Co` |
| `NeoMoFICO_Co` | Belongs to the subject injection quantity, function monitoring part | from `NeoEngICO_Co` |

##### NeoMo: subject operating mode and torque

| Component | What it does | Works with |
|---|---|---|
| `NeoMoFMode_Co` | Belongs to the monitoring of the engine operating modes | from `NeoCoEOM_SwtTSync`, from `NeoMoFInjCalcET_Co`, to `NeoMoFTrqAct_Eng` |
| `NeoMoFTrqLos_Co` | Belongs to the monitoring of torque, part losses | from `NeoMoFVehIfc_IfAdp1`, to `NeoMoFTrqPtd_Eng`, to `NeoMoFFrm_TxAdpr` |
| `NeoMoFOvR_Co` | Belongs to the monitoring of overrun, when the vehicle pushes the engine | from `NeoMoFRx_Adp` |
| `NeoMoFTrqPtd_Eng` | Belongs to the monitoring of torque, part permissible torque | from `NeoMoFRx_Adp`, from `NeoMoFTrqLos_Co`, to `NeoMoFTrqPtd_EngFlt` |
| `NeoMoFTrqPtd_EngFlt` | Belongs to the monitoring of torque, second part of permissible torque | from `NeoMoFTrqPtd_Eng`, to `NeoMoFTrqCmp_Eng` |
| `NeoMoFTrqLim_Eng` | Belongs to the monitoring of torque, part torque range | from `NeoMoFTrqPtd_Eng` |
| `NeoMoFTrqAct_Eng` | Belongs to the monitoring of torque, part actual torque | from `NeoMoFMode_Co`, to `NeoMoFTrqCmp_Eng` |
| `NeoMoFTrqCmp_Eng` | Belongs to the monitoring of torque, part comparison | from `NeoMoFTrqAct_Eng`, from `NeoMoFTrqPtd_EngFlt` |
| `NeoMoFTrqAct_IfAdp` | Belongs to the interface of the monitoring of the actual torque | – |
| `NeoMoFValLvl1_TqActEng` | Belongs to the monitoring of the actual torque from the normal functions | from `NeoActMod_TrqCalc`, to `NeoMoFFrm_TxAdpr` |

##### NeoMo: subject engine start and stop

| Component | What it does | Works with |
|---|---|---|
| `NeoMoFStrt_Co` | Belongs to the monitoring of the engine start, coordinating part | from `NeoMoFRx_Adp`, from `NeoStrtCtl_StA`, to `NeoMoFStrtrRly_Co` |
| `NeoMoFStrtrRly_Co` | Belongs to the monitoring of the starter relay | from `NeoMoFStrt_Co` |
| `NeoMoFStrt_Crash` | Belongs to the monitoring of the engine start after a crash | from `NeoMoFFrm_RxFr` |
| `NeoMoFVehFct_Limr` | Belongs to the monitoring of vehicle functions, such as engine stop | from `NeoMoFRx_Adp` |

Two folders contain only shared headers and are not functions: `__NeoMoConf` and `__NeoMoFInjDat`.

#### 3. Worked Example

**Task:** the vehicle side changes how it sends the torque request for the engine. Which monitoring components does the team have to look at?

1. The request comes over the bus, so you start in the table of the frames. The torque request is a fast signal.
   `NeoMoXFrm_RxFrFast` holds the frame buffers, and `NeoMoFFrm_RxFrFast` provides the signals.
2. `NeoMoFRx_Adp` adapts these signals for the monitoring. If only the format changes, the work can end here.
3. If the meaning changes, follow the readers. The map says: to `NeoMoFTrqPtd_Eng`. `NeoMoFOvR_Co` also reads from the adapter.
4. From `NeoMoFTrqPtd_Eng` the data goes to `NeoMoFTrqPtd_EngFlt` and then to `NeoMoFTrqCmp_Eng`. These are the subjects to test again.
5. The normal functions that use the request are not in this note. Look for them in the other notes of this map.

A change in this package is a change of a safety function. The map only helps you to find the right people and the right files. The safety
process of the project decides about the change.

#### 4. Elsewhere
AUTOSAR has no standard module for function monitoring. In AUTOSAR terms, such monitors can be software components or a complex driver, and
the watchdog manager can supervise that they run. In industry the split into three levels is known as the E-Gas monitoring concept. Other
designs use a second controller for the same purpose.

**Related**
- [Three-level monitoring in the package](../../11_Basic-Software/13_Safety/01_learning/01_three_level_monitoring_in_the_package.md) · [Function monitoring](../../11_Basic-Software/13_Safety/01_learning/02_function_monitoring.md)
- [Controller monitoring](../../11_Basic-Software/13_Safety/01_learning/03_controller_monitoring.md)
- [Package page NeoMo](../../18_Package-Atlas/01_Application-Supervisor/01_learning/03_NeoMo.md)
- [How to read the function map](01_how_to_read_the_map.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
