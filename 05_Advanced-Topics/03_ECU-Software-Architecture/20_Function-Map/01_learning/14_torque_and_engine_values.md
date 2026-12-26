---
id: ecu-function-map-n-14-torque-and-engine-values
title: "Function map: torque and engine values"
kind: concept
packages: [NeoTCE, NeoTME, NeoEngM, NeoEngTmr]
sources:
  code:
    - { package: NeoTCE, path: "NeoTCE" }
    - { package: NeoTME, path: "NeoTME" }
    - { package: NeoEngM, path: "NeoEngM" }
    - { package: NeoEngTmr, path: "NeoEngTmr" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: torque and engine values

### Cue Column
- Which components turn a torque demand into two torque paths?
- How does a torque become a fuel quantity, and who does the way back?
- Why does the torque model subtract the share of the pilot injections?
- Which components estimate the ageing of the oil and the next service?
- Which off-times exist, and which of them share a clock?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  DEM["Torque demands<br/>and idle governor"] --> CO["Torque<br/>coordination"]
  CO --> LEAD["Lead path:<br/>slow"]
  CO --> SET["Set path:<br/>fast"]
  START["Start torque"] --> LEAD
  START --> SET
  LEAD --> Q["Torque to<br/>quantity"]
  SET --> Q
  MOD["Base values and<br/>corrections"] --> Q
  Q --> INJ["Injection"]
  INJ --> ACT["Quantity to<br/>actual torque"]
  Q -->|"efficiency"| ACT
  ACT --> USE["Load for oil, mounts,<br/>powertrain, network"]
  classDef app fill:#cfe8ff,color:#152f43
  class DEM,CO,LEAD,SET,START,Q,MOD,INJ,ACT,USE app
```
*The upper way goes from a wanted torque to fuel. The way back tells everybody how much torque the engine really makes.*

Torque is the common language of an engine ECU. The driver, the gearbox and the idle governor all ask for a torque. The injection, however, needs a quantity of fuel. Two packages stand between these two worlds:

- The **torque coordination** (`NeoTCE`) turns the demands into **inner torque**, the torque that the combustion must produce. It forms a slow value for the air and a fast value for the fuel.
- The **torque model** (`NeoTME`) knows the efficiency of the engine. It converts the inner torque into fuel quantities, and it calculates back from the quantity to the actual torque.

Two more packages use these values:

- `NeoEngM` looks after the **mechanics**: engine mounts, piston cooling, the heater of the crankcase ventilation, and the condition of the oil.
- `NeoEngTmr` keeps the **times**: how long the engine has run and how long it has been off.

No sensor for the engine torque is needed for this. The actual torque is a model value. Most of its readers do not control the torque at all. They use it as a measure of the load.

#### 2. In the Reference Package

A row does not mean that a project uses the component. The software supports more devices than one engine has.
`NeoComScl_NetMtrx` exchanges scaled signals with the vehicle network.

##### NeoTCE: torque coordination

| Component | What it does | Works with |
|---|---|---|
| `NeoCoETS_TrqCalc` | Takes the torque demands and converts them into inner torque | from `NeoComScl_NetMtrx`, `NeoLIGov_PGovr`, to `NeoPthSet_TrqCalc` |
| `NeoCoETS_StTrqLimCalc` | Reports which torque limit is effective and how high the relative load is | from `NeoCoETS_TrqCalc`, `NeoActMod_Q2Trq`, to `NeoComScl_NetMtrx` |
| `NeoPthLead_TrqCalc` | Calculates the slow torque value, which leads the air path | from `NeoCoETS_TrqCalc`, `NeoStSys_StrtRmp`, to `NeoCnvLead_Trq2Q` |
| `NeoPthSet_TrqCalc` | Calculates the fast torque value, which sets the fuel | from `NeoCoETS_TrqCalc`, `NeoEngReq_SoftShOff`, to `NeoCnvSet_TrqMICalc` |
| `NeoPthSet_OvrRunCoord` | Coordinates overrun, when the engine is dragged and needs no fuel | from `NeoCoETS_TrqCalc`, to `NeoInjCrv_Co`, `NeoFlSys_FlDem` |

The package has no header-only component.

##### NeoTME: base values and corrections

| Component | What it does | Works with |
|---|---|---|
| `NeoPhyMod_OpModeSelect` | Determines the present and next operating mode for the torque structure | from `NeoCoEOM_SwtTSync`, to `NeoPhyMod_OpModeSelectNSync` |
| `NeoPhyMod_OpModeSelectNSync` | Takes these modes over in step with the engine rotation | from `NeoPhyMod_OpModeSelect` |
| `NeoPhyMod_GenCur` | Selects the base map for the conversion between torque and quantity | from `NeoCoEOM_SwtTSync`, to `NeoCnvSet_Trq2Q` |
| `NeoPhyMod_CalcCor` | Calculates correction factors for the efficiency of the main injection | from `NeoInjCrv_MI1`, `NeoEngDa_TEng`, to `NeoCnvSet_Trq2Q` |
| `NeoRngMod_TrqSpdCrv` | Provides the highest torque that the engine can reach at its speed | from `NeoEpm_Spd`, to `NeoEpmCaS_RelsSigEvln` |
| `NeoTME_SrvLib` | Offers functions to check torque maps and to read them in both directions | to `NeoPhyMod_GenCur` |

##### NeoTME: from torque to quantity

The small injections before and after the main injection also produce torque. Their share is calculated first. The rest is left for the main injection.

| Component | What it does | Works with |
|---|---|---|
| `NeoCnvSet_Q2TrqPiI1` | Calculates the torque share of a pilot injection and selects the maps for all | from `NeoInjCrv_PiI`, to `NeoCnvSet_TrqMICalc`, `NeoCnvSet_Q2TrqPiI2` |
| `NeoCnvSet_Q2TrqPiI2` | Calculates the torque share of a further pilot injection | from `NeoInjCrv_PiI`, `NeoCnvSet_Q2TrqPiI1`, to `NeoCnvSet_TrqMICalc` |
| `NeoCnvSet_Q2TrqPiI3` | Calculates the torque share of another possible pilot injection | from `NeoInjCrv_PiI`, `NeoCnvSet_Q2TrqPiI1`, to `NeoCnvSet_TrqMICalc` |
| `NeoCnvSet_TrqPoI32Calc` | Calculates the torque share of the post injections | from `NeoInjCrv_PoI2`, `NeoInjCrv_PoI3`, to `NeoCnvSet_TrqMICalc` |
| `NeoCnvSet_TrqMICalc` | Calculates which torque remains for the main injection | from `NeoPthSet_TrqCalc`, `NeoCnvSet_Q2TrqPiI1`, to `NeoCnvSet_Trq2Q` |
| `NeoCnvSet_Trq2Q` | Converts the torque of the fast path into the desired fuel quantity | from `NeoCnvSet_TrqMICalc`, `NeoPhyMod_CalcCor`, to `NeoInjCtl_qCo` |
| `NeoCnvLead_Trq2Q` | Converts the torque of the slow path into fuel quantities | from `NeoPthLead_TrqCalc`, `NeoCnvSet_Trq2Q`, to `NeoInjCtl_qCo` |

##### NeoTME: from quantity to actual torque and power

| Component | What it does | Works with |
|---|---|---|
| `NeoActMod_Q2Trq` | Calculates the actual inner torque from the injected quantity | from `NeoInjCtl_qCo`, `NeoCnvSet_Trq2Q`, to `NeoActMod_TrqCalc` |
| `NeoActMod_TrqCalc` | Calculates the actual torque at the crankshaft from the inner torque | from `NeoActMod_Q2Trq`, to `NeoPT_SetData`, `NeoComScl_NetMtrx` |
| `NeoActMod_PwrCalc` | Calculates the actual engine power from torque and speed | from `NeoActMod_TrqCalc`, `NeoEpm_Spd`, to `NeoPhyMod_PwrEntryCalc` |
| `NeoActMod_TrqDiffInr` | Compares the expected inner torque with the torque from the combustion signals | from `NeoCmbSig_CoorrTq`, `NeoPSC_Co` |
| `NeoPhyMod_PwrEntryCalc` | Estimates the heat that the engine gives to the coolant | from `NeoActMod_PwrCalc`, to `NeoCEngDsT_VDReplMdl`, `NeoOilSwmpT_VDMdl` |
| `NeoPhyMod_TqJCalc` | Calculates the torque that accelerates the rotating mass of the engine | from `NeoEpm_Spd` |
| `NeoTME_ObdSig` | Prepares torque and energy values for on-board diagnosis | from `NeoActMod_Q2Trq`, `NeoCoEng_ObdSig` |

Header-only components are `__NeoActMod`, `__NeoCnvSet`, `__NeoPhyMod`, `__NeoRngMod` and `__NeoTME`.

##### NeoEngM: engine mechanics

| Component | What it does | Works with |
|---|---|---|
| `NeoEMCtl_ValCalc` | Calculates the set values for adjustable engine and gearbox mounts | from `NeoActMod_TrqCalc`, `NeoPT_Grip`, to `NeoEMDmp_DD` |
| `NeoEMDmp_DD` | Drives the outputs of the mounts and checks them electrically | from `NeoEMCtl_ValCalc`, `NeoBattU_VD` |
| `NeoEMDmp_TMdl` | Estimates the temperature of the mounts with a model | from `NeoEnvT_VD`, `NeoOilSwmpT_VD` |
| `NeoCrCsHtCtl_Co` | Decides about the heater of the crankcase ventilation | from `NeoEnvT_VD`, `NeoCoEng_StAdpr` |
| `NeoLub_PtnClg` | Controls the cooling of the pistons with oil jets | from `NeoOilSwmpT_VD`, `NeoActMod_Q2Trq`, to `NeoOilPCtl_PreCtrl` |

##### NeoEngM: condition of the oil and service

| Component | What it does | Works with |
|---|---|---|
| `NeoSLmpCtl_PrepnOil` | Prepares a validity flag for the measured oil level | from `NeoOilCmbdSen_DD`, to `NeoOilCtl_OvrFill` |
| `NeoOilCtl_OvrFill` | Checks whether the engine contains too much oil | from `NeoOilLvl_VD`, `NeoSLmpCtl_PrepnOil` |
| `NeoOilQl_ParSet` | Estimates how much fuel gets into the oil | from `NeoActMod_Q2Trq`, `NeoOilSwmpT_VD`, to `NeoOilLfT_Cal` |
| `NeoSLmpCtl_SrvIntrvExtn` | Estimates soot and wear in the oil for the flexible service interval | from `NeoOilQl_ParSet`, `NeoInjCtl_qCo`, to `NeoOilLfT_Cal` |
| `NeoOilLfT_Cal` | Calculates the remaining distance and time until the next oil service | from `NeoOilQl_ParSet`, `NeoSLmpCtl_SrvIntrvExtn`, to `NeoComScl_NetMtrx` |

Header-only components are `__NeoEMCtl`, `__NeoEMDmp` and `__NeoOilCtl`.

##### NeoEngTmr: running time and off-times

| Component | What it does | Works with |
|---|---|---|
| `NeoTiEngOn_TotEngRt` | Counts the total running time of the engine | from `NeoCoEng_StEng`, `NeoT15_Vld2Lcy` |
| `NeoTiOff_VdClk` | Provides one clock value on which the off-times are based | from `NeoSyC_Vld2Lcy`, to `NeoTiOff_VdTiEngOff`, `NeoTiOff_VdTiStrtEndOff` |
| `NeoTiOff_VdTiEngOff` | Measures the time since the engine stopped turning | from `NeoTiOff_VdClk`, `NeoEpm_Spd`, to `NeoCEngDsT_VD` |
| `NeoTiOff_VdTiStrtEndOff` | Measures an off-time that refers to the end of start | from `NeoTiOff_VdClk`, `NeoEngStrt_StrtEnd`, to `NeoCEngDsT_VdRefMdl` |
| `NeoTiOff_VdTiVehOff` | Takes over the off-time of the vehicle from the network | from `NeoComScl_NetMtrx`, to `NeoDnoxCtl_Ifc` |
| `NeoEngDa_tiEngOffCalc` | Calculates another engine-off time from the off-time of the control unit | from `NeoSyC_Vld2Lcy`, to `NeoLub_PtnClg`, `NeoEnvT_VD` |
| `NeoTiEngOff_VdDiag` | Checks the clock that the off-time calculation needs | from `NeoSyC_Vld2Lcy`, `NeoT15_Vld2Lcy` |

Header-only components are `__NeoEngTmr` and `__NeoTiEngOff`.

#### 3. Worked Example

**Task:** on the test bench the engine makes less torque than requested, but the actual torque on the vehicle network fits the demand.

1. The value on the network comes from `NeoActMod_TrqCalc`. It gets the inner torque from `NeoActMod_Q2Trq`. Both are models. They do not measure anything.
2. `NeoActMod_Q2Trq` needs a quantity from `NeoInjCtl_qCo` and an efficiency from `NeoCnvSet_Trq2Q`. The same efficiency was used before to turn the wanted torque into fuel. An error in it cancels out on the way back, so the network cannot show it.
3. Compare the efficiency with the measurement. `NeoPhyMod_GenCur` selects the base map, and `NeoPhyMod_CalcCor` gives the correction.
4. If the efficiency fits the engine, the desired quantity is right. Then look behind it, at the injection ([note 06](06_injection_setpoints_and_system.md)).

A repair of the efficiency changes the injected quantity, but hardly the torque on the network. That is why you need the measurement to see the effect.

#### 4. Elsewhere

AUTOSAR describes the same border in its application interfaces for the powertrain: torque values are exchanged between components, and the fuel quantity stays inside the engine. In an engine whose air mass sets the torque, the model
works with air and ignition angle, but the pair "forward for the set value, backward for the actual value" stays the same. The oil service functions are often not in the engine ECU at all. A central vehicle computer can calculate them from engine data on the network.

**Related**
- [01 · How to read the function map](01_how_to_read_the_map.md)
- [13 · Engine coordination and start](13_engine_coordination_and_start.md)
- [17 · Powertrain, speed and driver requests](17_powertrain_speed_and_driver_requests.md)
- [Torque coordination](../../12_Application-Software/06_Engine-Coordination/01_learning/03_torque_coordination.md)
- [Torque model](../../12_Application-Software/06_Engine-Coordination/01_learning/04_torque_model.md)
- [Engine mechanics and oil](../../12_Application-Software/06_Engine-Coordination/01_learning/06_engine_mechanics_and_oil.md)
- [Engine timers](../../12_Application-Software/06_Engine-Coordination/01_learning/07_engine_timers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
