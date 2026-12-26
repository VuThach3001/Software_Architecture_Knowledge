---
id: ecu-function-map-n-12-exhaust-devices-and-sensor-diagnosis
title: "Function map: exhaust devices and sensor diagnosis"
kind: concept
packages: [NeoHEGN, NeoEGSDia, NeoExhDvP, NeoExhDvT]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.4" }
  code:
    - { package: NeoHEGN, path: "NeoHEGN" }
    - { package: NeoEGSDia, path: "NeoEGSDia" }
    - { package: NeoExhDvP, path: "NeoExhDvP" }
    - { package: NeoExhDvT, path: "NeoExhDvT" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: exhaust devices and sensor diagnosis

### Cue Column
- Which package turns the messages of a NOx sensor into values?
- What is the difference between using a signal and judging a signal?
- Which component corrects the zero point of the differential pressure?
- Where do many functions read an exhaust temperature by index?
- Which components only contain shared code?

### Notes Section

#### 1. Essence

The software sees the exhaust line through sensors for **temperature**, **pressure** and **gas composition**. This map covers the components that
are closest to these sensors. A *device* is a sensor together with the software that hides its details.

- `NeoHEGN` is the device of the **NOx sensor**. The sensor has a heater and its own electronics. It sends NOx and oxygen values as messages.
- `NeoExhDvP` is the device for the **differential pressure** across the particulate filter. This pressure tells how much the filter resists the gas flow.
- `NeoExhDvT` holds the devices for the **exhaust temperatures**, and collects them in one field.
- `NeoEGSDia` is not a device. It **judges** the NOx and oxygen signals that others use.

```mermaid
flowchart LR
    BUS["Messages of the<br/>NOx sensor"] --> ACQ["NOx and lambda<br/>acquisition"]
    HTR["Heater request"] --> BUS
    ACQ --> PREP["Signal preparation<br/>(map 11)"]
    PREP --> DIA["Signal diagnosis"]
    DIA --> FM["Fault<br/>management"]
    ACQ --> DEVD["Device diagnosis"]
    DEVD --> FM
    PRS["Differential<br/>pressure"] --> FLD["Fields of exhaust<br/>temperatures<br/>and pressures"]
    TMP["Exhaust<br/>temperatures"] --> FLD
    FLD --> USE["Exhaust and<br/>injection functions"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class ACQ,HTR,PREP,DIA,DEVD,PRS,TMP,FLD,USE app
    class BUS,FM ecu
```
*Two ways through the area. Top: gas composition, with a diagnosis beside the signal path. Bottom: one component collects pressures and temperatures in two fields.*

#### 2. In the Reference Package

A component in this map shows what the software can support. It does not mean that a project uses it. For exhaust sensors the map gives purpose
and data flow only.

"From" names a source of data and "to" names a reader. `NeoDFC` keeps the state of the fault checks, and `NeoDTR` stores test results for a scan
tool. Most class libraries exchange no signals of their own, so their last cell is empty (–).

##### NeoHEGN: NOx sensor device

| Component | What it does | Works with |
|---|---|---|
| `NeoHegn_ClassLib` | Contains shared functions such as the pressure compensation of sensor signals | – |
| `NeoHegn_ClassLibSelfDiag` | Contains the shared classes for the self-diagnosis of the sensor | – |
| `NeoHegn_VdAdpr` | Prepares common inputs and passes on which sensors are enabled | from `NeoHegn_VdLamAcq`; to `NeoHegn_VdNoxAcq`, `NeoEGSPrepn_Srv` |
| `NeoHegn_VdHtrCtrl` | Forms the request for the sensor heater | from `NeoHegn_VdAdpr`; to `NeoComScl_NetMtrx`, `NeoHegn_VdNoxAcq` |
| `NeoHegn_VdLamAcq` | Turns the received oxygen signal into oxygen and lambda values | from `NeoComScl_NetMtrx`; to `NeoEGSSig_NoxSig`, `NeoHegn_VdNoxAcq` |
| `NeoHegn_VdNoxAcq` | Turns the received NOx signal into a corrected concentration with status | from `NeoComScl_NetMtrx`, `NeoEGSSig_NoxOffsAdpn`; to `NeoEGSSig_NoxSig` |
| `NeoHegn_VdNoxMflow` | Calculates mass flows from concentration and exhaust gas flow | from `NeoHegn_VdNoxAcq`, `NeoExhMod_Co`; to `NeoEGSSig_NoxSig` |
| `NeoHegn_VdElecDiag` | Diagnoses the electrical state of the sensor | from `NeoComScl_NetMtrx`; to `NeoDFC` |
| `NeoHegn_VdHtrDiag` | Diagnoses the heater of the sensor | from `NeoComScl_NetMtrx`; to `NeoDFC`, `NeoDTR` |
| `NeoHegn_VdSnsrSigRdn` | Diagnoses the readiness of the sensor signals | from `NeoComScl_NetMtrx`; to `NeoDFC`, `NeoDTR` |
| `NeoHegn_VdNoxAvlDiag` | Diagnoses the availability of the NOx signal | from `NeoComScl_NetMtrx`; to `NeoDFC`, `NeoHegn_VdSnsrSigRdn` |
| `NeoHegn_VdNoxSigOscnDiag` | Diagnoses the stability of the NOx signal | from `NeoComScl_NetMtrx`; to `NeoDFC`, `NeoDTR` |
| `NeoHegn_VdOutOfRngDiag` | Diagnoses the value range of the NOx signal | from `NeoComScl_NetMtrx`; to `NeoDFC`, `NeoDTR` |
| `NeoHEGN_VdSlfDiag` | Coordinates the self-diagnosis that the sensor electronics offer | from `NeoComScl_NetMtrx`; to `NeoComScl_NetMtrx`, `NeoDFC` |
| `NeoHegn_VdNmCpbyChk` | Diagnoses the network management of the sensor electronics | from `NeoComScl_NetMtrx`; to `NeoDFC` |

The folder `__NeoHEGN` holds only a shared header.

##### NeoEGSDia: diagnosis of the sensor signals

The names show three groups: common parts (`EGSDCmn`), parts for NOx (`EGSDNox`) and parts for oxygen (`EGSDO2`). Each group has a service
component (`Srv`) that collects the inputs. Open it first. The tables do not list every diagnosis, and
they leave out the parts that protect the sensor messages.

| Component | What it does | Works with |
|---|---|---|
| `NeoEGSDCmn_ClassLib` | Contains shared classes for bit fields and for reporting check results | – |
| `NeoEGSDCmn_ClassLibDlyChk` | Contains shared classes for the delay diagnosis of oxygen and NOx signals | – |
| `NeoEGSDCmn_ClassLibTranChk` | Contains shared classes for the dynamics diagnosis of oxygen and NOx signals | – |
| `NeoEGSDCmn_Srv` | Collects engine, air and exhaust values for all parts of the package | from `NeoExhMod_Co`, `NeoAFS_VD`; to `NeoEGSDNox_Srv`, `NeoEGSDO2_Srv` |
| `NeoEGSDCmn_WpDmdHyb` | Coordinates the operating point requests of the oxygen and NOx sensor functions | from `NeoEGSDNox_NoxOffs`; to `NeoEGSDO2_O2Plaus`, `NeoEGSSig_O2AirAdpn` |
| `NeoEGSDNox_Srv` | Provides modelled NOx values for the NOx diagnosis | from `NeoEGSDCmn_Srv`; to `NeoEGSDNox_NoxDyn` |
| `NeoEGSDNox_NoxOffs` | Determines the zero offset of the NOx signals | from `NeoEGSSig_NoxSig`; to `NeoEGSSig_NoxOffsAdpn`, `NeoEGSDNox_NoxOffsDiag` |
| `NeoEGSDNox_NoxOffsDiag` | Diagnoses the zero offset of the NOx signals | from `NeoEGSDNox_NoxOffs`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSDNox_NoxDyn` | Diagnoses the dynamic behaviour of the NOx signals | from `NeoEGSSig_NoxSig`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSDO2_Srv` | Provides modelled oxygen and lambda values for the oxygen diagnosis | from `NeoEGSDCmn_Srv`; to `NeoEGSDO2_O2Dyn`, `NeoEGSDO2_O2Plaus` |
| `NeoEGSDO2_O2Dyn` | Diagnoses the dynamic behaviour of the oxygen signals | from `NeoEGSSig_O2Sig`; to `NeoDFC`, `NeoDTR` |
| `NeoEGSDO2_O2PlausClassLib` | Contains the shared classes for the oxygen plausibility diagnosis | from `NeoEGSDO2_O2Plaus` |
| `NeoEGSDO2_O2PlausRls` | Prepares the status information for the oxygen plausibility diagnosis | from `NeoEGSDCmn_Srv`; to `NeoEGSDO2_O2Plaus` |
| `NeoEGSDO2_O2Plaus` | Diagnoses the plausibility of the oxygen signals | from `NeoEGSSig_O2Sig`, `NeoEGSDO2_O2PlausRls`; to `NeoDFC` |
| `NeoEGSDO2_LamDynComp` | Diagnoses the lambda signals around the NOx storage catalyst | from `NeoEGSSig_Nsc`; to `NeoDFC`, `NeoDTR` |

##### NeoExhDvP: differential pressure of the particulate filter

| Component | What it does | Works with |
|---|---|---|
| `NeoPPFltDiff_DD` | Forms the measured differential pressure from the sensor signals | from `NeoEnvP_VD`; to `NeoPPFltDiff_VD`, `NeoPPFltDiff_VDOfsCalc` |
| `NeoPPFltDiff_VDOfsCalc` | Calculates the zero offset of the pressure sensor | from `NeoPPFltDiff_DD`; to `NeoPPFltDiff_VD` |
| `NeoPPFltDiff_VD` | Corrects and filters the pressure and offers it with a quality | from `NeoPPFltDiff_DD`, `NeoPPFltDiff_VDOfsCalc`; to `NeoExh_TFld` |
| `NeoPPFltDiff_VDPlaus` | Diagnoses the plausibility of the differential pressure | from `NeoPPFltDiff_DD`; to `NeoDFC`, `NeoPPFltDiff_VDOfsCalc` |

The folder `__NeoPPFltDiff` holds only shared headers.

##### NeoExhDvT: exhaust temperatures

The driver parts (`DD`) are short. Generated standard sensors do the conversion, and a driver part publishes the result under a fixed name.

| Component | What it does | Works with |
|---|---|---|
| `NeoExhDvT_IfAdpr` | Passes a modelled exhaust temperature on to the sensor software | from `NeoExhMod_Co` |
| `NeoTTrbnUs_DD` | Publishes the exhaust temperature in front of the turbine | to `NeoExhMod_If`, `NeoDFC` |
| `NeoTOxiCatUs_DD` | Publishes the temperature in front of the oxidation catalyst | to `NeoExhMod_If`, `NeoExhMod_TSnsrCorrnMdl` |
| `NeoTOxiCatDs_DD` | Publishes the temperature behind the oxidation catalyst | to `NeoExhMod_If`, `NeoCnvSet_TrqPoI32Calc` |
| `NeoTPFltDs_DD` | Publishes the temperature behind the particulate filter | to `NeoExhMod_If`, `NeoExhMod_TSnsrCorrnMdl` |
| `NeoUreaCat2DsT_SigAdpn` | Publishes a temperature behind an SCR catalyst and its signal quality | to `NeoDFC` |
| `NeoExh_TFld` | Collects exhaust temperatures in one field and pressures in another | from `NeoPPFltDiff_VD`; to `NeoExh_TMon`, `NeoETCtl_InrLp` |
| `NeoExh_TMon` | Monitors the exhaust temperature sensors | from `NeoExh_TFld`, `NeoExhMod_Co`; to `NeoDFC` |

#### 3. Worked Example

**Task:** a colleague reports: "The differential pressure of the particulate filter is shifted by a constant amount. Which component do I
open?"

1. **The published value.** Other functions read the pressure from `NeoPPFltDiff_VD`, or from the pressure field in `NeoExh_TFld`. Compare
   both. The field only collects, so the search starts in `NeoPPFltDiff_VD`.
2. **The two inputs.** `NeoPPFltDiff_VD` works with the measured pressure from `NeoPPFltDiff_DD` and with the offset from `NeoPPFltDiff_VDOfsCalc`.
3. **The decision.** Is the shift already in the measured pressure? Then the sensor signal is the topic, and the offset should compensate it. Is the measured
   pressure fine? Then look at the offset.
4. **The offset.** `NeoPPFltDiff_VDOfsCalc` reads the same measured pressure as the main path. A change here acts on every reader of the corrected
   value.

A constant shift points to the offset path. A wrong slope would point to the conversion of the sensor signal.

#### 4. Elsewhere

The AUTOSAR design pattern for sensors has the same layers: an electrical driver, a device driver and a virtual device driver that offers one
consolidated value (TR_AIDesignPatternsCatalogue 3.4). For a NOx sensor with its own electronics, the electrical layer is inside the sensor. The separate
package for signal diagnosis is a choice of this design. Other designs put these checks into the virtual device.

**Related**
- [Map 11 · Exhaust sensor signals](11_exhaust_sensor_signals.md)
- [Map 16 · Temperature devices](16_temperature_devices.md)
- [Exhaust devices](../../12_Application-Software/05_Exhaust-Aftertreatment/01_learning/03_exhaust_devices.md): how the sensors work
- In the atlas: [NeoHEGN](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/10_NeoHEGN.md),
  [NeoEGSDia](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/05_NeoEGSDia.md),
  [NeoExhDvP](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/07_NeoExhDvP.md) and
  [NeoExhDvT](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/08_NeoExhDvT.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
