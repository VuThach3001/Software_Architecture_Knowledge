---
id: ecu-function-map-n-03-combustion-control
title: Combustion control
kind: concept
packages: [NeoCmbCtl, NeoTWCor, NeoLamAd]
sources:
  code:
    - { package: NeoCmbCtl, path: "NeoCmbCtl" }
    - { package: NeoTWCor, path: "NeoTWCor" }
    - { package: NeoLamAd, path: "NeoLamAd" }
status: reviewed
---

# Cornell Notes

## Topic: Combustion control

### Cue Column
- What does the software learn from the pressure in a cylinder?
- Which component offers one torque and one centre of combustion, whatever the source is?
- Which components form the control loop for the centre of combustion?
- Why does the software learn the errors of the crankshaft wheel?
- Where does the smoke limitation get its air mass, and where does its result go?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  SG["Pressure signal<br/>acquisition"] --> FE["Features<br/>heat, torque"]
  FE --> SI["One signal per<br/>feature"]
  SI --> CO["Coordination of<br/>the controllers"]
  SI --> CC["Control of<br/>the centre"]
  SI --> CT["Control of<br/>the torque"]
  CO --> CC
  CO --> CT
  DE["Desired centre"] --> CC
  CC --> IN["Injection"]
  CT --> IN
  AI["Air mass"] --> SM["Smoke<br/>limitation"]
  SM --> IN
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  class FE,SI,CO,CC,CT,DE,IN,SM app
  class SG,AI ecu
