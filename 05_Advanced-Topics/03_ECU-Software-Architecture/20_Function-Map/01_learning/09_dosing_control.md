---
id: ecu-function-map-n-09-dosing-control
title: Dosing control
kind: concept
packages: [NeoDnoxCtl]
sources:
  code:
    - { package: NeoDnoxCtl, path: "NeoDnoxCtl" }
status: reviewed
---

# Cornell Notes

## Topic: Dosing control

### Cue Column
- Which component decides about the state of the whole dosing system?
- How does a wanted quantity become an opening time of the valve?
- Who regulates the pressure of the liquid?
- Why is there one component for each system state?
- Which components belong only to the workshop?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  IFC["Interfaces:<br/>outside values"] --> STA["System states"]
  STA --> PRS["Pressure and<br/>pumps"]
  STA --> QTY["Dosing<br/>quantity"]
  WSH["Workshop<br/>tests"] --> QTY
  HOT["Valve temperature<br/>and protection"] --> QTY
  QTY --> DRV["Valve driver"]
  PRS --> PMP["Pump driver"]
  DRV --> FB["Feedback and<br/>adjustment"]
  FB --> QTY
  FB --> PRS
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class IFC,STA,PRS,QTY,WSH,HOT,FB app
  class DRV,PMP cdd
```
*The state decides what the pump and the valve should do. The quantity becomes an opening time, and the feedback corrects quantity and pressure.*

An SCR catalyst needs ammonia to turn nitrogen oxides into harmless nitrogen and water. The ammonia comes from a water solution of urea, which a small valve sprays into the hot exhaust gas.
Between the tank and the valve there is a small hydraulic system: a pump, a line under pressure, a valve, and a way to empty the line again.

The dosing control runs this system. It has four jobs:

1. **State.** The system has to be filled, brought to pressure, used, and emptied. One component decides about the state.
2. **Pressure.** The pump keeps the liquid at the desired pressure.
3. **Quantity.** A wanted mass flow becomes an opening time of the valve.
4. **Temperature.** The valve sits at a hot place, so its temperature is estimated and it is protected.

How the wanted quantity itself is found is not part of this area. The chemistry and a calculated example are in
[Dosing control](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/08_dosing_control.md). The heaters, the sensors and the diagnosis are in [note 10](10_dosing_supply_heating_and_devices.md).
This is an emission function, so the map stops at purpose and data flow.

#### 2. In the Reference Package

##### NeoDnoxCtl: interfaces of the package
A row does not mean that a project uses the component. The software supports several kinds of dosing systems.
One small component that records status values for the emission law is not listed.

| Component | What it does | Works with |
|---|---|---|
| `NeoDnoxCtl_Ifc` | Collects outside values and settings for all functions of the package | from `NeoEnvP_VD`, `NeoTiOff_VdTiEngOff`, to `NeoCoSCR_Main` |
| `NeoDnoxCtl_ColdWrmStrtDetn` | Tells the other functions whether the start is cold or warm | from `NeoCEngDsT_VD`, `NeoEnvT_VD`, to `NeoUHC_HydRels` |
| `NeoDnoxCtl_CmpbltyIf` | Offers the status of the dosing system through a compatibility interface | from `NeoCoSCR_Main`, `NeoUHC_Ifc` |
| `NeoDnoxHsi_If` | Shares information about the hydraulic system with the other functions | from `NeoCoSCR_Main`, to `NeoPFC_Main`, `NeoSCRMon_Idle` |
| `NeoDnoxHsi_P` | Provides the pressure that acts across the dosing valve | from `NeoUrPSnsr_If`, `NeoDnoxCtl_Ifc`, to `NeoDnoxHsi_FlowRate` |
| `NeoDnoxHsi_FlowRate` | Calculates how much liquid flows through the valve and the pump | from `NeoDnoxHsi_P`, `NeoUDC_TMdlDosVlv`, to `NeoUDC_MetCtrl` |
| `NeoUDC_RednAgtDens` | Calculates the density of the urea solution from its temperature | to `NeoDnoxHsi_FlowRate` |

`__NeoDnoxCtl`, `__NeoSCRMon` and `__NeoUDC` hold only shared headers.

##### NeoDnoxCtl: system states
`NeoCoSCR_Main` is the state machine. The components with `NeoSCRMon` in the name do not switch the state themselves. Each looks at one state and reports to the state machine.

| Component | What it does | Works with |
|---|---|---|
| `NeoCoSCR_Main` | Coordinates the states of the hydraulic system and the changes between them | from `NeoSCRMon_Idle`, `NeoSCRMon_MetMod`, to `NeoPFC_Main` |
| `NeoSCRMon_IFC` | Provides status values that do not belong to a single state | from `NeoCoSCR_Main`, to `NeoSCRMon_Idle`, `NeoSCRMon_PPrepn` |
| `NeoSCRMon_Ini` | Evaluates the first state after the start of the system | from `NeoUHC_SnsrInfo`, to `NeoCoSCR_Main` |
| `NeoSCRMon_FirstFillg` | Evaluates the state in which an empty system is filled | from `NeoUrPSnsr_If`, to `NeoCoSCR_Main` |
| `NeoSCRMon_Idle` | Evaluates the waiting state before the pump builds up pressure | from `NeoUHC_HydRels`, `NeoSCRMon_IFC`, to `NeoCoSCR_Main` |
| `NeoSCRMon_PPrepn` | Evaluates the state in which the pressure is built up | from `NeoUrPSnsr_If`, `NeoPFC_GasDetn`, to `NeoCoSCR_Main` |
| `NeoSCRMon_MetMod` | Evaluates the state in which the system can dose | from `NeoSCRMon_IFC`, to `NeoCoSCR_Main`, `NeoPFC_If` |
| `NeoSCRMon_Purg` | Evaluates the state in which the lines are flushed | from `NeoDnoxHsi_If`, `NeoUrPSnsr_If`, to `NeoCoSCR_Main` |
| `NeoSCRMon_PRedn` | Evaluates the state in which the pressure is reduced | from `NeoUrPSnsr_If`, to `NeoCoSCR_Main` |
| `NeoSCRMon_Shdwn` | Evaluates the state in which the system is emptied and stopped | from `NeoUDC_Main`, to `NeoCoSCR_Main` |
| `NeoSCRMon_ShdwnFinshd` | Evaluates the last state, when the shutdown is complete | from `NeoSCRMon_IFC`, to `NeoCoSCR_Main` |

##### NeoDnoxCtl: pressure and pumps

| Component | What it does | Works with |
|---|---|---|
| `NeoPFC_Main` | Chooses the operating mode of the supply pump for each state | from `NeoCoSCR_Main`, `NeoPFC_PGovr`, to `NeoUrSolnPmp_Mai` |
| `NeoPFC_PGovr` | Regulates the pressure of the liquid while the system doses | from `NeoUrPSnsr_If`, `NeoUDC_QntyFb`, to `NeoPFC_Main` |
| `NeoPFC_If` | Exchanges values between pump control, pump driver and dosing quantity | from `NeoUrPSnsr_If`, to `NeoUrSolnPmp_Mai`, `NeoUDC_MetCtrl` |
| `NeoPFC_GasDetn` | Provides information about gas in the liquid line | from `NeoCoornMet_SysAdjmt`, to `NeoSCRMon_PPrepn` |
| `NeoBFP_Main` | Calculates the drive of the pump that returns liquid to the tank | from `NeoCoSCR_Main`, `NeoPFC_Main`, to `NeoUHC_Ifc` |

##### NeoDnoxCtl: dosing quantity
The software can serve more than one valve. For a further valve some jobs have a component of their own.

| Component | What it does | Works with |
|---|---|---|
| `NeoUDC_QntIfc` | Forms the requested mass flow of urea solution for the dosing valve | from `NeoUDC_CoPr`, `NeoSCRETC_DosAccy`, to `NeoUDC_MetCtrl` |
| `NeoUDC_QntIfcDosVlv2` | Forms the requested mass flow for a further dosing valve | from `NeoUDC_CoPr`, `NeoSCRETC_DosAccy`, to `NeoUDC_MetCtrl` |
| `NeoUDC_MetCtrl` | Divides the requested mass flow into single injections with an opening time | from `NeoUDC_QntIfc`, `NeoCoornMet_SysAdjmt`, to `NeoUDC_Main` |
| `NeoUDC_Main` | Sends opening time and valve mode for the current state to the driver | from `NeoUDC_MetCtrl`, `NeoCoSCR_Main`, to `NeoSCRMon_Shdwn` |
| `NeoUDC_QntyFb` | Calculates the quantity that was really dosed, as feedback | from `NeoCoornMet_SysAdjmt`, to `NeoUDC_MetCtrl`, `NeoPFC_PGovr` |
| `NeoCoornMet_SysAdjmt` | Calculates factors that adjust pump and valves to each other | from `NeoUDC_QntyFb`, `NeoUrPSnsr_If`, to `NeoUDC_MetCtrl` |
| `NeoCoornMet_TestInj` | Coordinates test injections in systems with more than one valve | from `NeoUDC_QntyFb`, to `NeoUDC_MetCtrl`, `NeoPFC_PGovr` |

##### NeoDnoxCtl: valve temperature and protection

| Component | What it does | Works with |
|---|---|---|
| `NeoUDC_TMdlDosVlv` | Estimates the temperature at the tip of the dosing valve | from `NeoExhMod_Co`, `NeoCEngDsT_VD`, to `NeoUDC_CoPr` |
| `NeoUDC_TMdlDosVlv2` | Estimates the tip temperature of a further dosing valve | from `NeoExhMod_Co`, `NeoCEngDsT_VD`, to `NeoUDC_CoPr` |
| `NeoUDC_CoolgVlv` | Calculates values for the cooling of the dosing valves | from `NeoUDC_TMdlDosVlv`, `NeoExhMod_Co`, to `NeoUDC_CoPr` |
| `NeoUDC_CoPr` | Provides the request of the heat protection for the dosing valves | from `NeoUDC_TMdlDosVlv`, `NeoUDC_CoolgVlv`, to `NeoUDC_QntIfc` |
| `NeoUDC_DiagActvn` | Coordinates how the dosing valves are operated for a diagnosis | from `NeoCoSCR_Main`, to `NeoUDC_Main`, `NeoSCRMon_Idle` |

##### NeoDnoxCtl: tests for the workshop
A diagnostic tester starts these routines. They read the state of the system and give a result.

| Component | What it does | Works with |
|---|---|---|
| `NeoSCRETC_FirstFillg` | Runs the workshop test that fills the system for the first time | from `NeoSCRMon_FirstFillg`, `NeoCoSCR_Main` |
| `NeoSCRETC_PPrepn` | Runs the workshop test for the pressure build-up | from `NeoSCRMon_PPrepn`, `NeoCoSCR_Main` |
| `NeoSCRETC_DosAccy` | Runs the workshop test for the accuracy of the dosing | from `NeoSCRMon_MetMod`, to `NeoUDC_QntIfc` |
| `NeoSCRETC_Empty` | Runs the workshop test that empties the system | from `NeoSCRMon_Shdwn`, `NeoUrPSnsr_If` |

#### 3. Worked Example

**Task:** the opening time of the dosing valve looks too long. Is the request wrong, or the calculation behind it?

1. `NeoUDC_Main` sends the opening time to the valve driver, so it is the end of the chain. The map says: from `NeoUDC_MetCtrl`.
2. `NeoUDC_MetCtrl` has two important sources. `NeoUDC_QntIfc` gives the requested mass flow. If it is already too high, go on there: the row also names the heat protection and the workshop test as sources.
3. If the request is right, look at the adjustment factor from `NeoCoornMet_SysAdjmt`.
4. The factor depends on the pressure. Its source is `NeoUrPSnsr_If`, the interface of the pressure sensor in [note 10](10_dosing_supply_heating_and_devices.md). The pressure also reaches the calculation through
   `NeoDnoxHsi_P` and `NeoDnoxHsi_FlowRate`. A wrong pressure can therefore look like a wrong opening time.
5. Last, `NeoUDC_QntyFb` tells you what was really dosed. This shows whether the valve followed the request.

One look at the request in step 2 divides the search into two halves.

#### 4. Elsewhere
In an AUTOSAR design the state machine would be one software component, and the states would reach the others through a mode or a sender-receiver port. The valve and the pump need exact timing, so they belong to a
complex driver. Machines that dose liquids in a factory have the same split: a sequence control on top, and below it pressure, quantity and temperature.

**Related**
- [How to read the function map](01_how_to_read_the_map.md)
- [Dosing supply, heating and devices](10_dosing_supply_heating_and_devices.md)
- [Exhaust model, exhaust temperature and catalysts](08_exhaust_model_temperature_and_catalysts.md)
- [Package Atlas: NeoDnoxCtl](../../18_Package-Atlas/04_Exhaust-System/01_learning/01_NeoDnoxCtl.md)
- [Complex drivers](../../11_Basic-Software/12_Complex-Drivers/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
