---
id: ecu-function-map-n-17-powertrain-speed-and-driver-requests
title: "Function map: powertrain, speed and driver requests"
kind: concept
packages: [NeoPwrTrn, NeoSpdCtl, NeoDrAs, NeoPtDev]
sources:
  code:
    - { package: NeoPwrTrn, path: "NeoPwrTrn" }
    - { package: NeoSpdCtl, path: "NeoSpdCtl" }
    - { package: NeoDrAs, path: "NeoDrAs" }
    - { package: NeoPtDev, path: "NeoPtDev" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: powertrain, speed and driver requests

### Cue Column
- Which component passes the request to start or stop the engine on?
- Where does a function get the gear, the torque ratio and the grip?
- Which way does a starter command take, and how does the feedback come back?
- Which component provides the idle speed, and which one corrects the torque at idle?
- Why is the road inclination a component of its own?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  NET["Vehicle network:<br/>gearbox, driver,<br/>vehicle computer"] --> OP["Operating<br/>strategy"]
  NET --> PT["Gear, ratio,<br/>grip"]
  NET --> SPD["Desired<br/>idle speed"]
  NET --> GOV["Idle governor"]
  OP --> STA["Starter control"]
  NET --> STA
  STA <--> DEV["Starter device"]
  OP --> ENG["Engine state<br/>and engine start"]
  DEV --> ENG
  PT --> USE["Torque, injection,<br/>charging"]
  GOV --> TQ["Torque<br/>coordination"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  class OP,PT,SPD,STA,ENG,USE,GOV,TQ app
  class NET,DEV ecu
```
*Requests come in from the left. They become a start command, a torque or information for other functions.*

The engine is one part of a larger machine. The gearbox, the clutch, an electric motor and the driver all have a wish, and the wishes change every moment. This area is the **door between the powertrain and the engine software**. It answers four questions:

1. **Shall the engine run?** A request to start or stop arrives, is checked, and goes on to the engine state and to the starter.
2. **How is the engine connected to the wheels?** The gear, the torque ratio and the grip tell other functions what a torque of the engine means for the vehicle.
3. **How fast shall the engine turn?** At idle, a small governor holds a desired speed by asking for a little more or less torque.
4. **What does the road do?** One component provides the inclination.

The area also contains the starter as a device: the command goes out, and the feedback of the power stages comes back.

Most components here are short. Their value is not a difficult calculation. They give one checked value a fixed name, so that all readers use the same one.

#### 2. In the Reference Package

A row does not mean that a project uses the component. The software supports several powertrains and starting systems.
`NeoComScl_NetMtrx` is the source of many inputs: it exchanges scaled signals with the vehicle network.

##### NeoPwrTrn: operating strategy

| Component | What it does | Works with |
|---|---|---|
| `NeoIgnLck_SetData` | Prepares the ignition information from the wire and from the network | from `NeoT15_Vld2Lcy`, `NeoComScl_NetMtrx` |
| `NeoCoPOM_OpMode` | Derives the operating strategy: start or stop the engine, and with which device | from `NeoComScl_NetMtrx`, to `NeoCoEng_StEng`, `NeoStrtCtl_StA` |
| `NeoPtCoornEng_ModCmb` | Derives how ready the engine shall be from the request to start or stop | from `NeoCoPOM_OpMode`, to `NeoCoEng_Mon`, `NeoPSPCtl_Co` |
| `NeoPtCoornSpd_CmbEng` | Coordinates the desired engine speed from the view of the powertrain | from `NeoSpdCtl_Adpr`, to `NeoCoPOM_OpMode`, `NeoEngStrt_StrtEnd` |
| `NeoSSEUI_SetData` | Provides the coded start-stop setting and values for special vehicle modes | from `NeoBasSvrAppl_Cod`, `NeoPT_SetData`, to `NeoBasSvrAppl_Ifc` |

##### NeoPwrTrn: connection to the wheels

| Component | What it does | Works with |
|---|---|---|
| `NeoPT_SetData` | Provides the state of the drive and of torque interventions from outside | from `NeoComScl_NetMtrx`, to `NeoCoVeh_ModeCoord`, `NeoEngReq_TPMod` |
| `NeoPT_Grip` | Reports whether engine and wheels are connected | from `NeoComScl_NetMtrx`, `NeoActMod_Q2Trq`, to `NeoEMCtl_ValCalc` |
| `NeoPT_TrqRat` | Provides the torque ratio between engine and wheels, without the axle drive | from `NeoComScl_NetMtrx`, to `NeoTAA_Ctl` |
| `NeoTra_GearInfo` | Provides present gear, target gear and the direction of a gear shift | from `NeoComScl_NetMtrx`, to `NeoInjCrv_Co`, `NeoTCPrt_ChrgNoiDet` |
| `NeoTra_TypeInfo` | Provides the type of gearbox for other functions | to `NeoTCPrt_ChrgNoiDet` |
| `NeoPTDist_Dyn` | Prepares a request for the dynamic sharing of torque in a hybrid | from `NeoComScl_NetMtrx` |
| `NeoPTDist_DynStReq` | Derives a status request for this sharing from the same signal | from `NeoComScl_NetMtrx` |
| `NeoEngPrt_TMFWShOff` | Belongs to the protection of the dual-mass flywheel | – |

##### NeoPwrTrn: starter control

| Component | What it does | Works with |
|---|---|---|
| `NeoStrtCtl_StA` | Controls the starter with an automatic start sequence | from `NeoCoPOM_OpMode`, `NeoComScl_NetMtrx`, to `NeoStrt_VD` |
| `NeoStrtCtl_RmtStrt` | Evaluates the request for a remote start | – |

Header-only components are `__NeoPwrTrn`, `__NeoCoPOM`, `__NeoStrtCtl`, `__NeoTMFW` and `__NeoTra`.

##### NeoPtDev: starter as a device

The order follows the command to the hardware and the feedback to the application.

| Component | What it does | Works with |
|---|---|---|
| `NeoStrt_VD` | Forms the desired state of the power stages and checks the feedback | from `NeoStrtCtl_StA`, to `NeoStrt_DD` |
| `NeoStrt_DD` | Reads state and electrical diagnosis of the power stages for the starter relay | from `NeoStrt_VD`, `NeoBattU_DD`, to `NeoStrt_VD` |
| `NeoT50_DD` | Reads the electrical start signal that switches the starter on | to `NeoStrtCtl_StA`, `NeoStrt_VD` |
| `NeoStrt_VDModel` | Tells other functions which kind of starting device is active | from `NeoStrtCtl_StA`, `NeoCoPOM_OpMode`, to `NeoEngStrt_StrtCoor` |

Header-only components are `__NeoStrt` and `__NeoT50`.

##### NeoSpdCtl: engine speed

This package is about the speed of the engine, not about the speed of the vehicle.

| Component | What it does | Works with |
|---|---|---|
| `NeoSpdCtl_Adpr` | Provides the desired idle speed and its distance to the actual speed | from `NeoComScl_NetMtrx`, `NeoEpm_Spd`, to `NeoPtCoornSpd_CmbEng` |
| `NeoLIGov_PGovr` | Calculates the proportional torque correction of the idle governor | from `NeoComScl_NetMtrx`, `NeoEpm_Spd`, to `NeoCoETS_TrqCalc` |
| `NeoHLSDem_NMaxPTCoord` | Coordinates the highest permitted speed for the whole powertrain | from `NeoHLSDem_NMaxEng` |
| `NeoHLSDem_MonOBD` | Belongs to the on-board diagnosis of the idle speed control | from `NeoSpdCtl_Adpr`, `NeoLIGov_PGovr` |

`__NeoSpdCtl` holds the shared header only.

##### NeoDrAs: driver assistance

| Component | What it does | Works with |
|---|---|---|
| `NeoACCI_FrcRoad` | Converts the inclination of the road into an angle for the application | from `NeoComScl_NetMtrx` |

`__NeoDrAs` holds the shared header only.

#### 3. Worked Example

**Task:** the driver asks for a start, but the starter does not turn. Which components do you open?

1. Start in the middle, at `NeoStrtCtl_StA`. It controls the starter. Does it give a command to `NeoStrt_VD`?
2. **No command:** go back to its inputs. The request to start the engine comes from `NeoCoPOM_OpMode`, the request to use the starter from `NeoComScl_NetMtrx`, and the engine state from `NeoCoEng_StEng`.
3. **Command is there:** go forward to the device. `NeoStrt_DD` returns the state and the diagnosis of the power stages, and `NeoT50_DD` reads the electrical start signal. A fault in the wiring shows up here.
4. **Starter turns, but the start functions do not notice it:** open `NeoStrt_VDModel`. It tells `NeoEngStrt_StrtCoor` which starting device is active.

One look at the command in the middle removes half of the components from the search. What happens after the starter turns belongs to [note 13](13_engine_coordination_and_start.md).

#### 4. Elsewhere

AUTOSAR describes a powertrain coordinator above the engine, the gearbox and the electric machines. In that picture the components of `NeoPwrTrn` are the interface of the engine to this coordinator. If the coordinator runs in a central vehicle computer,
the engine ECU mainly receives requests and checks them. In a vehicle without such a computer the same component names can hold much more logic.

**Related**
- [01 · How to read the function map](01_how_to_read_the_map.md)
- [13 · Engine coordination and start](13_engine_coordination_and_start.md)
- [14 · Torque and engine values](14_torque_and_engine_values.md)
- [Powertrain coordination](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/01_powertrain_coordination.md)
- [Speed control](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/05_speed_control.md)
- [Driver assistance interface](../../12_Application-Software/07_Vehicle-and-Powertrain/01_learning/06_driver_assistance_interface.md)
- [NeoPtDev](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/12_NeoPtDev.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