```
*Two ways to the injection: the control loop of the combustion, and the limit that follows from the air mass.*

A diesel engine injects fuel into hot compressed air, and the fuel ignites by itself. The ECU decides when and how much it injects. It does not see directly what the combustion makes of it.

**Combustion control** closes this gap. The pressure in a cylinder tells two things. The **centre of combustion** is the crank angle at which half of the heat has been released. The **inner torque** is the work of the
gas on the piston. The software calculates both for each cylinder, compares them with desired values, and corrects a later injection.

Two helpers belong to this area:

- The ECU measures time and angle with a toothed wheel on the crankshaft. No wheel is perfect. The software **learns the errors of the teeth**, so that values from the crankshaft speed become more accurate.
- Fuel without enough air makes soot. The **smoke limitation** calculates how much fuel fits to the air.

The physics is explained in [Combustion control](../../12_Application-Software/04_Combustion/01_learning/01_combustion_control.md).

#### 2. In the Reference Package

A component in this map does not mean that a project uses it. For example, not every engine has cylinder pressure sensors.

##### NeoCmbCtl: cylinder pressure processing

From the voltage of the pressure sensor to features of the combustion. All names start with NeoCpp.

| Component | What it does | Works with |
|---|---|---|
| `NeoCpp_SnsrDetn` | Detects which type of cylinder pressure sensor is connected | from `NeoCpp_SigAcq`, to `NeoCpp_Diag` |
| `NeoCpp_SigAcq` | Samples the cylinder pressure signal and assigns the values to crank angles | from `NeoEpmSyn_CrSPos`, to `NeoCpp_Init`, `NeoCpp_AdcCorrn` |
| `NeoCpp_AdcCorrn` | Corrects gain and offset of the converter that reads the pressure signal | from `NeoCpp_SigAcq`, to `NeoCpp_BufAcs` |
| `NeoCpp_BufAcs` | Gives other functions safe access to the stored pressure values | from `NeoCpp_AdcCorrn`, to `NeoCpp_Offs`, `NeoCpp_FeatBuf` |
| `NeoCpp_Init` | Prepares each evaluation: which cylinder, which speed, which state | from `NeoCpp_SigAcq`, to `NeoCpp_PFeat`, `NeoCpp_HeatRels` |
| `NeoCpp_FeatBuf` | Copies the values of a cylinder into a buffer for the feature calculation | from `NeoCpp_BufAcs`, to `NeoCpp_PFeat`, `NeoCpp_DftlHeatRels` |
| `NeoCpp_Offs` | Calculates the offset of the pressure curve, because the sensor level can drift | from `NeoCpp_BufAcs`, to `NeoCpp_Diag` |
| `NeoCpp_PFeat` | Calculates features of the pressure curve, such as its maximum and mean effective pressure | from `NeoCpp_Init`, to `NeoCpp_TqInr`, `NeoCpp_HeatRels` |
| `NeoCpp_DftlHeatRels` | Calculates the rate of the heat release and the start of the main combustion | from `NeoCpp_Init`, to `NeoCpp_HeatRels` |
| `NeoCpp_HeatRels` | Adds up the released heat and finds the centre of the main combustion | from `NeoCpp_DftlHeatRels`, to `NeoCmbSig_CoorrAg` |
| `NeoCpp_TqInr` | Calculates the inner torque of each cylinder from the pressure features | from `NeoCpp_PFeat`, to `NeoCmbSig_CoorrTq` |
| `NeoCpp_TdcAdap` | Learns the exact position of the top dead centre for each cylinder | from `NeoCpp_PFeat`, to `NeoCpp_Diag` |
| `NeoCpp_Diag` | Belongs to the diagnosis of the cylinder pressure sensors and their features | from `NeoCpp_PFeat`, `NeoCpp_Offs`, to `NeoCmbSig_CoorrTq` |
| `NeoCpp_Srv` | Offers common functions for mean values and standard deviations | to `NeoCpp_HeatRels`, `NeoCpp_TqInr` |
| `NeoCpp_DataExprt` | Exports results of one selected cylinder for functions in a time raster | from `NeoCpp_HeatRels`, `NeoCpp_TqInr` |
| `NeoCpp_Disp` | Prepares pressure and voltage curves for the display in a measuring tool | from `NeoCpp_Init`, `NeoCpp_SigAcq` |

##### NeoCmbCtl: signals and coordination

| Component | What it does | Works with |
|---|---|---|
| `NeoCmbSig_CoorrTq` | Offers one inner torque per cylinder, whatever its source is | from `NeoCpp_TqInr`, to `NeoTrqInrCtl_Gov`, `NeoPSC_Co` |
| `NeoCmbSig_CoorrAg` | Offers one centre of combustion per cylinder, whatever its source is | from `NeoCpp_HeatRels`, `NeoCmbPosn_CalcPosn`, to `NeoPosMCCtl_Gov` |
| `NeoCmbSig_NeoMisfDet` | Evaluates the combustion signals for missing combustions | from `NeoCmbSig_CoorrTq`, to `NeoPSC_Co` |
| `NeoPSC_Co` | Coordinates the two controllers and gives them the desired torque | from `NeoPthSet_TrqCalc`, to `NeoTrqInrCtl_Gov`, `NeoPosMCCtl_Gov` |

##### NeoCmbCtl: desired centre of combustion

| Component | What it does | Works with |
|---|---|---|
| `NeoPosnCmb_McDes` | Determines the basic desired centre of the main combustion | from `NeoPthSet_TrqCalc`, to `NeoPosnCmb_McSwt` |
| `NeoPosnCmb_McCorrn` | Calculates corrections of the desired centre, for example for temperatures | from `NeoEngDa_TEng`, `NeoAirSys_AirTemp`, to `NeoPosnCmb_McSwt` |
| `NeoPosnCmb_McSwt` | Moves the desired centre smoothly from one operating mode to the next | from `NeoCoEOM_RmpCalc`, to `NeoPhyMod_CalcCor`, `NeoInjCrv_MI1` |
| `NeoPosnCmb_McAddlCorrn` | Adds further corrections of the desired centre for changes of the operating point | from `NeoPosnCmb_McCorrn`, to `NeoInjCrv_MI1AddCor` |
| `NeoPosnCmb_Mc` | Provides the desired centre of the main combustion for each cylinder | from `NeoPosnCmb_McSwt`, to `NeoPosMCCtl_Gov` |
| `NeoPsc_HeatRelsIntl` | Defines the angle windows in which the heat release is evaluated | from `NeoPosnCmb_McSwt`, to `NeoCpp_HeatRels` |

##### NeoCmbCtl: controllers

Each controller has the same helpers: parameters and start values. The torque controller also has a learning function.

| Component | What it does | Works with |
|---|---|---|
| `NeoPosMCCtl_Par` | Provides the control parameters for the centre of combustion | from `NeoPSC_Co`, to `NeoPosMCCtl_Gov` |
| `NeoPosMCIni_Calc` | Provides the start values for the controller of the centre | from `NeoPSC_Co`, to `NeoPosMCCtl_Gov` |
| `NeoPosMCCtl_Gov` | Controls the centre of combustion of each cylinder | from `NeoPosnCmb_Mc`, `NeoCmbSig_CoorrAg`, to `NeoInjCrv_MI1CSCCor` |
| `NeoTrqInrCtl_Par` | Provides the control parameters for the inner torque | from `NeoPSC_Co`, to `NeoTrqInrCtl_Gov` |
| `NeoTrqInrAdap_Ini` | Reads the learned values that fit to the present operating point | from `NeoPSC_Co`, to `NeoTrqInrIni_Calc` |
| `NeoTrqInrIni_Calc` | Provides the start values for the controller of the inner torque | from `NeoTrqInrAdap_Ini`, to `NeoTrqInrCtl_Gov` |
| `NeoTrqInrCtl_Gov` | Controls the inner torque of each cylinder | from `NeoCmbSig_CoorrTq`, `NeoPSC_Co`, to `NeoInjCrv_MI1CSCCor` |
| `NeoTrqInrAdap_Adap` | Learns values from the torque controller for its next start | from `NeoTrqInrCtl_Gov`, `NeoTrqInrAdap_Ini` |

Header-only folders: `__NeoCpp`, `__NeoCmbSig`, `__NeoPSC`, `__NeoPosMCCtl`, `__NeoPosMCIni`, `__NeoPosnCmb`, `__NeoTrqInrAdp`, `__NeoTrqInrCtl` and `__NeoTrqInrIni` contain the shared headers of each group.

##### NeoTWCor: errors of the crankshaft wheel

| Component | What it does | Works with |
|---|---|---|
| `NeoTAA_Ctl` | Controls the learning sequence and hands the corrections to the engine position functions | from `NeoEpmSeq_StateMn`, to `NeoTAA_Adap`, `NeoEpmHAgClk_Gen` |
| `NeoTAA_Adap` | Learns the angle errors of the teeth of the crankshaft wheel | from `NeoTAA_Ctl`, to `NeoTAA_WpDmdHyb` |
| `NeoTAA_WpDmdHyb` | Requests a suitable operating point for the learning in a hybrid vehicle | from `NeoTAA_Ctl`, to `NeoTAA_Adap` |

`__NeoTAA` contains only shared headers.

##### NeoLamAd: fuel correction signals and smoke limitation

| Component | What it does | Works with |
|---|---|---|
| `NeoFMA_CtlCalc` | Defines the interface signals for the fuel mean value adaptation | to `NeoInjCtl_qCo`, `NeoASMod_Eng` |
| `NeoFMO_CorValCalc` | Defines the interface signals for the fuel mass observer | to `NeoInjCtl_qCo`, `NeoSmkLim_FullLdRgl` |
| `NeoSmkLim_AirMsSel` | Chooses the air mass that the smoke limitation uses | from `NeoAFS_VD`, to `NeoSmkLim_InjMassLim` |
| `NeoSmkLim_FullLdRgl` | Provides the fuel correction at full load for the smoke limitation | from `NeoFMO_CorValCalc`, to `NeoSmkLim_InjMassLim` |
| `NeoSmkLim_InjMassLim` | Calculates the fuel quantity that fits to the available air | from `NeoSmkLim_AirMsSel`, to `NeoInjCrv_QntLim`, `NeoEngReq_SmkLimCalc` |
| `NeoCoES_AVSCoLSU` | Handles workshop tester requests after a part exchange, for example of the oxygen sensor | from `NeoCoEng_StAdpr`, to `NeoDFC` |

`__NeoCoES`, `__NeoFMA`, `__NeoFMO` and `__NeoSmkLim` contain only shared headers.

#### 3. Worked Example

**Task:** in a measurement, the centre of combustion of one cylinder does not follow its desired value.

1. Start at the controller, `NeoPosMCCtl_Gov`. It has the desired and the actual value as inputs.
2. Check the desired value. It comes from `NeoPosnCmb_Mc`, and one step before from `NeoPosnCmb_McSwt`.
3. Check the actual value. It comes from `NeoCmbSig_CoorrAg`. This component can use two sources: `NeoCpp_HeatRels` from the cylinder pressure, or `NeoCmbPosn_CalcPosn` as an estimate. Find out which one your project uses.
4. With a pressure sensor, walk further back along the pressure values: `NeoCpp_HeatRels`, then `NeoCpp_FeatBuf`, `NeoCpp_BufAcs` and `NeoCpp_SigAcq`. `NeoCpp_Diag` tells if the sensor signal can be trusted.
5. If both inputs are right, look at the output. The correction goes to `NeoInjCrv_MI1CSCCor`, which is in the note about [injection set points](06_injection_setpoints_and_system.md).

The other cylinders help you. If only one deviates, a common input such as the engine speed is an unlikely cause.

#### 4. Elsewhere
AUTOSAR has no standard interface for a cylinder pressure. In a new design, the pressure processing would be a complex driver with an application component above it, and the controllers would be software components with ports for the features.
Many diesel engines have no pressure sensor at all. They keep the coordination and the desired values, and use an estimate from the crankshaft speed. Petrol engines use the same features to control the ignition angle.

**Related**
- [01 · How to read the function map](01_how_to_read_the_map.md)
- [04 · Combustion estimation, glow and misfire](04_combustion_estimation_glow_and_misfire.md)
- [Torque correction](../../12_Application-Software/04_Combustion/01_learning/05_torque_correction.md)
- [Lambda adaptation](../../12_Application-Software/04_Combustion/01_learning/06_lambda_adaptation.md)
- [NeoCmbCtl in the Package Atlas](../../18_Package-Atlas/03_Combustion-System/01_learning/01_NeoCmbCtl.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
