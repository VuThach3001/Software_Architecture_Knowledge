---
id: ecu-function-map-n-16-temperature-devices
title: "Function map: temperature devices"
kind: concept
packages: [NeoTDev]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoTDev, path: "NeoTDev" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: temperature devices

### Cue Column
- Which component answers the question "how warm is the engine"?
- Which steps lie between the coolant sensor and the coolant temperature?
- What is the difference between the replacement model and the reference model of the coolant?
- Where do I find all air temperatures of the intake side at one place?
- Which component tells several checks that temperatures may be compared?

### Notes Section

#### 1. Essence

An engine behaves differently when it is cold, warm or hot. Thick oil needs more force, cold fuel burns badly, and too much heat damages parts. So
a large number of functions ask for a temperature: the start, the injection, the cooling, the oil system and the diagnosis.

`NeoTDev` answers these questions for the **coolant**, the **engine oil**, the **air** and the **ECU itself**. For most places it follows the same steps:

1. A **driver part** turns the raw signal into degrees.
2. A **virtual device** offers one value that others can use. It can switch to a replacement value.
3. A **model** calculates the temperature without the sensor.
4. A **diagnosis** part judges the sensor.

At the end, the single temperatures are collected in two fields: one for the engine and one for the intake air.

```mermaid
flowchart LR
    RAW["Raw signals and<br/>bus messages"] --> DD["Driver parts"]
    DD --> VD["Virtual devices:<br/>coolant, oil, air,<br/>cylinder head"]
    MOD["Temperature<br/>models"] --> VD
    VD --> ENG["Engine temperature<br/>field"]
    VD --> AIR["Intake air<br/>temperature field"]
    ENG --> USE["Start, injection,<br/>cooling and others"]
    AIR --> USE
    DD --> DIA["Diagnosis<br/>parts"]
    MOD --> DIA
    DIA --> FM["Fault<br/>management"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class DD,VD,MOD,ENG,AIR,USE,DIA app
    class RAW,FM ecu
```
*From raw signals to two fields with temperatures. A model supports the virtual device and the diagnosis.*

#### 2. In the Reference Package

A component in this map shows what the software can support. It does not mean that a project uses it. "From" names a source of data and "to" names a
reader. `NeoDFC` keeps the state of the fault checks, and `NeoDTR` stores test results for a scan tool.

##### NeoTDev: coolant and cylinder head

`CEngDsT` is the coolant behind the engine, and `CEngUsT` is the coolant in front of it. `NeoCEngDsT_VD` can take a
replacement value from the coolant in front of the engine or from the cylinder head.

| Component | What it does | Works with |
|---|---|---|
| `NeoCEngDsT_AdprInp` | Collects engine state information for the coolant package | from `NeoCoEng_StEng`, `NeoDevLib_TMon`; to `NeoCEngDsT_VdPlausDiag` |
| `NeoCEngDsT_DD` | Reads the coolant sensor behind the engine and filters the value | to `NeoCEngDsT_VD`, `NeoCEngDsT_Vd_DiagCoorr` |
| `NeoCEngDsT_VDReplMdl` | Calculates a replacement coolant temperature from the heat of the engine | from `NeoPhyMod_PwrEntryCalc`, `NeoIntkAirT_AdprOutp`; to `NeoCEngDsT_VdRefMdl` |
| `NeoCEngDsT_VdRefMdl` | Calculates the reference coolant temperature for the diagnosis | from `NeoCEngDsT_VDReplMdl`; to `NeoCEngDsT_VdPlausDiag` |
| `NeoCEngDsT_VdPlausDiag` | Diagnoses the plausibility of the coolant sensor | from `NeoCEngDsT_VdRefMdl`, `NeoCEngDsT_DD`; to `NeoCEngDsT_Vd_DiagCoorr` |
| `NeoCEngDsT_Vd_DiagCoorr` | Collects all check results of the coolant sensor and reports them | from `NeoCEngDsT_VdPlausDiag`; to `NeoCEngDsT_VD`, `NeoDFC` |
| `NeoCEngDsT_VD` | Offers the coolant temperature behind the engine, measured or replaced | from `NeoCEngDsT_DD`, `NeoCEngDsT_Vd_DiagCoorr`; to `NeoEngDa_TEng` |
| `NeoCEngDsT_Vld2Lcy` | Adapts the coolant results to the names that older functions expect | from `NeoCEngDsT_VD`; to `NeoOilSwmpT_AdprInp` |
| `NeoCEngDsT_Exprt2MilMst` | Sends the test status of the coolant sensor to the warning lamp master | from `NeoTDev_Adpr`; to `NeoComScl_NetMtrx` |
| `NeoCEngUsT_DD` | Reads the coolant sensor in front of the engine | to `NeoCEngUsT_VD`, `NeoDFC` |
| `NeoCEngUsT_VD` | Offers the coolant temperature in front of the engine | from `NeoCEngUsT_DD`; to `NeoCEngDsT_VD`, `NeoEngDa_TEng` |
| `NeoCHdT_VD` | Reads and offers the temperature of the cylinder head | from `NeoCEngDsT_VD`; to `NeoCEngDsT_VD`, `NeoEngDa_TEng` |
| `NeoCCACLpUsT_DD` | Reads the coolant sensor at the extra cooler for the charge air | to `NeoCCACLpUsT_VD`, `NeoDFC` |
| `NeoCCACLpUsT_VD` | Offers the coolant temperature at the inlet of this extra cooler | from `NeoCCACLpUsT_DD`; to `NeoAirSys_AirTemp`, `NeoUDC_CoolgVlv` |

