---
id: ecu-function-map-n-02-air-path
title: Air path
kind: concept
packages: [NeoAirSnsr, NeoAirMod, NeoBstCtl, NeoBstSet]
sources:
  code:
    - { package: NeoAirSnsr, path: "NeoAirSnsr" }
    - { package: NeoAirMod, path: "NeoAirMod" }
    - { package: NeoBstCtl, path: "NeoBstCtl" }
    - { package: NeoBstSet, path: "NeoBstSet" }
status: reviewed
---

# Cornell Notes

## Topic: Air path

### Cue Column
- Which values of the air path does an engine ECU need?
- Which components turn the signal of the air mass sensor into a value for everybody?
- Where does the ambient pressure come from, and who reads it?
- Which component compares the pressure sensors with each other?
- Where do I look if the charge pressure is wrong?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  AM["Air mass<br/>sensor"] --> AD["Air mass<br/>device functions"]
  PS["Pressure and<br/>humidity sensors"] --> PD["Pressure and humidity<br/>device functions"]
  PD --> AD
  AD --> MO["Air<br/>model"]
  PD --> CC["Cross checks<br/>of the sensors"]
  AD --> US["Fuel, torque,<br/>exhaust"]
  PD --> US
  MO --> US
  AD --> MN["Monitoring of<br/>air path parts"]
  PD --> MN
  PD --> NS["Charger noise<br/>protection"]
  AD --> NS
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  class MO,US,MN,NS app
  class AM,PS,AD,PD,CC ecu
