---
id: ecu-function-map-n-05-fuel-supply
title: "Function map: fuel supply"
kind: concept
packages: [NeoFlSply, NeoFlDev]
sources:
  code:
    - { package: NeoFlSply, path: "NeoFlSply" }
    - { package: NeoFlDev, path: "NeoFlDev" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: fuel supply

### Cue Column
- Which component decides how much the pre-supply pump delivers?
- Where does a function get the rail pressure from?
- Which component knows the density of the fuel?
- Which components work only for the workshop?
- Which component calculates the fuel consumption?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Sensors<br/>temperature, low pressure"] --> V["Checked values"]
  V --> D["Fuel data<br/>and demand"]
  V --> L["Low-pressure<br/>set point, control"]
  D --> P["Pre-supply pump<br/>logic and driver"]
  L --> P
  R["Rail pressure<br/>sensor"] --> C["Rail pressure<br/>value"]
  C --> D
  C --> I["Injection"]
  A["Drivers of the<br/>rail actuators"] --> H["Metering unit,<br/>control valve"]
  C --> T["Workshop tests<br/>and monitoring"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef hw fill:#ffd6d6,color:#512321
  class V,D,L,P,C,I,A,T app
  class S,R,H hw
```
*Two chains: the upper one feeds the pump on the tank side, the lower one measures the pressure for the injection.*

A diesel engine with common rail has two fuel circuits. On the **low-pressure side** an electric pump brings fuel from the tank to the engine. On the **high-pressure side** a mechanical pump
compresses it. A thick pipe, the **rail**, stores it for the injectors.

The software of this area has four jobs:

1. **Measure**: fuel temperature, low fuel pressure, rail pressure, tank level and water in the filter.
2. **Drive**: the pre-supply pump, the metering unit in front of the high-pressure pump, and the pressure control valve.
3. **Know the fuel**: density and other properties, demand and consumption.
4. **Help the workshop**: tests that check the pump and look for leaks.

The physics behind it is explained in [Fuel supply and rail pressure](../../12_Application-Software/03_Fuel-and-Injection/01_learning/05_fuel_supply_and_rail_pressure.md). This note only shows where each job lives.
A row does not mean that a project uses the component.

#### 2. In the Reference Package

##### NeoFlSply: fuel data, demand and consumption

These components describe the fuel and count it. Most other functions of the area read from them.

| Component | What it does | Works with |
|---|---|---|
| `NeoFlSply_GlbDef` | Holds basic settings of the fuel system, for example the type of its actuators | to `NeoFlSply_FuDataLib`, `NeoRailP_VDCo` |
| `NeoFlSply_FuDataLib` | Calculates fuel properties such as the density from temperature and pressure | from `NeoFuelT_VD`, `NeoRailP_VDCo`; to `NeoInjVlv_CalcET` |
| `NeoFlSply_Lib` | Offers helper functions, for example to convert a fuel mass into a volume | from `NeoFlSply_FuDataLib` |
| `NeoFlSply_AdpLcy` | Translates older interface values into the current ones, mainly for the rail pressure | from `NeoRailP_VDOfsTst`; to `NeoRailP_VDCo` |
| `NeoFlSys_FlDem` | Calculates how much fuel the injection system needs from the pre-supply pump | from `NeoInjSys_CtlQnt`, `NeoFuelT_VD`; to `NeoPSPCtl_Co` |
| `NeoFlSys_FlCons` | Calculates the fuel consumption of the engine for display and other functions | from `NeoInjSys_CtlQnt`, `NeoFlSply_FuDataLib`; to `NeoFlLvl_VDPlaus` |

##### NeoFlSply: low-pressure side

Here the measured values become a pump command. Several components form one control loop.

| Component | What it does | Works with |
|---|---|---|
| `NeoFuelT_DD` | Reads the fuel temperature sensor and checks its electrical signal | to `NeoInjVlv_Prep`, `NeoDFC` |
| `NeoFuelT_VD` | Offers the fuel temperature that all other functions use | from `NeoCEngDsT_VD`; to `NeoFlSply_FuDataLib`, `NeoFlSys_FlDem` |
| `NeoFuelP_DD` | Reads the sensor for the low fuel pressure and checks its electrical signal | from `NeoEnvP_VD`; to `NeoFuelP_VD`, `NeoLPSys_PCtl` |
| `NeoFuelP_VD` | Offers the filtered low fuel pressure or a replacement value | from `NeoFuelP_DD`; to `NeoFlSys_FlDem`, `NeoFuelP_VdMon` |
| `NeoFuelP_VdMon` | Belongs to the monitoring of the low fuel pressure | from `NeoFuelP_VD`, `NeoPSPCtl_Co` |
| `NeoLPSys_PSet` | Calculates the desired pressure on the low-pressure side | from `NeoInjSys_CtlQnt`, `NeoFuelT_VD`; to `NeoLPSys_PCtl` |
| `NeoLPSys_PCtl` | Controls the low fuel pressure and turns the error into a fuel flow | from `NeoLPSys_PSet`, `NeoFuelP_DD`; to `NeoPSPCtl_Co` |
| `NeoLPSys_CtlDiag` | Checks whether the control of the low fuel pressure works plausibly | from `NeoLPSys_PCtl`, `NeoFuelT_VD` |
| `NeoPSPCtl_Co` | Decides whether the pre-supply pump runs and how much it delivers | from `NeoFlSys_FlDem`, `NeoLPSys_PCtl`; to `NeoPSP_DDCo` |
| `NeoPSP_DDCo` | Drives the electric pre-supply pump and diagnoses its output | from `NeoPSPCtl_Co`, `NeoBattU_VD`; to `NeoFlSys_FlDem` |
| `NeoPSP_VDCo` | Handles the actuator protection of the pre-supply pump | from `NeoPSPCtl_Co`, `NeoDevLib_ActrPrt`; to `NeoPSP_DDCo` |
| `NeoFlSys_Deflate` | Coordinates how air is removed from the low-pressure circuit | from `NeoPSPCtl_Co`, `NeoRailP_VDCo`; to `NeoFlSys_DeflateTst` |

##### NeoFlSply: rail pressure

This group measures the pressure and drives the actuators.

| Component | What it does | Works with |
|---|---|---|
| `NeoRailP_DDCo` | Samples the rail pressure sensor and converts the voltage into a pressure | from `NeoEpmSeq_StateMn`; to `NeoRailP_VDCo` |
| `NeoRailP_VDCo` | Offers the filtered rail pressure to the injection and many other functions | from `NeoRailP_DDCo`; to `NeoInjCrv_Co`, `NeoInjVlv_QntMin` |
| `NeoRailP_VDGradMon` | Belongs to the monitoring of the rail pressure sensor | from `NeoRailP_DDCo` |
| `NeoRailP_VDOfsTst` | Determines the offset of the rail pressure sensor and gives a correction | from `NeoRailP_DDCo`; to `NeoFlSply_AdpLcy` |
| `NeoRail_Co` | Selects the air and engine temperatures that the rail functions use | from `NeoAirSys_AirTemp`, `NeoEngDa_TEng` |
| `NeoRail_SetPSubs` | Handles rail pressure set points that external functions request | from `NeoRailP_VDCo`; to `NeoRail_HiPresTst` |
| `NeoMeUn_DDCo` | Drives the metering unit in front of the high-pressure pump and diagnoses it | from `NeoBattU_VD`, `NeoFuelT_VD` |
| `NeoPCV_DDCo` | Drives the pressure control valve at the rail and diagnoses it | from `NeoRailP_VDCo`, `NeoBattU_VD`; to `NeoRailP_VDOfsTst` |
| `NeoRail_MonInjRels` | Belongs to the monitoring of the injection release | from `NeoRailP_DDCo`, `NeoRailP_VDCo` |
| `NeoRail_MonLib` | Offers shared helper functions for the monitoring of the rail pressure | – |

##### NeoFlSply: workshop tests

A tester starts these functions. Three of them use the same check of the running conditions, which comes from the injection system.

| Component | What it does | Works with |
|---|---|---|
| `NeoFlSys_DeflateTst` | Runs the removal of air as a test on request of the workshop | from `NeoEpm_Spd`; to `NeoFlSys_Deflate` |
| `NeoHPUn_DlvRateTest` | Tests whether the high-pressure pump delivers enough fuel | from `NeoInjSys_RunCondTst`, `NeoPCV_DDCo`, `NeoRailP_VDCo` |
| `NeoRail_HiPresTst` | Tests how the high-pressure system builds up and holds its pressure | from `NeoInjSys_RunCondTst`, `NeoRailP_VDCo`; to `NeoPCV_DDCo` |
| `NeoRail_TgtnssTest` | Tests the tightness of the high-pressure system | from `NeoInjSys_RunCondTst`, `NeoRailP_VDCo`, `NeoFuelT_VD` |

The folders `__NeoFlSply`, `__NeoFuelP`, `__NeoFuelT`, `__NeoHPUn`, `__NeoLPSys`, `__NeoMeUn`, `__NeoPCV`, `__NeoPSP`, `__NeoPSPCtl`, `__NeoRail` and `__NeoRailP` hold only shared headers.

##### NeoFlDev: devices at tank and filter

This small package covers two devices. [Fuel devices](../../12_Application-Software/03_Fuel-and-Injection/01_learning/06_fuel_devices.md) explains the layers.

| Component | What it does | Works with |
|---|---|---|
| `NeoFlLvl_DD` | Gives the tank level and the state of its source to the layer above | to `NeoFlLvl_VD`, `NeoFlLvl_VDPlaus` |
| `NeoFlLvl_VD` | Offers the tank level and states such as full or empty | from `NeoFlLvl_DD`, `NeoVehV_VD`; to `NeoFlLvl_VDPlaus` |
| `NeoFlLvl_VDPlaus` | Checks the plausibility of the tank level and reports refuelling | from `NeoFlLvl_VD`, `NeoFlSys_FlCons`; to `NeoCoPOM_OpMode` |
| `NeoFlFWLvl_DD` | Reads the sensor for water in the fuel filter | to `NeoFlFWLvl_VD` |
| `NeoFlFWLvl_VD` | Forms the checked information about water in the fuel filter | from `NeoFlFWLvl_DD`, `NeoT15_Vld2Lcy` |

The folders `__NeoFlDev`, `__NeoFlFWLvl` and `__NeoFlLvl` hold only shared headers.

#### 3. Worked Example

**Task:** the low fuel pressure stays below its desired value. Where do you look?

1. Open `NeoLPSys_PCtl`. It compares the desired and the measured pressure, so it shows both sides of the problem.
2. Check its inputs. The desired value comes from `NeoLPSys_PSet`, the measured one from `NeoFuelP_DD`. If the measured value is wrong, the pump is innocent.
3. If both are right, go forward. The controller gives its fuel flow to `NeoPSPCtl_Co`. This component also reads the fuel demand from `NeoFlSys_FlDem`. Compare both with its result.
4. The last step is `NeoPSP_DDCo`. It turns the demand into a command for the pump, and it reads a correction for the battery voltage from `NeoBattU_VD`.
5. If the command is right but the pressure is not, look outside the software: pump, filter or pipe.

You have checked six components. The rail pressure functions were not needed, because they belong to the other side of the high-pressure pump.

#### 4. Elsewhere
In AUTOSAR terms, the components with `_DD` and `_DDCo` are close to sensor and actuator software components, and the others are application software components. A gasoline engine with direct injection has the
same two pressure sides. With port injection there is no high-pressure side, so mainly the pump logic, the tank level and the consumption remain.

**Related**
- [How to read the function map](01_how_to_read_the_map.md)
- [Fuel supply and rail pressure](../../12_Application-Software/03_Fuel-and-Injection/01_learning/05_fuel_supply_and_rail_pressure.md)
- [NeoFlSply in the package atlas](../../18_Package-Atlas/06_Fuel-System/01_learning/01_NeoFlSply.md)
- [Function map: injection set points and system](06_injection_setpoints_and_system.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