##### NeoTDev: engine oil and engine temperature

The oil group reads the same way as the coolant group. Its adapters stand at both ends.

| Component | What it does | Works with |
|---|---|---|
| `NeoOilSwmpT_AdprInp` | Collects coolant, ambient and engine values for the oil model | from `NeoCEngDsT_VD`, `NeoEnvT_VD`; to `NeoOilSwmpT_VDMdl` |
| `NeoOilSwmpT_VDMdl` | Calculates the oil temperature in the sump without a sensor | from `NeoOilSwmpT_AdprInp`, `NeoPhyMod_PwrEntryCalc`; to `NeoOilSwmpT_VD` |
| `NeoOilSwmpT_VdMdlRepl` | Calculates a simpler oil temperature from coolant, air and fuel consumption | from `NeoCEngDsT_VD`, `NeoFlSys_FlCons`; to `NeoOilSwmpT_VD` |
| `NeoOilSwmpT_VDPlaus` | Diagnoses the plausibility of the temperature from the combined oil sensor | from `NeoOilCmbdSen_DD`; to `NeoDFC` |
| `NeoOilSwmpT_VD` | Selects between sensor and model and offers the oil temperature | from `NeoOilCmbdSen_DD`, `NeoOilSwmpT_VDMdl`; to `NeoEngDa_TEng` |
| `NeoOilSwmpT_AdprOutp` | Adapts the oil temperatures to the names and formats of other packages | from `NeoOilSwmpT_VD`; to `NeoStrtCtl_StA`, `NeoInjHyd_NCA` |
| `NeoEngDa_TEng` | Collects the engine temperatures in a field and forms one engine temperature | from `NeoCEngDsT_VD`, `NeoOilSwmpT_VD`; to `NeoInjSys_Co` |

##### NeoTDev: ambient and intake air

| Component | What it does | Works with |
|---|---|---|
| `NeoEnvT_DD` | Receives the ambient temperature from the vehicle network | from `NeoComScl_NetMtrx`; to `NeoEnvT_VD`, `NeoAirSys_AirTemp` |
| `NeoEnvT_VD` | Offers the ambient temperature, measured or modelled, with its quality | from `NeoEnvT_DD`; to `NeoAirSys_AirTemp`, `NeoCEngDsT_VdRefMdl` |
| `NeoEnvT_Exprt2MilMst` | Sends the test status of the ambient sensor to the warning lamp master | from `NeoTDev_Adpr`; to `NeoComScl_NetMtrx` |
| `NeoAFST_VD` | Offers and checks the air temperature at the air mass sensor | from `NeoAFS_VD`; to `NeoIntkAirT_AdprOutp`, `NeoAirSys_AirTemp` |
| `NeoHumSnsrT_DD` | Filters the air temperature that the humidity sensor delivers | from `NeoHumEnv_DD`; to `NeoHumSnsrT_VDPlaus`, `NeoHumSnsrT_DiagCoorr` |
| `NeoHumSnsrT_VDPlaus` | Diagnoses the plausibility of the temperature from the humidity sensor | from `NeoHumSnsrT_DD`, `NeoIntkAirT_AdprOutp`; to `NeoHumSnsrT_DiagCoorr` |
| `NeoHumSnsrT_DiagCoorr` | Collects and reports the check results of the humidity sensor temperature | from `NeoHumSnsrT_VDPlaus`; to `NeoDFC` |
| `NeoCACUsT_DD` | Reports the signal quality of the temperature before the charge air cooler | from `NeoAirSys_AirTemp`; to `NeoDFC` |
| `NeoCACDsT_DD` | Reports the signal quality of the temperature after the charge air cooler | from `NeoAirSys_AirTemp`; to `NeoDFC` |
| `NeoIntkAirT_AdprOutp` | Publishes the intake air temperatures of the standard sensors under fixed names | from `NeoAFST_VD`; to `NeoAirSys_AirTemp`, `NeoSmkLim_InjMassLim` |
| `NeoCACDsT_Plaus` | Monitors the plausibility of the charge air temperature | from `NeoIntkAirT_AdprOutp`, `NeoCEngDsT_VD`; to `NeoDFC`, `NeoDTR` |
| `NeoTEGRClrLPDs_DD` | Reads the gas temperature behind the cooler of the low-pressure exhaust recirculation | to `NeoTEGRClrLPDs_VD`, `NeoExh_TFld` |
| `NeoTEGRClrLPDs_VD` | Offers the filtered gas temperature behind this cooler | from `NeoTEGRClrLPDs_DD`; to `NeoAirSys_AirTemp`, `NeoEGRClgLP_Mon` |
| `NeoAirSys_AirTemp` | Collects the temperatures of the intake side in one field | from `NeoIntkAirT_AdprOutp`, `NeoEnvT_VD`; to `NeoEngDa_TEng`, `NeoAirLib_TMon` |

