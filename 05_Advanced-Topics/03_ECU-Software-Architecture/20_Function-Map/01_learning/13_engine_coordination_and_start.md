---
id: ecu-function-map-n-13-engine-coordination-and-start
title: "Function map: engine coordination and start"
kind: concept
packages: [NeoCoEng, NeoEngStrt, NeoEngDem, NeoSysCo]
sources:
  code:
    - { package: NeoCoEng, path: "NeoCoEng" }
    - { package: NeoEngStrt, path: "NeoEngStrt" }
    - { package: NeoEngDem, path: "NeoEngDem" }
    - { package: NeoSysCo, path: "NeoSysCo" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: engine coordination and start

### Cue Column
- Which component owns the engine state, and which one adapts it for older readers?
- Which way does a wish for an operating mode take until all functions see it?
- Which components take part in a start, from the request to the end of start?
- Where do torque and speed limits of the engine itself come from?
- Which chain leads from a diagnostic monitor to the tester?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  PT["Powertrain:<br/>start or stop request"] --> SC["Start coordination"]
  SC --> ST["Start torque"]
  SC --> SE["End of start"]
  SE --> ES["Engine state"]
  PT --> ES
  SO["Shut-off<br/>coordination"] --> ES
  ES --> USE["Torque, injection,<br/>air, exhaust"]
  ST --> USE
  MW["Wishes for an<br/>operating mode"] --> OM["Mode coordinator<br/>and ramp"]
  OM --> USE
  LIM["Engine limits:<br/>torque and speed"] --> USE
  classDef app fill:#cfe8ff,color:#152f43
  class PT,SC,ST,SE,ES,SO,USE,MW,OM,LIM app
```
*Three answers go to all other functions: the engine state, the operating mode and the limits of the engine.*

An engine does not simply run or stand still. It is started, it runs by itself, it stops, and sometimes it must start again before it has stopped completely. While it runs, it can also burn its fuel in different ways, for example to
warm up the exhaust system. Nearly every function must know both facts: the **engine state** and the **operating mode**.

This area answers these questions once for everybody. It has four jobs:

1. **Coordinate** the state and the mode, and tell the powertrain what the engine needs.
2. **Start** the engine: choose the type of start, provide a start torque, release the injection, and notice when the engine runs by itself.
3. **Limit** the engine: torque and speed that the engine itself can accept.
4. **Observe** the results of diagnostic functions and prepare them for the workshop tester.

The first two jobs form a loop. The start functions report events, the state machine answers with a new state, and the start functions read this state again. The fourth job stands beside the loop. It belongs to the same area, but it has its own data flow.

#### 2. In the Reference Package

A row does not mean that a project uses the component. The software supports more variants than one vehicle has.
`NeoComScl_NetMtrx` appears often: it exchanges scaled signals with the vehicle network.

##### NeoCoEng: engine state and shut-off

One state machine, its neighbours, and values derived from the state.

| Component | What it does | Works with |
|---|---|---|
| `NeoCoEng_Mon` | Coordinates the ways to shut the engine off and reports the active ones | from `NeoCoPOM_OpMode`, to `NeoCoEng_StEng`, `NeoCnvSet_Trq2Q` |
| `NeoCoEng_StEng` | Runs the state machine of the engine and publishes the state | from `NeoEngStrt_StrtEnd`, `NeoCoEng_Mon`, to `NeoCoEng_StAdpr` |
| `NeoCoEng_StAdpr` | Translates the engine state into older signals and publishes times per state | from `NeoCoEng_StEng`, to `NeoCoEng_Mon`, `NeoActMod_Q2Trq` |
| `NeoCoEng_StEngAdd` | Adds further state information, for example a stalled engine and its running time | from `NeoCoEng_StEng`, to `NeoPtCoornSpd_CmbEng`, `NeoGlwCtl_PwrCtl` |
| `NeoCoEng_ObdSig` | Prepares engine values for on-board diagnosis, such as time since start | from `NeoEngDa_PwrEng`, to `NeoTME_ObdSig` |
| `NeoEngDa_PwrEng` | Provides reference values of the engine, such as highest torque and power | from `NeoComScl_NetMtrx`, to `NeoCoEng_ObdSig` |
| `NeoCoEng_GlbDef` | Holds definitions that the whole package shares | – |

##### NeoCoEng: wishes to the powertrain

In a hybrid vehicle another coordinator decides when the engine runs. These components tell it what the engine needs.

| Component | What it does | Works with |
|---|---|---|
| `NeoCoEng_EngDmdHybPrepn` | Collects the wishes of engine functions and prepares them for the hybrid coordination | from `NeoLub_PtnClg`, `NeoGlwCtl_ActrCtl`, to `NeoCoEng_WpDmdHyb` |
| `NeoCoEng_WpDmdHyb` | Coordinates the operating point that the engine asks for, with its torque range | from `NeoCoEng_EngDmdHybPrepn`, to `NeoComScl_NetMtrx` |
| `NeoCoEng_StrtDes` | Reports the wish of the engine to be started | from `NeoCoEng_EngDmdHybPrepn`, to `NeoComScl_NetMtrx` |
| `NeoCoEng_StrtEnbl` | Reports whether the engine is able to start | to `NeoComScl_NetMtrx` |
| `NeoCoEng_StopEnbl` | Reports whether an automatic stop is acceptable for the engine | from `NeoCoEng_EngDmdHybPrepn`, to `NeoComScl_NetMtrx` |

##### NeoCoEng: operating mode

The chain collects, decides and switches. Two time bases take part: a fixed time and the rotation of the crankshaft.

| Component | What it does | Works with |
|---|---|---|
| `NeoCoEOM_Trans` | Collects the wishes for an operating mode and their ramp times | from `NeoCoEng_StAdpr`, to `NeoCoEOM_Co`, `NeoCoEOM_SwtTSync` |
| `NeoCoEOM_Co` | Selects one operating mode from all collected wishes | from `NeoCoEOM_Trans`, to `NeoCoEOM_SwtTSync` |
| `NeoCoEOM_SwtTSync` | Carries out the mode change in a fixed time grid | from `NeoCoEOM_Co`, to `NeoCoEOM_RmpCalc`, `NeoInjCrv_Co` |
| `NeoCoEOM_SwtNSync` | Calls the ramp calculation in step with the engine rotation | from `NeoCoEOM_SwtTSync` |
| `NeoCoEOM_RmpCalc` | Calculates the central ramp with which all functions blend between two modes | from `NeoCoEOM_SwtTSync`, to `NeoPhyMod_CalcCor`, `NeoInjCrv_MI1` |
| `NeoCoEOM_Lib` | Offers functions to compare modes and to blend values between them | to `NeoInjCrv_Co`, `NeoPhyMod_CalcCor` |
| `NeoCoEOM_Vld2Lcy` | Translates mode and ramp time into older signals | from `NeoCoEOM_RmpCalc`, `NeoCoEOM_SwtTSync` |

Header-only components of the package are `NeoCoEOM_Conf` (codes of the modes), `__NeoCoEOM` and `__NeoCoEng`.

##### NeoEngStrt: engine start

The first table follows a start in time.

| Component | What it does | Works with |
|---|---|---|
| `NeoEngStrt_StrtSysRels` | Combines releases of the systems involved and provides the temperatures for the start | from `NeoCEngDsT_VD`, `NeoTiOff_VdTiEngOff`, to `NeoEngStrt_StrtCoor` |
| `NeoEngStrt_StrtCoorCust` | Offers additional, project-specific types of start to the coordinator | from `NeoCoPOM_OpMode`, to `NeoEngStrt_StrtCoor` |
| `NeoEngStrt_StrtCoor` | Coordinates the start: recognises the situation and selects the type of start | from `NeoCoPOM_OpMode`, to `NeoEngStrt_StrtEnd`, `NeoStSys_StrtBas` |
| `NeoEngStrt_Strt` | Prepares the start and triggers the restart task | from `NeoEngStrt_StrtCoor`, to `NeoCoEng_StEng` |
| `NeoEngStrt_SpExtStrtTq` | Calculates the supporting torque that is requested for the start | from `NeoEngStrt_StrtCoor`, to `NeoComScl_NetMtrx` |
| `NeoEngStrt_InjProhb` | Holds the injection back during the start until it is released | from `NeoEngStrt_StrtCoor`, to `NeoStSys_StrtRmp` |
| `NeoStSys_StrtBas` | Calculates the basic torque for the start from temperature and speed | from `NeoEngStrt_StrtSysRels`, to `NeoStSys_StrtRmp` |
| `NeoStSys_StrtRmp` | Shapes the start torque over time and hands it to the torque path | from `NeoStSys_StrtBas`, to `NeoPthSet_TrqCalc`, `NeoCnvSet_Trq2Q` |
| `NeoEngStrt_StrtEnd` | Detects that the engine runs by its own power | from `NeoEpm_Spd`, to `NeoCoEng_StEng`, `NeoCoPOM_OpMode` |
| `NeoEngStrt_Stop` | Selects the strategy for a restart while the engine is stopping | from `NeoCoPOM_OpMode`, to `NeoCoEng_StEng` |
| `NeoEngStrt_DmdHybStgyWrmUp` | Asks a hybrid powertrain to shift the engine load during warm-up | from `NeoEngStrt_StrtCoor`, to `NeoCoEng_EngDmdHybPrepn` |
| `NeoEngStrt_Vld2Lcy` | Translates start state and start type into older signals | from `NeoEngStrt_StrtEnd`, to `NeoFlSys_FlCons` |

`__NeoEngStrt` holds the shared header only.

##### NeoEngDem: limits of the engine

| Component | What it does | Works with |
|---|---|---|
| `NeoEngReq_SmkLimCalc` | Converts the smoke limit of the fuel quantity into a torque limit | from `NeoSmkLim_InjMassLim`, `NeoPhyMod_CalcCor`, to `NeoPSC_Co` |
| `NeoEngReq_SoftShOff` | Provides a falling torque limit for a smooth engine stop | from `NeoCoEng_Mon`, to `NeoPthSet_TrqCalc` |
| `NeoEngReq_TPMod` | Provides torque and speed limits for special modes of the vehicle | from `NeoPT_SetData`, `NeoVehV_VD`, to `NeoBasSvrAppl_Ifc` |
| `NeoHLSDem_NMaxEng` | Provides the highest speed that the engine itself accepts | to `NeoHLSDem_NMaxPTCoord` |
| `NeoEngPrt_OvrSpd` | Checks the engine speed as part of the engine protection | from `NeoEpm_Spd` |
| `NeoEngPrt_OvrSpdMon` | Belongs to the protection of the engine against excessive speed | from `NeoEpm_Spd`, `NeoCoETS_TrqCalc` |

`__NeoEngDem` holds shared headers only.

##### NeoSysCo: observer for diagnosis

The first group collects results of monitors. The second group evaluates them over many drives.

| Component | What it does | Works with |
|---|---|---|
| `NeoSysDiag_ObdObsvrAdpMod6` | Reads stored test results of monitors and passes them to the observer | to `NeoSysDiag_ObdObsvr` |
| `NeoSysDiag_ObdObsvr` | Collects results of monitors on one common scale and stores them | to `NeoSysOba_Adpr`, `NeoSysDiag_ObdObsvrStc`, `NeoEcuDiagAppl_DID` |
| `NeoSysDiag_ObdObsvrStc` | Keeps statistics about the observed results for the tester | from `NeoSysDiag_ObdObsvr`, to `NeoEcuDiagAppl_DID` |
| `NeoSysDiag_MCSP` | Prepares a common status of several controllers for the tester | from `NeoFBC_Equal`, `NeoPosMCCtl_Gov`, `NeoTrqInrCtl_Gov` |
| `NeoSysOba_Adpr` | Takes results of the observer over into the long-term analysis | from `NeoSysDiag_ObdObsvr`, to `NeoSysOba_Cfg` |
| `NeoSysOba_Cfg` | Assigns the results to the channels of the analysis | from `NeoSysOba_Adpr`, to `NeoSysOba_Mem`, `NeoSysOba_Calcn` |
| `NeoSysOba_Mem` | Stores the values of past drives | from `NeoSysOba_Cfg`, to `NeoSysOba_StepStc` |
| `NeoSysOba_StepStc` | Calculates statistics over the stored values | from `NeoSysOba_Mem`, to `NeoSysOba_Calcn` |
| `NeoSysOba_Calcn` | Evaluates the statistics and sorts the results | from `NeoSysOba_StepStc`, to `NeoSysOba_TstrIf` |
| `NeoSysOba_TstrIf` | Prepares the results of the analysis for the tester | from `NeoSysOba_Calcn`, to `NeoBasSvrAppl_Sig` |

`__NeoSysDiag` holds shared headers only.

#### 3. Worked Example

**Task:** the engine already runs by itself, but other functions still see the state "starting".

1. Begin at the owner of the state, `NeoCoEng_StEng`. It gets the event "end of start" from `NeoEngStrt_StrtEnd`.
2. If the event is there and the state is correct, the fault lies behind the state machine. A reader of the older signal gets it from `NeoCoEng_StAdpr`, so this is the next component.
3. If the event is missing, open `NeoEngStrt_StrtEnd` and look at its inputs. The speed comes from `NeoEpm_Spd`, the type of start from `NeoEngStrt_StrtCoor`, and the temperature from `NeoEngStrt_StrtSysRels`.
4. If only the temperature is wrong, go one step further back to `NeoCEngDsT_VD`.

The order is important. The state machine only reacts to events. Whoever changes the state machine to repair a wrong temperature hides the cause and changes the behaviour for every reader of the state.

#### 4. Elsewhere

In AUTOSAR terms the engine state and the operating mode could be mode declaration groups. One software component would be the mode manager, and the RTE could start or block runnables on a mode change. Here both are ordinary messages that
each reader compares itself. A central vehicle computer goes one step further: it decides about start and stop, and the engine ECU only reports what it wants and what it is able to do.

**Related**
- [01 · How to read the function map](01_how_to_read_the_map.md)
- [14 · Torque and engine values](14_torque_and_engine_values.md)
- [17 · Powertrain, speed and driver requests](17_powertrain_speed_and_driver_requests.md)
- [Engine coordinator](../../12_Application-Software/06_Engine-Coordination/01_learning/01_engine_coordinator.md)
- [Engine start](../../12_Application-Software/06_Engine-Coordination/01_learning/05_engine_start.md)
- [System observer](../../12_Application-Software/08_System-Diagnosis/01_learning/01_system_observer.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
