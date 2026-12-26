---
id: ecu-function-map-n-11-exhaust-sensor-signals
title: "Function map: exhaust sensor signals"
kind: concept
packages: [NeoEGSPM, NeoEGSPrepn]
sources:
  code:
    - { package: NeoEGSPM, path: "NeoEGSPM" }
    - { package: NeoEGSPrepn, path: "NeoEGSPrepn" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: exhaust sensor signals

### Cue Column
- Which two views of an exhaust sensor value does the software offer?
- Which components form the border of the soot sensor package?
- Which component do I open for the NOx value in front of the SCR catalyst?
- Where does the software learn the correction of a sensor?
- Where do the results of the sensor diagnosis go?

### Notes Section

#### 1. Essence

The exhaust line of a diesel engine contains parts that clean the gas: catalysts and a particulate filter. The software can only control these
parts if it knows what is in the gas. Sensors tell it how much **NOx** (nitrogen oxides), **oxygen** and **soot** is there. From the oxygen
the software also gets **lambda**, the ratio between the air that is there and the air that the fuel needs.

A raw sensor value is not ready for use. Two areas of the software do the work in between:

- `NeoEGSPM` leads the **soot sensor** through its work and offers its result. *PM* means particulate matter.
- `NeoEGSPrepn` prepares the **NOx and oxygen signals**. It corrects them for each sensor. Then it offers them for each
  *place* in the exhaust line, so a reader does not need to know which sensor stands there.

```mermaid
flowchart LR
    NOXDEV["NOx sensor device"] --> SIG["NOx and oxygen<br/>signal per sensor"]
    FLOW["Exhaust gas flow<br/>at the sensors"] --> SIG
    ADP["Learned<br/>corrections"] <--> SIG
    SIG --> PLC["Value per place:<br/>engine outlet, filter,<br/>catalysts"]
    PLC --> USE["Exhaust and<br/>injection functions"]
    SCU["Soot sensor<br/>electronics"] <--> IF["Soot sensor<br/>interfaces"]
    IF --> COO["Calculation and<br/>coordination"]
    COO --> IF
    IF --> FIL["Particulate filter<br/>functions"]
    IF --> MON["Soot sensor<br/>diagnosis"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class SIG,FLOW,ADP,PLC,USE,IF,COO,FIL,MON app
    class NOXDEV,SCU ecu
```
*Top: from the NOx sensor to a value for each place. Bottom: the soot sensor has its own electronics, and the package talks to it through
interface components.*

#### 2. In the Reference Package

A component in this map shows what the software can support. It does not mean that a project uses it. For the sensors and their diagnosis the
map gives purpose and data flow only.

In the last column, "from" names a source of data and "to" names a reader. `NeoDFC` keeps the state of the fault checks and `NeoDTR` stores
test results for a scan tool. Both belong to the fault management.

##### NeoEGSPM: soot sensor

The first table follows the value from the messages of the sensor electronics to the output. Start with the interface components (`If`): they
show what enters and leaves the package.

| Component | What it does | Works with |
|---|---|---|
| `NeoEGSPM_Ini` | Sets the start state of the package and notes how the last run ended | to `NeoEGSPMIf_InpSigEcu`, `NeoEGSPMIf_InpSigScu`, `NeoEGSPMCoor_StMac` |
| `NeoEGSPMIf_InpSigEcu` | Collects engine, exhaust gas and ambient values from the rest of the ECU | from `NeoExhMod_Co`, `NeoEnvT_VD`; to `NeoEGSPMCalc_SigExh` |
| `NeoEGSPMIf_InpSigScu` | Unpacks the messages of the sensor electronics into single values | from `NeoComCIL_Adapt`; to `NeoEGSPMIf_StSnsr`, `NeoEGSPMCalc_SigExh` |
| `NeoEGSPMIf_StSnsr` | Splits the status message of the sensor into single working states | from `NeoEGSPMIf_InpSigScu`; to `NeoEGSPMCoor_Cdn`, `NeoEGSPMCalc_OperMode` |
| `NeoEGSPMCalc_SigExh` | Calculates the gas speed at the sensor and filters sensor signals | from `NeoEGSPMIf_InpSigEcu`, `NeoEGSPMIf_InpSigScu`; to `NeoEGSPMIf_OutpSig` |
| `NeoEGSPMCalc_SigSnsrMdl` | Calculates a modelled and a corrected measured temperature of the sensor element | from `NeoEGSPMIf_InpSigEcu`, `NeoEGSPMCalc_SigExh` |
| `NeoEGSPMCalc_OperMode` | Calculates operating times and status values of the sensor work | from `NeoEGSPMIf_StSnsr`; to `NeoEGSPMCoor_Cdn`, `NeoEGSPMIf_OutpSig` |
| `NeoEGSPMCoor_Cdn` | Forms the requests to change from one working state to another | from `NeoEGSPMCalc_OperMode`, `NeoEGSPMIf_StSnsr`; to `NeoEGSPMCoor_StMac` |
| `NeoEGSPMCoor_StMac` | Runs the state machine that coordinates the work of the sensor | from `NeoEGSPMCoor_Cdn`; to `NeoEGSPMIf_OutpSig` |
| `NeoEGSPMIf_OutpSig` | Offers the sensor results to other packages and sends requests to the sensor | from `NeoEGSPMCoor_StMac`; to `NeoPFlt_MonEffPS`, `NeoComScl_NetMtrx` |
| `NeoEGSPMSrv_Tstr` | Prepares sensor current and sensor state for a workshop tester | from `NeoEGSPMIf_InpSigScu`; to `NeoSignals_Std` |
| `NeoEGSPMSrv_CvnCalid` | Provides software identification and checksum of the sensor electronics for diagnostic services | from `NeoEGSPMIf_InpSigScu` |

The second table is the diagnosis: one component for each subject. All of them send their result to the fault management. The table does
not list every diagnosis.

| Component | What it does | Works with |
|---|---|---|
| `NeoEGSPMMon_SnsrCan` | Diagnoses the bus communication with the sensor electronics | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC` |
| `NeoEGSPMMon_Nm` | Diagnoses the network management of the sensor electronics | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC` |
| `NeoEGSPMMon_SnsrBatt` | Diagnoses the voltage supply of the sensor electronics | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC` |
| `NeoEGSPMMon_Heatr` | Diagnoses the heater of the soot sensor | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSPMMon_Ide` | Diagnoses the measuring electrodes of the soot sensor | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSPMMon_TMeandr` | Diagnoses the electrical state of the temperature element in the sensor | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC` |
| `NeoEGSPMMon_TMeandrStrt` | Diagnoses the first temperature value that the sensor delivers | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSPMMon_TMeandrPlaus` | Diagnoses the plausibility of the sensor temperature | from `NeoEGSPMIf_InpSigEcu`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSPMMon_ProtnTube` | Diagnoses the protection tube around the sensor element | from `NeoEGSPMIf_InpSigScu`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSPMMon_RgnSuc` | Diagnoses the regeneration, in which the sensor burns off its soot | from `NeoEGSPMIf_StSnsr`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSPMMon_SnvtyFac` | Diagnoses the sensitivity factor of the sensor and passes it on | from `NeoEGSPMIf_InpSigScu`; to `NeoEGSPMIf_OutpSig`, `NeoDFC` |

##### NeoEGSPrepn: NOx and oxygen signals

The first rows work **by sensor**, the last rows offer values **by place**. Control functions should read the last group.

| Component | What it does | Works with |
|---|---|---|
| `NeoEGSPrepn_ClassLib` | Contains shared delay functions for the NOx and oxygen signals | – |
| `NeoEGSPrepn_Srv` | Provides the exhaust gas flow and the presence information for each sensor | from `NeoExhMod_Co`, `NeoHegn_VdAdpr`; to `NeoEGSSig_NoxSig` |
| `NeoEGSSig_NoxSig` | Prepares NOx concentration, NOx mass flow and their status for each sensor | from `NeoHegn_VdNoxAcq`, `NeoHegn_VdNoxMflow`; to `NeoEGSSig_Scr` |
| `NeoEGSSig_NoxOffsAdpn` | Learns and stores the zero offset of each NOx signal for the sensor device | from `NeoEGSDNox_NoxOffs`; to `NeoHegn_VdNoxAcq` |
| `NeoEGSSig_O2Sig` | Prepares oxygen and lambda values, measured and modelled, for each sensor | from `NeoEGSSig_NoxSig`, `NeoEGSSig_O2AirAdpn`; to `NeoEGSSig_EngDs` |
| `NeoEGSSig_O2AirAdpn` | Learns the correction factor of each oxygen signal | from `NeoEGSSig_O2Sig`; to `NeoEGSSig_O2Sig`, `NeoEGSDO2_O2Dyn` |
| `NeoEGSSig_EngDs` | Offers oxygen and lambda values for the engine outlet | from `NeoEGSSig_O2Sig`; to `NeoETCtl_InrLp`, `NeoCnvSet_TrqPoI32Calc` |
| `NeoEGSSig_Nsc` | Offers NOx, oxygen and lambda values around the NOx storage catalyst | from `NeoEGSSig_NoxSig`, `NeoEGSSig_O2Sig`; to `NeoEGSDO2_LamDynComp` |
| `NeoEGSSig_Dpf` | Offers NOx, oxygen and lambda values around the particulate filter | from `NeoEGSSig_NoxSig`, `NeoEGSSig_O2Sig`; to `NeoPFlt_MonSotSim` |
| `NeoEGSSig_Scr` | Offers NOx, oxygen and lambda values around the SCR system | from `NeoEGSSig_NoxSig`, `NeoEGSSig_O2Sig`; to `NeoSCRCat_If` |
| `NeoEGSSig_PMSnsr` | Offers the NOx value at the place of the soot sensor | from `NeoEGSSig_NoxSig`; to `NeoPFlt_MonEffPS` |

Folders that hold only shared data and headers have no row.

#### 3. Worked Example

**Task:** a colleague of the SCR control says: "The NOx value in front of the catalyst looks wrong in my measurement. Where do I look?"

1. **The reader's door.** The SCR package receives the value through `NeoSCRCat_If`. The map names its source: `NeoEGSSig_Scr`. Open this component
   first. It answers the question which sensor serves the place.
2. **The sensor view.** `NeoEGSSig_Scr` takes the value from `NeoEGSSig_NoxSig`. Compare the two. If they agree, the assignment to the place is
   fine and the search goes on upstream.
3. **The device.** `NeoEGSSig_NoxSig` reads the concentration from `NeoHegn_VdNoxAcq`, which belongs to the sensor device. Its page is
   [map 12](12_exhaust_devices_and_sensor_diagnosis.md).
4. **The correction.** `NeoHegn_VdNoxAcq` also reads the learned offset from `NeoEGSSig_NoxOffsAdpn`. So a wrong value can come from the learned
   correction and not from the sensor.

Each step moves one component upstream. The first place where the value is already wrong is the place to work on.

#### 4. Elsewhere

In AUTOSAR terms, each group would be a software component with ports. The value for a place would be a port, and a connector would
choose the sensor behind it. The results of the diagnosis would go to the diagnostic event manager (`Dem`). Systems with smart sensors
often move the first corrections into the sensor, so that only the step from sensor to place stays in the ECU.

**Related**
- [Map 12 · Exhaust devices and sensor diagnosis](12_exhaust_devices_and_sensor_diagnosis.md)
- [Exhaust gas sensors](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/09_exhaust_gas_sensors.md): how the sensors measure
- [NeoEGSPM](../../18_Package-Atlas/04_Exhaust-System/01_learning/02_NeoEGSPM.md) and
  [NeoEGSPrepn](../../18_Package-Atlas/04_Exhaust-System/01_learning/03_NeoEGSPrepn.md) in the atlas
- [Fault management](../../11_Basic-Software/09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
