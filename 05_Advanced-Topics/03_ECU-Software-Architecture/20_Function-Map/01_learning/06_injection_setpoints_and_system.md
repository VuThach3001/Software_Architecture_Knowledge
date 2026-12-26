---
id: ecu-function-map-n-06-injection-setpoints-and-system
title: "Function map: injection set points and system"
kind: concept
packages: [NeoInjSet, NeoInjSys]
sources:
  code:
    - { package: NeoInjSet, path: "NeoInjSet" }
    - { package: NeoInjSys, path: "NeoInjSys" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: injection set points and system

### Cue Column
- Which component decides which injections exist?
- What is the difference between the endings `Set`, `Cor` and `AddCor`?
- Where do set points become the injections of one combustion?
- Which component adds up all injected fuel?
- Which component gives the total quantity that the engine torque needs?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Torque model"] --> Q["Quantity<br/>coordination"]
  C["Injection coordinator<br/>pattern"] --> S["Set points of<br/>each injection"]
  K["Corrections"] --> S
  S --> P["Pilot<br/>injections"]
  S --> M["Main<br/>injection"]
  S --> N["Post<br/>injections"]
  Q --> M
  P --> M
  P --> H
  M --> L["Quantity<br/>limitation"]
  N --> L
  L --> H["Injection<br/>hydraulics"]
  L --> B["Sum of the<br/>quantities"]
  classDef app fill:#cfe8ff,color:#152f43
  class T,Q,C,S,K,P,M,N,L,H,B app
```
*The torque gives the quantity, the coordinator gives the pattern. Both meet at the single injections.*

A diesel engine injects the fuel of one combustion in several parts. Small **pilot injections** come first and make the combustion softer. The **main injection** gives most of the torque. **Post
injections** come after it. Late ones hardly give torque, but they change the exhaust gas, for example its temperature.

For each part the software needs a **quantity** and a **start**. This area answers three questions:

1. **Which injections exist?** The injection coordinator chooses the pattern.
2. **Which values are desired?** Base values come from maps. Corrections adapt them to the environment.
3. **What does this combustion get?** The system components combine pattern, set points and torque demand, and keep the quantities within their limits.

The result is still a plan in fuel mass and crank angle. The next area turns it into a time for the injector: [injection hydraulics and corrections](07_injection_hydraulics_and_corrections.md).
A row does not mean that a project uses the component.

#### 2. In the Reference Package

##### NeoInjSet: pattern, shared inputs and libraries

These components serve all kinds of injections.

| Component | What it does | Works with |
|---|---|---|
| `NeoInjSys_Co` | Selects the engine and air temperatures that the injection functions use | from `NeoEngDa_TEng`, `NeoAirSys_AirTemp`; to `NeoInjCrv_Co` |
| `NeoInjCrv_Co` | Coordinates the injection pattern: which injections belong to a combustion | from `NeoCoEOM_RmpCalc`; to `NeoInjCrv_MI1`, `NeoInjCrv_PiI` |
| `NeoInjCrv_CoAddCor` | Adds further corrections to the choice of the injection pattern | from `NeoInjSys_Co`; to `NeoInjCrv_Co` |
| `NeoInjSys_CorLib` | Offers the calculation of environment corrections to all correction components | from `NeoInjSys_Co`; to `NeoInjCrv_MI1Cor`, `NeoInjCrv_PiICor` |
| `NeoInjCrv_InjLib` | Calculates the pause that two injections need between them | from `NeoEpm_Spd`; to `NeoInjCrv_PiI` |

##### NeoInjSet: set points of pilot and main injection

The endings repeat: `Set` holds base values, `Cor` corrects for the environment, `AddCor` adds further corrections.

| Component | What it does | Works with |
|---|---|---|
| `NeoInjCrv_PiISet` | Calculates the desired quantities and starts of the pilot injections | from `NeoPthSet_TrqCalc`, `NeoRailP_VDCo`; to `NeoInjCrv_PiI` |
| `NeoInjCrv_PiICor` | Corrects the pilot injections for air pressure and temperatures | from `NeoInjCrv_Co`, `NeoInjSys_Co`; to `NeoInjCrv_PiISet` |
| `NeoInjCrv_PiIAddCor` | Adds further corrections to the pilot injections, for example after the start | from `NeoInjCrv_Co`; to `NeoInjCrv_PiISet`, `NeoInjCrv_PiI` |
| `NeoInjCrv_MI1Set` | Calculates the base angle at which the main injection starts | from `NeoPthSet_TrqCalc`, `NeoInjCrv_Co`; to `NeoInjCrv_MI1` |
| `NeoInjCrv_MI1Cor` | Corrects the start of the main injection for air pressure and temperatures | from `NeoInjCrv_Co`, `NeoInjSys_Co`; to `NeoInjCrv_MI1` |
| `NeoInjCrv_MI1AddCor` | Adds further corrections to the start of the main injection | from `NeoInjSys_Co`, `NeoCEngDsT_VD`; to `NeoInjCrv_MI1` |
| `NeoInjCrv_RateRednIndcrCorrn` | Corrects the start of the main injection for a reduced injection rate | from `NeoInjVlv_CalcET`, `NeoPthSet_TrqCalc`; to `NeoInjCrv_MI1` |

##### NeoInjSet: set points of the post injections

The same three steps exist for each kind of post injection. Some neighbours belong to the exhaust system.

| Component | What it does | Works with |
|---|---|---|
| `NeoInjCrv_PoI1Set` | Calculates the desired quantity and start of the first post injection | from `NeoInjCrv_Co`, `NeoPthSet_TrqCalc`; to `NeoInjCrv_PoI1` |
| `NeoInjCrv_PoI1Cor` | Corrects the first post injection for air pressure and temperatures | from `NeoInjCrv_Co`, `NeoInjSys_Co`; to `NeoInjCrv_PoI1` |
| `NeoInjCrv_PoI1AddCor` | Adds further corrections to the first post injection | from `NeoInjCrv_MI1`, `NeoInjCrv_QntLim`; to `NeoInjCrv_PoI1Set` |
| `NeoInjCrv_PoI2Set` | Calculates the desired quantity and start of the second post injection | from `NeoInjCrv_Co`, `NeoInjCrv_PoI2Cor`; to `NeoInjCrv_PoI2` |
| `NeoInjCrv_PoI2Cor` | Corrects the second post injection for air pressure and temperatures | from `NeoInjSys_Co`; to `NeoInjCrv_PoI2`, `NeoInjCrv_PoI2Set` |
| `NeoInjCrv_PoI2AddCor` | Adds further corrections to the second post injection, for example from exhaust temperature control | from `NeoETCtl_Coorr`, `NeoInjCrv_PoI2Cor`; to `NeoInjCrv_PoI2` |
| `NeoInjCrv_PoI3Set` | Calculates the desired quantity and start of the third post injection | from `NeoInjCrv_Co`, `NeoInjCrv_PoI3Cor`; to `NeoInjCrv_PoI3` |
| `NeoInjCrv_PoI3Cor` | Corrects the third post injection for air pressure and temperatures | from `NeoInjSys_Co`; to `NeoInjCrv_PoI3`, `NeoInjCrv_PoI3Set` |
| `NeoInjCrv_PoI3AddCor` | Adds further corrections to the third post injection, for example from exhaust temperature control | from `NeoETCtl_Coorr`, `NeoInjCrv_PoI3Cor`; to `NeoInjCrv_PoI3` |

The folders `__NeoEnerSp` and `__NeoInjSet` hold only shared headers.

##### NeoInjSys: from the demand to the single injections

Here the quantity of the torque model meets the set points.

| Component | What it does | Works with |
|---|---|---|
| `NeoInjCtl_qCo` | Coordinates the fuel quantity that the engine torque needs | from `NeoCnvSet_Trq2Q`; to `NeoInjCrv_MI1`, `NeoFlSys_FlDem` |
| `NeoInjCrv_PiI` | Forms the final quantity and start of each pilot injection | from `NeoInjCrv_Co`; to `NeoInjCrv_MI1`, `NeoInjVlv_ProgInj` |
| `NeoInjCrv_MI1` | Forms the start and quantity of the main injection | from `NeoInjCtl_qCo`, `NeoInjCrv_MI1Cor`; to `NeoInjVlv_ProgInj` |
| `NeoInjCrv_MI1CSCCor` | Calculates the corrections of the combustion control for the main injection | from `NeoPosMCCtl_Gov`; to `NeoInjCrv_MI1`, `NeoTrqInrCtl_Gov` |
| `NeoInjCrv_PoILib` | Offers shared calculations for all post injections | from `NeoInjCrv_MI1`, `NeoInjCrv_QntLim`; to `NeoInjCrv_PoI2` |
| `NeoInjCrv_PoI1` | Forms the quantity and start of the first post injection | from `NeoInjCrv_MI1`, `NeoInjCrv_Co`; to `NeoInjVlv_ProgInj` |
| `NeoInjCrv_PoI2` | Forms the quantity and start of the second post injection | from `NeoInjCrv_PoI2Cor`; to `NeoInjCrv_QntLim`, `NeoInjVlv_ProgInj` |
| `NeoInjCrv_PoI3` | Forms the quantity and start of the third post injection | from `NeoInjCrv_PoI3Cor`; to `NeoInjCrv_QntLim`, `NeoInjVlv_ProgInj` |
| `NeoInjCrv_QntLim` | Limits the quantities of the main and post injections | from `NeoInjCrv_MI1`, `NeoInjCrv_PoI2`; to `NeoInjSys_CtlQnt` |
| `NeoInjSys_CtlQnt` | Adds up the injected quantities for all functions that need a total | from `NeoInjCrv_QntLim`, `NeoInjCrv_PiI`; to `NeoFlSys_FlCons` |

##### NeoInjSys: monitoring and workshop

| Component | What it does | Works with |
|---|---|---|
| `NeoInjCtl_Mon` | Belongs to the monitoring of the injection quantity | from `NeoInjCtl_qCo`, `NeoEpm_Spd` |
| `NeoInjUn_StrtTst` | Collects reasons in the injection system why the engine does not start | from `NeoEpm_OpMode`, `NeoStrt_VDModel`, `NeoCoEng_Mon` |
| `NeoInjSys_RunCondTst` | Checks whether the vehicle is in a suitable state for workshop tests | from `NeoVehV_VD`; to `NeoRail_HiPresTst`, `NeoHPUn_DlvRateTest` |
| `NeoInjCrv_ShOffTst` | Runs a workshop test that switches off injections of single cylinders | to `NeoInjVlv_InjRls` |
| `NeoInjCrv_SwtInhCorFuncTst` | Runs a workshop test that switches off chosen correction functions | to `NeoDFC` |

The folders `__NeoInjCrv`, `__NeoInjCtl`, `__NeoInjSys` and `__NeoInjUn` hold only shared headers.

#### 3. Worked Example

**Task:** with a cold engine, the main injection starts at an unexpected angle. The warm engine is fine. Where do you look?

1. Open `NeoInjCrv_MI1`. It forms the final start angle, so here you see the total and its parts.
2. The fault depends on temperature, so the correction is the first suspect. It comes from `NeoInjCrv_MI1Cor`.
3. This component does not read a sensor. It gets the temperatures from `NeoInjSys_Co`, which selects them for all injections, and the number of the operating mode from `NeoInjCrv_Co`.
4. If the temperature is wrong, go one step further back to `NeoEngDa_TEng`. Then the pilot injections are probably wrong too, because `NeoInjCrv_PiICor` reads the same selected value.
5. If the angle is right in `NeoInjCrv_MI1`, go forward to `NeoInjVlv_ProgInj`, which hands the start to the injector driver.

Step 4 shows a useful trick: a second reader of the same value tells you if the source or the calculation is wrong.

#### 4. Elsewhere
In an AUTOSAR design each row could be a runnable or a small software component, and the pattern would be a value on a port that all others read. The AUTOSAR application interfaces for the powertrain do not describe single injections,
so every supplier divides this area in its own way. A small engine controller with one injection per combustion needs only the quantity coordination, one set point and one limitation.

**Related**
- [How to read the function map](01_how_to_read_the_map.md)
- [Injection set points](../../12_Application-Software/03_Fuel-and-Injection/01_learning/02_injection_setpoints.md)
- [Injection system pulses](../../12_Application-Software/03_Fuel-and-Injection/01_learning/01_injection_system_pulses.md)
- [Function map: injection hydraulics and corrections](07_injection_hydraulics_and_corrections.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
