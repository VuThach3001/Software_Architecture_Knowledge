---
id: ecu-function-map-n-10-dosing-supply-heating-and-devices
title: Dosing supply, heating and devices
kind: concept
packages: [NeoDnoxCtl, NeoSCRDev, NeoIndcMngt, NeoEGTaDet]
sources:
  code:
    - { package: NeoDnoxCtl, path: "NeoDnoxCtl" }
    - { package: NeoSCRDev, path: "NeoSCRDev" }
    - { package: NeoIndcMngt, path: "NeoIndcMngt" }
    - { package: NeoEGTaDet, path: "NeoEGTaDet" }
status: reviewed
---

# Cornell Notes

## Topic: Dosing supply, heating and devices

### Cue Column
- Why does a dosing system need heaters?
- How does a heating wish reach the electrical heater?
- Which component gives the pressure of the urea solution to all readers?
- Which three values does the sensor in the tank deliver?
- What does a component with SCRPOD in the name do?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  TNK["Tank sensor"] --> INF["Values for<br/>the heating"]
  PRS["Pressure sensor"] --> INF
  INF --> WSH["Heating wish for<br/>tank, line, pump"]
  WSH --> PWR["Power<br/>management"]
  PWR --> SEQ["Heater<br/>sequence"]
  SEQ --> DEV["Heater drivers"]
  PRS --> CTL["Dosing control<br/>note 09"]
  TNK --> CTL
  DEV --> DIA["Diagnosis"]
  PRS --> DIA
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  class INF,WSH,PWR,CTL app
  class TNK,PRS,SEQ,DEV ecu
  class DIA svc
