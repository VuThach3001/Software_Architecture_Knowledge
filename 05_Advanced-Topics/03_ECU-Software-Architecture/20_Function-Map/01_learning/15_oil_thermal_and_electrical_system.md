---
id: ecu-function-map-n-15-oil-thermal-and-electrical-system
title: "Function map: oil, thermal and electrical system"
kind: concept
packages: [NeoOil, NeoThS, NeoThDev, NeoElSS, NeoElDev]
sources:
  code:
    - { package: NeoOil, path: "NeoOil" }
    - { package: NeoThS, path: "NeoThS" }
    - { package: NeoThDev, path: "NeoThDev" }
    - { package: NeoElSS, path: "NeoElSS" }
    - { package: NeoElDev, path: "NeoElDev" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: oil, thermal and electrical system

### Cue Column
- Which component forms the desired oil pressure, and which one the final pump command?
- Where does the software turn the oil pressure sensor signal into the engine oil pressure?
- Which component gives the start-stop function one thermal answer?
- Which packages measure, and which ones decide?
- Who provides the battery voltage to the rest of the software?

### Notes Section

#### 1. Essence
An engine needs three supporting systems. **Oil** lubricates and cools the moving parts, so its pressure must fit the
operating point. The **thermal system** carries heat away with coolant, a fan and shutters in front of the radiator.
The **electrical system** feeds all consumers from a battery and a generator, and the generator takes its power from the
engine.

The software for the three systems has the same shape. Device components read a signal and provide a clean physical
value. System components use these values to calculate a request, a command or a status. Diagnosis components stand
beside them and report faults.

The oil part is the largest one, because it contains a complete pressure control. The thermal and the electrical part
are small, and each is split into a system package and a device package.

```mermaid
flowchart LR
    OS["Oil sensors:<br/>pressure and level"] --> PC["Oil pressure control:<br/>set point, controller"]
    PC --> PO["Pump command<br/>by priority"]
    PO --> OD["Diagnosis of the<br/>pressure control"]
    TD["Fan"] -->|"needs voltage"| ES["Electrical supply:<br/>torque and voltage requests"]
    TS["Thermal coordinator:<br/>temperatures"] --> SS["Start-stop<br/>function"]
    BV["Battery voltage"] --> PO
    BV --> ES
    BV --> UF["Functions that<br/>drive an actuator"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef dev fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    class PC,PO,OD,ES,TS,SS,UF app
    class OS,TD,BV dev
```
*Green boxes provide measured or reported values, blue boxes use them. The battery voltage links the oil pressure control with the
electrical supply, and the fan links the thermal part with it.*

#### 2. In the Reference Package
The tables list every component with code. A component in the software does not mean that a project uses it.

##### NeoOil: oil sensors
These components provide oil pressure and oil level. The oil temperature is handled in another package, `NeoTDev`.

| Component | What it does | Works with |
|---|---|---|
| `NeoOilCmbdSen_HwLib` | Measures the pulse times of the combined oil sensor with a hardware timer | to `NeoOilCmbdSen_DD` |
| `NeoOilCmbdSen_DD` | Converts the signal of the combined sensor into oil level and oil temperature | to `NeoOilLvl_VD`, to `NeoOilSwmpT_VD` |
| `NeoOilLvl_VD` | Provides the checked oil level together with its signal quality | from `NeoOilCmbdSen_DD`, to `NeoOilCtl_OvrFill` |
| `NeoOilP_DD` | Reads the oil pressure sensor and reports sensor faults | to `NeoOilP_VD` |
| `NeoOilP_VD` | Provides the checked engine oil pressure for all other functions | from `NeoOilP_DD`, to `NeoOilPCtl_DeChk`, to `NeoLub_PtnClg` |

##### NeoOil: oil pressure control
The rows follow the signal from the operating conditions to the pump command. The last rows check and report.

| Component | What it does | Works with |
|---|---|---|
| `NeoOilPCtl_PrepnEnvCdn` | Collects temperature, torque, ambient pressure and engine state for the pressure control | from `NeoOilSwmpT_VD`, to `NeoOilPCtl_DesOilP`, to `NeoOilPCtl_PidCtrl` |
| `NeoOilPCtl_VD` | Determines whether the engine needs the high oil pressure level | from `NeoEngDa_LRunIn`, to `NeoOilPCtl_DesOilP` |
| `NeoOilPCtl_DesOilP` | Calculates the desired oil pressure for the current operating point | from `NeoOilPCtl_VD`, to `NeoOilPCtl_DeChk`, to `NeoOilPCtl_PreCtrl` |
| `NeoOilPCtl_DeChk` | Forms and filters the difference between desired and measured pressure | from `NeoOilP_VD`, to `NeoOilPCtl_PidCtrl` |
| `NeoOilPCtl_PreCtrl` | Calculates the feedforward part of the pump command | from `NeoOilPCtl_DesOilP`, to `NeoOilPCtl_PidCtrl` |
| `NeoOilPCtl_PidCtrl` | Calculates the pump command of the closed-loop pressure controller | from `NeoOilPCtl_DeChk`, to `NeoOilPCtl_CoorrPrioEnerVal` |
| `NeoOilPCtl_CtrlAftEngStrt` | Calculates a pump command for fast pressure build-up after engine start | from `NeoCoEng_StEng`, to `NeoOilPCtl_CoorrPrioEnerVal` |
| `NeoOilPCtl_EmgyOper` | Provides a substitute pump command for emergency operation | from `NeoOilPCtl_DeChk`, to `NeoOilPCtl_CoorrPrioEnerVal` |
| `NeoOilPCtl_Shtrp` | Provides the pump command for a workshop test of the oil pressure | from `NeoBasSvrAppl_St`, to `NeoOilPCtl_CoorrPrioEnerVal` |
| `NeoOilPCtl_CoorrPrioEnerVal` | Selects the final pump command by priority and corrects it for battery voltage | from `NeoOilPCtl_PidCtrl`, from `NeoBattU_DD`, to `NeoOilPCtl_Diag` |
| `NeoOilPCtl_Diag` | Checks the oil pressure control and reports its faults | from `NeoOilPCtl_CoorrPrioEnerVal`, from `NeoOilP_VD`, to `NeoDFC` |
| `NeoOilPCtl_VdSigHndlr` | Prepares oil pressure warnings and status signals for the vehicle network | to `NeoComScl_NetMtrx` |

`__NeoOilPCtl` and `__NeoOilPSen` hold shared headers only.

##### NeoThS: thermal system
The system level answers questions of other functions. It is not a complete coolant temperature control.

| Component | What it does | Works with |
|---|---|---|
| `NeoTSDa_tClnt` | Provides coolant temperatures under the names of the thermal system | from `NeoCEngDsT_VD` |
| `NeoCoTS_EnaSSE` | Combines temperatures and ambient pressure into one answer: may start-stop switch the engine off? | from `NeoCHdT_VD`, from `NeoFuelT_VD`, to `NeoCoEng_EngDmdHybPrepn` |
| `NeoRadSht_Logic` | Converts the reported radiator shutter positions into opening values | from `NeoComScl_NetMtrx`, to `NeoRadSht_Diag` |
| `NeoRadSht_Diag` | Checks the radiator shutters and reports their faults | from `NeoRadSht_Logic`, from `NeoCEngDsT_VD`, to `NeoDFC` |

`__NeoThS` holds a shared header only.

##### NeoThDev: thermal devices
The device level knows single actuators and their feedback.

| Component | What it does | Works with |
|---|---|---|
| `NeoFan_DD` | Converts the reported fan speed into a drive level in percent | from `NeoComScl_NetMtrx`, to `NeoCoESS_RecupUReq` |
| `NeoFan_Diag` | Evaluates the reported fan status and reports fan faults | from `NeoComScl_NetMtrx`, to `NeoDFC` |
| `NeoCooltVlvLoT_VD` | Sends the desired position to the coolant valve of the low-temperature circuit and reads the real one | to `NeoComScl_NetMtrx`, to `NeoCooltVlvLoT_VDDiag` |
| `NeoCooltVlvLoT_VDDiag` | Evaluates the fault feedback of the low-temperature coolant valve | from `NeoComScl_NetMtrx`, from `NeoCooltVlvLoT_VD`, to `NeoDFC` |
| `NeoCbnHeatgHeatr_Vd` | Tells whether the auxiliary heater of the cabin is running | from `NeoComScl_NetMtrx` |

##### NeoElDev: electrical devices
This package measures the supply voltage.

| Component | What it does | Works with |
|---|---|---|
| `NeoBattU_DD` | Measures the battery voltage and provides it in volts | to `NeoBattU_VD`, to `NeoBatt_DataAcq` |
| `NeoBattU_VD` | Filters and checks the battery voltage and calculates correction factors for actuators | from `NeoBattU_DD`, to `NeoMeUn_DDCo`, to `NeoESVSys_Bas` |
| `NeoBattU_PwrFail` | Finds out at start-up whether the permanent supply was interrupted | to `NeoBattU_UStbyDia` |
| `NeoBattU_UStbyDia` | Diagnoses the standby supply line of the control unit | from `NeoBattU_PwrFail`, from `NeoSyC_Vld2Lcy`, to `NeoDFC` |

`__NeoBattU` and `__NeoAltIO` hold shared headers only.

##### NeoElSS: electrical supply system
This package turns voltage and generator load into requests to the engine.

| Component | What it does | Works with |
|---|---|---|
| `NeoBatt_DataAcq` | Passes the battery voltage into the electrical supply system | from `NeoBattU_DD`, to `NeoCoESS_Dem` |
| `NeoAlt_Demand` | Calculates the torque that the generator takes from the engine | from `NeoEpm_Spd`, to `NeoCoESS_Dem`, to `NeoCoESS_RcptMng` |
| `NeoCoESS_Dem` | Coordinates torque, idle speed and start-stop requests of the electrical supply | from `NeoAlt_Demand`, from `NeoBatt_DataAcq` |
| `NeoCoESS_RecupUReq` | Collects the voltage requests of electrical consumers | from `NeoFan_DD`, to `NeoCoESS_RcptMng` |
| `NeoCoESS_RcptMng` | Recommends when the generator should recover energy from the moving vehicle | from `NeoAlt_Demand`, from `NeoCoESS_RecupUReq` |

`__NeoBatt` holds a shared header only.

#### 3. Worked Example
**Task:** in a measurement the pump command for the oil pressure looks too high. Where do you look?

1. Start at the end, in `NeoOilPCtl_CoorrPrioEnerVal`. It selects one of several sources. First find out which source
   it uses: the controller, the start function, the emergency function or the workshop test.
2. Assume that it uses the controller. Go to `NeoOilPCtl_PidCtrl`. Its inputs are the filtered deviation and the feedforward part.
3. Assume that the deviation is large. It comes from `NeoOilPCtl_DeChk`, which compares two values. Follow both.
4. The desired pressure comes from `NeoOilPCtl_DesOilP`, and its conditions from `NeoOilPCtl_PrepnEnvCdn`. A wrong oil
   temperature would enter here.
5. The measured pressure comes from `NeoOilP_VD`, and the sensor value behind it from `NeoOilP_DD`.

The map does not name the error. It turns a package with many folders into one path with a few stops. The battery
voltage from `NeoBattU_DD` is a side input of step 1 and easy to forget.

#### 4. Elsewhere
AUTOSAR has a component type of its own for the device side: the sensor-actuator software component. The system side
would be made of application software components, connected through ports. A design with a separate thermal or body
control unit would keep the same split, but the requests would travel over the network. In the reference package this
is already visible at the fan and at the shutters, whose status comes from the network.

**Related**
- [Engine mechanics and oil](../../12_Application-Software/06_Engine-Coordination/01_learning/06_engine_mechanics_and_oil.md)
- [Thermal system](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/08_thermal_system.md)
- [Electrical supply](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/07_electrical_supply.md)
- [Package page NeoOil](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/11_NeoOil.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