```
*Main way of the data. The device functions serve all other areas, so most of the arrows start there.*

An engine needs air to burn its fuel. The ECU must know how much air reaches the cylinders. If there is too little air for the fuel, the engine smokes. If the value is wrong, the torque and the exhaust gas are wrong too.

The air enters through a filter and passes the **air mass sensor**. A **turbocharger** compresses it. Compressed air is hot, so a **charge air cooler** cools it down before it reaches the cylinders. A part of the
exhaust gas can be led back into the intake air. This is called **exhaust gas recirculation**. Pressure sensors can sit at several places along this way.

The software of this area has four jobs:

1. **Measure.** Read the sensors, check them, and publish one value for all readers.
2. **Check.** Compare the sensors with each other and with the operating state.
3. **Describe.** Offer values of the air model to other functions.
4. **Protect.** Watch parts of the air path, and avoid noise of the charger.

The general idea of each job is explained in [Air System](../../12_Application-Software/02_Air-System/README.md).

#### 2. In the Reference Package

A component in this map does not mean that a project uses it. The software supports more sensors and variants than one engine has.
A dash means that the map names no neighbour for this component.

##### NeoAirSnsr: air mass sensor

A chain from the raw signal to the checked value, with a separate plausibility check.

| Component | What it does | Works with |
|---|---|---|
| `NeoAFS_SnsrIf` | Receives the digital messages of the air mass sensor and stores the raw data | to `NeoAFS_DD` |
| `NeoAFS_ChpHtg` | Controls the chip heating of the air mass sensor and reports its state | from `NeoCoEng_StEng`, to `NeoAFS_DD`, `NeoHumEnv_DD` |
| `NeoAFS_DD` | Converts the raw data to an air mass flow and checks the electrical signal | from `NeoAFS_SnsrIf`, to `NeoAFS_VD` |
| `NeoAFS_VD` | Publishes the checked air mass flow and the air mass per cylinder | from `NeoAFS_DD`, to `NeoSmkLim_InjMassLim`, `NeoCmbPMdl_PCalcn` |
| `NeoAFS_VDRlsCond` | Prepares the operating state information for the plausibility check of the sensor | from `NeoCoEng_StAdpr`, to `NeoAFS_VDPlaus` |
| `NeoAFS_VDPlaus` | Checks if the value of the air mass sensor is plausible | from `NeoAFS_VD`, to `NeoAFS_VDPlausShtrp`, `NeoBstMon_Pipe` |
| `NeoAFS_VDPlausShtrp` | Evaluates the plausibility of the air mass sensor in a short service test | from `NeoAFS_VDPlaus`, `NeoAFS_VDRlsCond` |

##### NeoAirSnsr: pressure and humidity

Most sensors have a driver (`_DD`) and a virtual device (`_VD`).

| Component | What it does | Works with |
|---|---|---|
| `NeoCACDsP_DD` | Passes the measured charge pressure and its gradient on to the virtual device | to `NeoCACDsP_VD` |
| `NeoCACDsP_VD` | Publishes the checked and filtered charge pressure for all readers | from `NeoCACDsP_DD`, to `NeoAFS_VD`, `NeoSmkLim_InjMassLim` |
| `NeoEnvP_DD` | Reads the ambient pressure sensor and checks its signal | to `NeoEnvP_VD`, `NeoEnvP_VDDiag` |
| `NeoEnvP_VD` | Publishes the ambient pressure and a correction factor for the altitude | from `NeoEnvP_DD`, to `NeoHumEnv_VD`, `NeoGlwCtl_StM` |
| `NeoEnvP_VDDiag` | Checks if the value of the ambient pressure sensor is plausible | from `NeoEnvP_DD`, `NeoAirDvP_PSnsrDiag`, to `NeoDFC` |
| `NeoEnvP_Exprt2MilMst` | Exports the diagnosis state of the ambient pressure sensor to another control unit | to `NeoComScl_NetMtrx` |
| `NeoHumEnv_DD` | Reads humidity and temperature from the humidity sensor of the intake air | from `NeoAFS_ChpHtg`, to `NeoHumEnv_VD`, `NeoHumSnsrT_DD` |
| `NeoHumEnv_VD` | Checks the humidity and calculates the water content of the intake air | from `NeoHumEnv_DD`, `NeoEnvP_VD`, `NeoEnvT_VD` |
| `NeoPEGRLPDiff_DD` | Provides the measured pressure difference in the low-pressure exhaust gas recirculation | to `NeoPEGRLPDiff_VD` |
| `NeoPEGRLPDiff_VD` | Checks the value of this pressure difference and corrects the offset of its sensor | from `NeoPEGRLPDiff_DD`, `NeoCACDsP_VD`, to `NeoDFC` |
| `NeoPOutlVlvDs_Vd` | Models the temperature of the pressure sensor behind the exhaust valves | from `NeoExhMod_Co`, `NeoCHdT_VD` |

##### NeoAirSnsr: cross checks

One component compares the pressure sensors. One small component per sensor reports the result.

| Component | What it does | Works with |
|---|---|---|
| `NeoAirDvP_PSnsrDiag` | Compares the pressure sensors of the air system with each other | from `NeoEnvP_DD`, to `NeoCrssChkAirP_DiagPIcoUs`, `NeoEnvP_VDDiag` |
| `NeoCrssChkAirP_DiagPIcoUs` | Reports the cross-check result for the pressure before the charge air cooler | from `NeoAirDvP_PSnsrDiag`, to `NeoDFC` |
| `NeoCrssChkAirP_DiagPCmpr2Us` | Reports the cross-check result for the pressure before the second compressor | from `NeoAirDvP_PSnsrDiag`, to `NeoDFC` |
| `NeoCrssChkAirP_DiagCrkcsPAbslt` | Reports the cross-check result for the absolute pressure in the crankcase | from `NeoAirDvP_PSnsrDiag`, to `NeoDFC` |
| `NeoCrssChkAirP_DiagPTrbnUs` | Reports the cross-check result for the exhaust back pressure | from `NeoAirDvP_PSnsrDiag`, to `NeoDFC` |
| `NeoCrssChkAirP_DiagPPFltUs` | Reports the cross-check result for the pressure before the particulate filter | from `NeoAirDvP_PSnsrDiag`, to `NeoDFC` |
| `NeoCrssChkAirP_DiagPPFltDs` | Reports the cross-check result for the pressure after the particulate filter | from `NeoAirDvP_PSnsrDiag`, to `NeoDFC` |

##### NeoAirSnsr: helper libraries

Library functions have no messages. Where a caller inside this map was found in the code, it is named.

| Component | What it does | Works with |
|---|---|---|
| `NeoAirSnsr_LibDiagAdc` | Checks if the voltage of an analog sensor is inside its range | – |
| `NeoAirSnsr_LibDiagSent` | Sorts the errors of a sensor with the digital SENT interface | – |
| `NeoAirSnsr_LibDiagSent2` | Offers a second variant of the error check for SENT sensors | – |
| `NeoAirSnsr_LibDiagRngIndRels` | Checks the range of a pressure signal, separately for the upper and lower limit | – |
| `NeoAirSnsr_LibStuckInRngChk2` | Checks if a sensor signal still moves or is stuck | – |
| `NeoAirSnsr_LibFilAvrg` | Filters a sensor signal by calculating mean values | – |
| `NeoAirSnsr_LibGrdt` | Calculates how fast a sensor signal changes | – |
| `NeoAirSnsr_LibPStrt` | Keeps the pressure value from the start of a driving cycle | – |
| `NeoAirSnsr_LibDiagObdRdr` | Relates a measured value to its permitted range for diagnosis reports | to `NeoAirDvP_PSnsrDiag`, `NeoAFS_VDPlaus` |
| `NeoAirSnsr_LibSetIumpr` | Reports completed diagnosis runs to the in-use performance statistics | to `NeoEnvP_VDDiag`, `NeoCrssChkAirP_DiagPIcoUs` |

Header-only folders: `NeoCACDsP_VD_Inl` contains inline functions for the charge pressure. `__NeoAFS`, `__NeoAirSnsr_Lib`, `__NeoEnvP`, `__NeoPEGRLPDiff` and `__NeoPThrVlvUs` contain shared headers.

##### NeoAirMod: air model interface and monitoring

One component adapts model values for other areas. The others watch parts of the air path.

| Component | What it does | Works with |
|---|---|---|
| `NeoAirMod_If` | Adapts values of the air model for other areas, for example the oxygen mass flow | to `NeoASMod_Eng`, `NeoEGSSig_O2Sig` |
| `NeoBstMon_Pipe` | Belongs to the diagnosis of a detached charge air hose | from `NeoCACDsP_VD`, `NeoAFS_VDPlaus`, to `NeoDFC` |
| `NeoCrCsV_Mon` | Belongs to the monitoring of the crankcase ventilation | from `NeoAFS_VD`, `NeoCACDsP_VD`, to `NeoDFC` |
| `NeoEGRClgLP_Mon` | Belongs to the diagnosis of the cooler for low-pressure exhaust gas recirculation | from `NeoEngDa_TEng`, to `NeoDFC`, `NeoDTR` |
| `NeoEGRClgLP_MonEta` | Belongs to the diagnosis of the same cooler, with its efficiency as the subject | from `NeoExh_TFld`, to `NeoDFC`, `NeoDTR` |

`__NeoAirMod` and `__NeoAirMon` contain only shared headers.

##### NeoBstCtl: charger noise protection

If the driver suddenly needs less air, compressed air can flow back and make a noise. These components deal with it.

| Component | What it does | Works with |
|---|---|---|
| `NeoTCPrt_ChrgNoiDet` | Detects situations in which the charger can make a noise | from `NeoCACDsP_VD`, `NeoInjCtl_qCo`, to `NeoTCPrt_ChrgNoiCtl` |
| `NeoTCPrt_ChrgNoiCtl` | Requests actuator positions in the air path that avoid the noise | from `NeoTCPrt_ChrgNoiDet` |
| `NeoBstCtl_IfAdpr` | Combines the noise protection state and the operating mode into one signal quality | from `NeoTCPrt_ChrgNoiDet`, `NeoCoEOM_RmpCalc`, to `NeoDFC` |

`__NeoBstCtl` contains only shared headers.

##### NeoBstSet: set point of the charge pressure

This package has no component with C code in the map. `__NeoBstSet` contains its shared headers.

#### 3. Worked Example

**Task:** a colleague says that the charge pressure in the measurement looks wrong.

1. Open `NeoCACDsP_VD` first. It owns the checked charge pressure that all other functions read.
2. Go one step back to `NeoCACDsP_DD`. If its value is already wrong, the cause lies before it, in the sensor or in the functions that read the sensor. If it is right, the cause is in the virtual device.
3. Compare with a second pressure: `NeoEnvP_VD` publishes the ambient pressure. With a stopped engine, both pressures should be nearly equal.
4. Go forward and see who suffers. The map shows `NeoAFS_VD` for the air mass, `NeoSmkLim_InjMassLim` for the smoke limitation and `NeoTCPrt_ChrgNoiDet` for the noise protection. If one of these also looks strange, do not search there. It only passes the wrong value on.
5. Look at `NeoBstMon_Pipe` too. It reads the same pressure, so its result can be a consequence of the wrong value.

#### 4. Elsewhere
In AUTOSAR terms, a `_DD` and `_VD` pair is a sensor software component above the ECU abstraction, and the monitors are application components that report to the Diagnostic Event Manager (Dem).
A small engine controller often has one function per sensor that does all of this. A petrol engine adds the throttle as the main actuator of the air path, but the split into measure, check and describe stays the same.

**Related**
- [01 · How to read the function map](01_how_to_read_the_map.md)
- [Air sensors](../../12_Application-Software/02_Air-System/01_learning/04_air_sensors.md)
- [Air model](../../12_Application-Software/02_Air-System/01_learning/01_air_model.md)
- [Boost control](../../12_Application-Software/02_Air-System/01_learning/02_boost_control.md)
- [NeoAirSnsr in the Package Atlas](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/01_NeoAirSnsr.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