##### NeoTDev: ECU temperature and common monitoring

| Component | What it does | Works with |
|---|---|---|
| `NeoTECU_DD` | Reads the temperature sensor in the ECU and records the maximum | from `NeoComScl_NetMtrx`; to `NeoTECU_VD`, `NeoAirLib_TMon` |
| `NeoTECU_VD` | Offers the ECU temperature as single value and as field | from `NeoTECU_DD`; to `NeoTECU_MonTemp` |
| `NeoTECU_MonTemp` | Monitors the temperature inside the ECU | from `NeoTECU_VD`; to `NeoDFC` |
| `NeoTDev_Adpr` | Tells the components when the fault management can take their results | from `NeoDSMAux`; to `NeoCEngDsT_Vd_DiagCoorr`, `NeoCHdT_VD` |
| `NeoDevLib_TMon` | Decides whether temperatures of different sensors can be compared | from `NeoEngDa_TEng`, `NeoAirSys_AirTemp`; to `NeoAirLib_TMon`, `NeoExh_TMon` |
| `NeoAirLib_TMon` | Compares the air temperature sensors with each other | from `NeoAirSys_AirTemp`, `NeoDevLib_TMon`; to `NeoTDev_TDiagObdRdr`, `NeoDFC` |
| `NeoTDev_TDiagObdRdr` | Turns the results of this comparison into normalised values for a diagnosis observer | from `NeoAirLib_TMon` |

Some folders hold only shared headers: `__NeoTDev`, `__NeoEnvT`, `__NeoTECU`, `__NeoCCACLpUsT` and `NeoTEGRClrLPDs`. Another one holds only
axis points for curves and maps.

#### 3. Worked Example

**Task:** a colleague of the injection team says: "My function sees a strange engine temperature. Is the coolant sensor wrong?"

1. **The common value.** The injection reads the engine temperature from `NeoEngDa_TEng`. Its main source is the coolant temperature, but a second
   temperature can change the result. So do not start at the sensor. Compare the engine temperature with the single temperatures first.
2. **The coolant.** Assume that the coolant temperature is strange too. It comes from `NeoCEngDsT_VD`, the virtual device. It can offer a measured or a
   replaced value.
3. **The verdict.** `NeoCEngDsT_VD` learns from `NeoCEngDsT_Vd_DiagCoorr` whether the sensor is good. If this component reports a fault, a
   replacement is the expected result, and the question moves on to the fault.
4. **The measurement.** If the sensor counts as good, look at the filtered value of `NeoCEngDsT_DD`.

If the coolant temperature is fine, look at the second temperature. For the oil the way is: `NeoOilSwmpT_VD`, then sensor or model.

#### 4. Elsewhere

The AUTOSAR design pattern for sensors separates an electrical driver, a device driver and a virtual device driver. The last one offers a
consolidated value, which can come from the measurement or from an estimate (TR_AIDesignPatternsCatalogue 3.4). The two temperature fields are
a local choice. A pure AUTOSAR design would offer each temperature at a port and connect every reader to the source it needs.

**Related**
- [Map 12 · Exhaust devices and sensor diagnosis](12_exhaust_devices_and_sensor_diagnosis.md): the exhaust temperatures
- [Temperature devices](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/09_temperature_devices.md): from resistance to degrees
- [NeoTDev](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/14_NeoTDev.md) in the atlas
- [Thermal system](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/08_thermal_system.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