```
*Two sensors describe the liquid. The heating functions turn this into a wish, and the devices turn the wish into electrical power.*

The urea solution for the SCR catalyst is mostly water. In a cold winter it freezes in the tank and in the line. A frozen liquid cannot be pumped, so the system needs **heaters**.

This area is the part of the dosing system around the dosing itself:

1. **Sensors.** One sensor in the tank delivers level, temperature and concentration. Another one measures the pressure in the supply line.
2. **Heating.** Functions decide which part needs heat, share the electrical power, and drive the heaters.
3. **Diagnosis.** One component for each subject checks a pump, a valve, a heater or a sensor.
4. **Emission law.** Two small packages belong to the inducement and to the tampering detection. The map names only their subject.

States, pressure and quantity are in [note 09](09_dosing_control.md). Background about the devices is in
[Exhaust devices](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/03_exhaust_devices.md). These are emission functions, so the map stops at purpose and data flow.

#### 2. In the Reference Package

A row does not mean that a project uses the component. The software supports several kinds of dosing systems.

##### NeoSCRDev: sensors of the urea system
The endings show the layer: the driver (Dd) reads the raw value, and the virtual device (Vd) offers the checked value.

| Component | What it does | Works with |
|---|---|---|
| `NeoUrTLCSnsr_Dd` | Reads the raw values of the combined sensor in the tank | to `NeoUrTLCSnsr_Vd` |
| `NeoUrTLCSnsr_Vd` | Provides level, temperature and concentration of the solution in the tank | from `NeoUrTLCSnsr_Dd`, to `NeoUHC_SnsrInfo`, `NeoSCRCtl_PID9B` |
| `NeoUrTLCSnsr_VdPlausChk` | Belongs to the plausibility diagnosis of the tank temperature | from `NeoUrTLCSnsr_Vd`, to `NeoDFC` |
| `NeoUrPSnsr_Dd` | Reads the raw data of the pressure sensor | to `NeoUrPSnsr_Vd`, `NeoUrPSnsr_VdPmpData` |
| `NeoUrPSnsr_Vd` | Provides the measured pressure and its validity | from `NeoUrPSnsr_Dd`, to `NeoUrPSnsr_If` |
| `NeoUrPSnsr_VdMdl` | Estimates the pressure from the behaviour of the supply pump | from `NeoUrSolnPmp_HwDrvrIf`, to `NeoUrPSnsr_If` |
| `NeoUrPSnsr_If` | Offers one pressure to all readers, from the sensor or the model | from `NeoUrPSnsr_Vd`, `NeoUrPSnsr_VdMdl`, to `NeoPFC_PGovr` |
| `NeoUrPSnsr_VdPmpData` | Provides data about the pumps that arrive with the sensor signal | from `NeoUrPSnsr_Dd`, to `NeoBFP_Main`, `NeoPFC_If` |

##### NeoDnoxCtl: heating
The components with UHC in the name decide about the heat. They do not switch a heater themselves.

| Component | What it does | Works with |
|---|---|---|
| `NeoUHC_SnsrInfo` | Collects the sensor values that the heating functions need | from `NeoUrTLCSnsr_Vd`, `NeoEnvT_VD`, to `NeoUHC_HeatrCtrlTank` |
| `NeoUHC_Ifc` | Provides the state of the hydraulic system and times for the heating | from `NeoCoEng_StEng`, `NeoSCRMon_MetMod`, to `NeoUHC_HydRels` |
| `NeoUHC_TankLqdResv` | Estimates how much liquid solution is available in the tank | from `NeoUHC_SnsrInfo`, `NeoUrHeatr_Seq`, to `NeoUHC_HydRels` |
| `NeoUHC_HydRels` | Provides the thawing request and the readiness of the hydraulic system | from `NeoUHC_TankLqdResv`, to `NeoUHC_PwrMng`, `NeoSCRMon_Idle` |
| `NeoUHC_HeatrCtrlTank` | Provides the thermal state of the tank and its heating request | from `NeoUHC_SnsrInfo`, to `NeoUHC_HeatrPwrCtrlTank` |
| `NeoUHC_HeatrPwrCtrlTank` | Calculates the power that the tank heater needs | from `NeoUHC_HeatrCtrlTank`, `NeoUrHeatr_Seq`, to `NeoUHC_PwrMng` |
| `NeoUHC_HeatrCtrlPLine` | Calculates the heating wish for the pressure line | from `NeoUHC_SnsrInfo`, `NeoUDC_QntyFb`, to `NeoUHC_PwrMng` |
| `NeoUHC_HeatrCtrlPmp` | Provides the heating wish for the pump | from `NeoUHC_SnsrInfo`, to `NeoPFC_Main`, `NeoBFP_Main` |
| `NeoUHC_PwrMng` | Shares the electrical power between the heaters | from `NeoUHC_HeatrPwrCtrlTank`, `NeoUHC_HeatrCtrlPLine`, to `NeoUrHeatr_Seq` |
| `NeoUHC_MonTank` | Belongs to the monitoring of the heating circuit of the tank | from `NeoUrHeatr_Seq` |

##### NeoSCRDev: heaters

| Component | What it does | Works with |
|---|---|---|
| `NeoUrHeatr_Seq` | Turns the wanted power into a duty cycle for each heater | from `NeoUHC_PwrMng`, to `NeoUHtrTnk_DD`, `NeoUHtrPL_DD` |
| `NeoUHtrTnk_DD` | Drives the heater of the tank and measures current and voltage | from `NeoUrHeatr_Seq`, to `NeoUHC_HeatrPwrCtrlTank` |
| `NeoUHtrPL_DD` | Drives the heater of the pressure line and measures current and voltage | from `NeoUrHeatr_Seq`, to `NeoUrHeatr_Seq` |
| `NeoUHtrAux_Dd` | Drives the auxiliary heater and measures current and voltage | from `NeoUrHeatr_Seq`, to `NeoUrHeatr_Seq` |
| `NeoUrHeatrCtrlUnit_Dd` | Exchanges data with a separate control unit for the heaters | from `NeoComScl_NetMtrx`, to `NeoDnoxCtl_Ifc` |

##### NeoDnoxCtl: diagnosis of the dosing system
The components with SCRPOD in the name have one subject each. All of them report to the fault check `NeoDFC`, so the column names only a source.

| Component | What it does | Works with |
|---|---|---|
| `NeoSCRPOD_TankHeatr` | Belongs to the diagnosis of the tank heater | from `NeoUHtrTnk_DD` |
| `NeoSCRPOD_PLineHeatr` | Belongs to the diagnosis of the pressure line heater | from `NeoUHtrPL_DD` |
| `NeoSCRPOD_AuxHeatr` | Belongs to the diagnosis of the auxiliary heater | from `NeoUHtrAux_Dd` |
| `NeoSCRPOD_SplyPmp` | Belongs to the diagnosis of the supply pump | from `NeoPFC_Main` |
| `NeoSCRPOD_SplyPmpCoil` | Belongs to the diagnosis of the coil in the supply pump | from `NeoDnoxCtl_Ifc` |
| `NeoSCRPOD_BackFlowPmp` | Belongs to the diagnosis of the return pump | from `NeoDnoxCtl_Ifc` |
| `NeoSCRPOD_PSnsrPlaus` | Belongs to the plausibility diagnosis of the pressure sensor | from `NeoUrPSnsr_Vd` |
| `NeoSCRPOD_PSnsrPlausOperRng` | Covers a further part of the diagnosis of the pressure sensor | from `NeoUrPSnsr_If` |
| `NeoSCRPOD_PPrepn` | Belongs to the diagnosis of the pressure build-up | from `NeoSCRMon_IFC` |
| `NeoSCRPOD_PDeMon` | Belongs to the diagnosis of deviations from the desired pressure | from `NeoUrPSnsr_If` |
| `NeoSCRPOD_PRedn` | Belongs to the diagnosis of the pressure reduction | from `NeoSCRMon_PRedn` |
| `NeoSCRPOD_LeakDetn` | Belongs to the diagnosis of leaks in the dosing system | from `NeoCoSCR_Main` |
| `NeoSCRPOD_UrDosVlvCoil` | Belongs to the diagnosis of the coil in the dosing valve | from `NeoDnoxCtl_Ifc` |
| `NeoSCRPOD_UrDosVlvActtn` | Belongs to the diagnosis of the electrical control of the dosing valve | from `NeoCoSCR_Main` |
| `NeoSCRPOD_UrDosVlvMovmt` | Belongs to the diagnosis of the movement of the dosing valve | from `NeoUDC_DiagActvn` |
| `NeoSCRPOD_CnsDeMon` | Belongs to the diagnosis of the consumed quantity of urea solution | from `NeoUDC_MetCtrl` |
| `NeoSCRPOD_TiTilClsdLoop` | Belongs to the diagnosis of the start phase of the dosing | from `NeoSCRMon_IFC` |
| `NeoSCRPOD_UTnkLvlDynPlaus` | Belongs to the plausibility diagnosis of the level in the tank | from `NeoUrTLCSnsr_Vd` |
| `NeoSCRPOD_UrQlyDetn` | Belongs to the diagnosis of the quality of the solution | from `NeoUrTLCSnsr_Vd` |
| `NeoSCRPOD_UreaQlyFrznTank` | Covers a further part of the diagnosis of the solution quality | from `NeoUrTLCSnsr_Vd` |

##### NeoIndcMngt and NeoEGTaDet: inducement and tampering detection
These two packages are small. `NeoIndcMngt` offers the interfaces of the **inducement**: the warnings and restrictions that the emission law requires when the
exhaust cleaning does not work. `NeoEGTaDet` belongs to the detection of tampering with the exhaust system. The map does not list their components, on purpose.
The public law behind them is explained in [Inducement](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/10_inducement.md) and
[Tampering detection](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/11_tampering_detection.md).

#### 3. Worked Example

**Task:** the heater of the tank gets less power than you expect. Where is the power lost?

1. Start in the middle, at `NeoUHC_PwrMng`. It receives the wishes of all heaters and shares the electrical power.
2. Compare its input with its output. The input for the tank comes from `NeoUHC_HeatrPwrCtrlTank`. If the wish is already small, go back: to `NeoUHC_HeatrCtrlTank`, then to `NeoUHC_SnsrInfo`, and to the tank sensor `NeoUrTLCSnsr_Vd`.
3. If the wish is right but the output is small, the power management has shared the power in another way. The cause is then probably not in the tank functions.
4. If both are right, go forward. `NeoUrHeatr_Seq` turns the power into a duty cycle, and `NeoUHtrTnk_DD` drives the heater. The driver also returns the measured current and voltage, so you can compare wanted and real power.

The test in the middle tells you at once in which direction to search.

#### 4. Elsewhere
In AUTOSAR terms the sensor parts match a sensor software component, and the drivers of the heaters match an actuator software component. A power management like this one exists wherever several loads share one source,
for example for seat heating and window heating in a car body controller.

**Related**
- [How to read the function map](01_how_to_read_the_map.md)
- [Dosing control](09_dosing_control.md)
- [Package Atlas: NeoSCRDev](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/13_NeoSCRDev.md)
- [Fault management](../../11_Basic-Software/09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
