---
id: ecu-function-map-n-07-injection-hydraulics-and-corrections
title: "Function map: injection hydraulics and corrections"
kind: concept
packages: [NeoInjHyd, NeoInjCor]
sources:
  code:
    - { package: NeoInjHyd, path: "NeoInjHyd" }
    - { package: NeoInjCor, path: "NeoInjCor" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: injection hydraulics and corrections

### Cue Column
- Which component turns a fuel mass into a time?
- Which components learn how a single injector behaves?
- What does cylinder balancing need from the crankshaft?
- Which component hands the plan to the injector driver?
- Which components work only for the workshop?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Planned injections<br/>mass and start"] --> G["Programming<br/>of the injections"]
  G --> E["Duration<br/>calculation"]
  E --> G
  G --> D["Injector<br/>driver"]
  F["Fuel data"] --> E
  Y["Physical effects<br/>waves, back pressure,<br/>cold fuel"] --> E
  I["Injector codes"] --> E
  N["Needle learning"] --> E
  W["Crankshaft<br/>speed"] --> B["Cylinder<br/>balancing"]
  B --> E
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class P,G,E,F,Y,I,N,B app
  class D,W cdd
```
*The duration calculation is the centre. Every correction ends there.*

An injector is a very fast valve. The software cannot tell it "inject this mass". It can only switch a current on for a certain time. This area calculates the time.

The same time does not always give the same mass. Three groups of effects disturb it:

1. **Physics.** The pressure in the rail and in the cylinder, the temperature of the fuel, and pressure waves from an earlier injection.
2. **The single injector.** No two injectors are equal, and each one changes with age. A code from its production describes the new part. Learning functions follow the change. They watch when the
   **needle**, the moving part that opens the holes, closes again.
3. **The cylinder.** If one combustion is weaker than the others, the crankshaft turns unevenly. **Cylinder balancing** sees this and shares out small corrections.

One component exists for almost every effect. The physics is explained in [Injection hydraulics](../../12_Application-Software/03_Fuel-and-Injection/01_learning/04_injection_hydraulics.md) and
[Injection corrections](../../12_Application-Software/03_Fuel-and-Injection/01_learning/03_injection_corrections.md). A row does not mean that a project uses the component.

#### 2. In the Reference Package

##### NeoInjHyd: from mass to time

This is the main path. `NeoInjVlv_ProgInj` and `NeoInjVlv_CalcET` exchange values in both directions.

| Component | What it does | Works with |
|---|---|---|
| `NeoInjVlv_InjRls` | Releases or blocks the injections of single cylinders | from `NeoInjCrv_ShOffTst`; to `NeoInjCrv_Co`, `NeoInjVlv_ProgInj` |
| `NeoInjVlv_ProgInj` | Programs the start of each injection and hands the plan to the driver | from `NeoInjCrv_MI1`, `NeoInjCrv_PiI`; to `NeoInjVlv_Sched` |
| `NeoInjVlv_CalcET` | Calculates how long the current for each injection stays on | from `NeoFlSply_FuDataLib`, `NeoInjHyd_NCA`; to `NeoInjVlv_ProgInj` |
| `NeoInjVlv_QntMin` | Calculates the smallest quantity that the injector can still dose | from `NeoRailP_VDCo`, `NeoInjVlv_CalcET`; to `NeoInjCrv_QntLim` |
| `NeoInjVlv_SOELib` | Calculates the smallest distance between two injections, with injector corrections | from `NeoInjHyd_CFA`, `NeoInjVlv_CfgLib`; to `NeoInjCrv_PiI` |
| `NeoInjVlv_CfgLib` | Describes the kinds of injections and offers this information to other components | to `NeoInjVlv_CalcET`, `NeoInjVlv_ProgInj`, `NeoInjVlv_SOELib` |
| `NeoInjHyd_Adpr` | Offers function interfaces for packages that use another pressure resolution | to `NeoInjCrv_QntLim` |

##### NeoInjHyd: physical effects

Most of these components stand for one effect on the injected mass.

| Component | What it does | Works with |
|---|---|---|
| `NeoInjHyd_BPP` | Corrects the duration for the pressure in the cylinder | from `NeoCpp_Init`, `NeoInjVlv_ProgInj`; to `NeoInjVlv_CalcET` |
| `NeoInjHyd_CFA` | Corrects start delay and duration for cold, thick fuel | from `NeoInjVlv_Prep`; to `NeoInjVlv_CalcET`, `NeoInjVlv_SOELib` |
| `NeoQWC_Co` | Corrects the quantity for pressure waves of earlier injections | from `NeoRailP_VDCo`, `NeoFuelT_VD`; to `NeoInjVlv_CalcET` |
| `NeoInjVlv_AddVolCor` | Offers the interface for a dynamic volume correction of the main injection | to `NeoInjVlv_CalcET` |

##### NeoInjHyd: the single injector

`NeoInjHyd_NCA` is the centre of the learning functions. It gives them the operating point and collects their results.

| Component | What it does | Works with |
|---|---|---|
| `NeoIVAdj_Co` | Reads and checks the production code of each injector | to `NeoIVAdj_CoLib` |
| `NeoIVAdj_CoLib` | Calculates corrections for each injector from its production code | from `NeoIVAdj_Co`; to `NeoInjVlv_CalcET` |
| `NeoInjHyd_NCA` | Adjusts the closing time of the injector needle and coordinates the learning | from `NeoInjVlv_MeasCoorr`; to `NeoInjVlv_CalcET`, `NeoInjHyd_VlvOpngAdpn` |
| `NeoInjHyd_NdlClsngGovr` | Contains the controller for the closing time of the needle | to `NeoInjHyd_NCA` |
| `NeoInjHyd_NTC` | Corrects the duration so that the needle turns back at the desired moment | from `NeoInjVlv_MeasCoorr`, `NeoFuelT_VD`; to `NeoInjVlv_CalcET` |
| `NeoInjHyd_VlvOpngAdpn` | Learns how the opening of the injector valve changes | from `NeoInjHyd_NCA`; to `NeoInjHyd_NCA` |
| `NeoInjHyd_PiiClsngAdpn` | Learns the closing behaviour for pilot injections | from `NeoInjHyd_NCA`; to `NeoInjHyd_NCA` |
| `NeoInjHyd_NdlRatAdpn` | Learns how the needle movement changes, for example because of deposits | from `NeoInjHyd_NCA`, `NeoGlbDa_LSum`; to `NeoInjHyd_NCA` |
| `NeoInjHyd_ResiErrAdpn` | Learns the error that remains after the other corrections | from `NeoInjHyd_NCA`; to `NeoInjHyd_NCA` |
| `NeoInjHyd_LrnNSpa` | Offers a library that stores learned values over several operating inputs | to `NeoInjHyd_VlvOpngAdpn`, `NeoInjHyd_PiiClsngAdpn` |
| `NeoInjHyd_TstrIfNca` | Connects the workshop tester with the learning of the needle | from `NeoInjHyd_NCA`; to `NeoInjHyd_NCA` |

##### NeoInjHyd: sharing out the balancing, and workshop tests

| Component | What it does | Works with |
|---|---|---|
| `NeoInjVlv_AddBal` | Shares the balancing correction of a cylinder among its injections | from `NeoFBC_Equal`, `NeoFBC_EnhdCoorr`; to `NeoInjVlv_CalcET` |
| `NeoIVPlaus_ComprTst` | Runs a workshop test that compares the compression of the cylinders | from `NeoInjSys_RunCondTst`, `NeoEpm_Spd`, `NeoEpmSeq_StateMn` |
| `NeoIVPlaus_CylChk` | Gives the workshop speed and correction values of each cylinder to find faults | from `NeoEpmCrS_Seg`, `NeoFBC_Equal` |

The folders `__NeoIVAdj`, `__NeoIVPlaus`, `__NeoInjHyd` and `__NeoQWC` hold only shared headers.

##### NeoInjCor: cylinder balancing

The package has one subject. It looks at the engine and not at the injector.

| Component | What it does | Works with |
|---|---|---|
| `NeoFBC_WheelLrn` | Prepares the engine speed and learns the errors of the toothed wheel | from `NeoEpmCrS_Seg`, `NeoFBC_WpDmdHyb`; to `NeoFBC_Equal` |
| `NeoFBC_WpDmdHyb` | Requests operating points in hybrid vehicles that help the wheel learning | from `NeoFBC_WheelLrn`; to `NeoFBC_WheelLrn` |
| `NeoFBC_Equal` | Calculates a quantity correction for each cylinder for smooth running | from `NeoFBC_WheelLrn`, `NeoInjCtl_qCo`; to `NeoInjVlv_AddBal` |
| `NeoFBC_EnhdCoorr` | Coordinates the balancing with the correction for cold fuel | from `NeoFBC_Equal`, `NeoInjHyd_CFA`; to `NeoInjVlv_AddBal` |

The folder `__NeoFBC` holds only shared headers.

#### 3. Worked Example

**Task:** the engine runs unevenly after a repair at the crankshaft. The balancing correction of one cylinder is large. Is it the injector or the measurement?

1. Open `NeoFBC_Equal`. It calculates the correction for each cylinder. This is the value that looks strange.
2. Go back to its input. `NeoFBC_WheelLrn` prepares the speed signal and learns the errors of the toothed wheel. After a repair, the learned errors may not fit any more. Check this first, because a wrong wheel value looks like a weak cylinder.
3. The crankshaft segments and their times come from `NeoEpmCrS_Seg`. If they are already uneven, the sensor or the wheel is the subject.
4. If the measurement is fine, go forward. `NeoInjVlv_AddBal` shares the correction among the injections. It reads the desired quantities from `NeoInjVlv_CalcET` and gives the shares back to it.
5. For the test in the workshop, `NeoIVPlaus_CylChk` offers the corrections from `NeoFBC_Equal` cylinder by cylinder.

The learning functions of the injector come last. The repair did not touch the injectors, so a sudden change there is less likely.

#### 4. Elsewhere
In AUTOSAR terms the area is application software that works directly in front of a complex driver, because the pulse itself needs exact timing. The learned values would be stored through the NVRAM Manager (NvM). Some systems use a pressure
sensor in each injector or in the cylinder. Then a direct measurement replaces part of the learning components, and the duration calculation stays.

**Related**
- [How to read the function map](01_how_to_read_the_map.md)
- [Injection hydraulics](../../12_Application-Software/03_Fuel-and-Injection/01_learning/04_injection_hydraulics.md)
- [Injection corrections](../../12_Application-Software/03_Fuel-and-Injection/01_learning/03_injection_corrections.md)
- [Function map: injection set points and system](06_injection_setpoints_and_system.md)
- [Function map: fuel supply](05_fuel_supply.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
