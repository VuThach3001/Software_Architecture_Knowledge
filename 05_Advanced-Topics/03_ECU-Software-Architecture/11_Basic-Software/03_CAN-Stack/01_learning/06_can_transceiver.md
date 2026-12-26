---
id: ecu-bsw-can-stack-n-06-can-transceiver
title: CAN transceiver
kind: concept
packages: [NeoCanStack, configuration_output, NeoIoExtDev]
sources:
  spec:
    - { release: R19-11, document: SWS_CANTransceiverDriver, section: "1, 7.1, 7.1.1, 8.3.1, 8.3.2, 8.4.1" }
    - { release: R19-11, document: SWS_CANInterface, section: "8.4.9" }
    - { release: R19-11, document: SWS_CANStateManager, section: "7.1" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv_OpMode.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv_MainFunction.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv_Init.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_InternalStateTransition.c" }
    - { package: configuration_output, path: "_neoout/CanTrcv_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/CanTrcv_Cfg.c" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev" }
status: reviewed
---

# Cornell Notes

## Topic: CAN transceiver

### Cue Column
- When does CanTrcv call another driver instead of the hardware?
- What does a successful return of the mode request really promise?
- Why must the configured modes fit the device?
- Why does start-up need three rounds of the main functions?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["CanSM"] -->|"request NORMAL"| I["CanIf"]
  I --> T["CanTrcv<br/>stores the request"]
  T -->|"main function"| W["Function table"]
  W --> X["Device driver<br/>other package"]
  X -->|"command"| H["Device with<br/>CAN transceiver"]
  H -.->|"mode read back"| T
  T -.->|"indication"| I
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#3d3300
  class S srv
  class I,T,W ecu
  class X,H cdd
```
*CanTrcv manages the request. When the transceiver is part of a larger device, another package talks to the hardware.*

The controller thinks in bits. The **transceiver** turns bits into voltages on two wires. It has a
normal mode and one or more modes that save power. The basics are in
[CAN driver and transceiver](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md).

#### 2. In the Reference Package

##### Two kinds of hardware
A transceiver can be a chip of its own, or it can be one function inside a larger device. The standard
names system basis chips as an example of the second kind: power supply, a watchdog and the CAN transceiver
share one housing and one interface.

| | Separate transceiver | Part of a larger device |
|---|---|---|
| Who owns the hardware access? | CanTrcv, through pins or SPI | The driver of the device |
| Channel type in this package | Pin or SPI access | **CDD**, complex driver |
| What CanTrcv does | Writes to the chip | Calls the other driver |

`NeoCanStack/CanTrcv` supports both. For the second kind it reaches the other driver through a
generated **table of functions**: set mode, get mode, wake-up reason, init and so on. The table lets CanTrcv
work with any device driver, and drivers for external devices are collected in the package
`NeoIoExtDev`. A project fills only the entries that its device needs.

This split has a clear reason. Two drivers that write to the same device would disturb each other. With
one owner, all accesses go through one place.

##### A mode change has two halves

| Half | Where | What |
|---|---|---|
| Request | `CanTrcv_SetOpMode`, called by CanSM through CanIf | Stores the wish and returns |
| Work | `CanTrcv_MainFunction`, cyclic | Sends the command, **reads the mode back**, compares |

`CanIf_TrcvModeIndication` follows only when the mode that was read back equals the request. So the
indication is a proof, and the return value is not. If the transceiver is already in the requested mode, the
indication comes at once, inside the request.

CanSM waits for this indication before it goes on. The standard tells it to repeat a request that is not
answered, and to report a runtime error after a configured number of repetitions
(SWS_CANStateManager 7.1, `SWS_CanSM_00385`).

##### Modes and hardware
The standard knows three modes: NORMAL, STANDBY and SLEEP (7.1). Not every device has all of them. When you
configure a channel, compare the modes in the configuration with the data sheet of the device. This is
especially important for the initial mode, because `CanTrcv_Init` may choose only SLEEP or STANDBY.

| Topic | The standard | This package |
|---|---|---|
| Indication | After the mode has been reached (7.1.1) | Same, proved by reading back |
| Request for the current mode | Allowed, no error (7.1.1) | Same, indication at once |
| Access to the hardware | Pins or SPI | Also through the driver of another package |

#### 3. Worked Example

The example uses the **invented** ECU of [note 01](01_can_package_tour.md). ComM, CanSM and CanTrcv run in this
order in a 10 ms task.

**Start-up.** The initialisation code can call these main functions itself, several times in a row, before the
tasks start. How many rounds are needed to reach "no communication"?

| Round | CanSM | CanTrcv |
|---|---|---|
| 1 | Requests NORMAL | Switches to NORMAL |
| 2 | Requests STANDBY | Switches to STANDBY |
| 3 | Reaches "no communication" | Nothing to do |

The standard path to "no communication" goes through NORMAL before STANDBY. Each switch needs one round,
and the final state needs one more. So **three** rounds are enough. Without the loop the same steps would
take three activations of the 10 ms task. From the first to the third that is 2 × 10 = **20 ms**.

**Going online.** ComM asks for full communication.

| Activation | Steps |
|---|---|
| First | CanSM requests NORMAL. CanTrcv runs next in the same task, switches and indicates |
| Second, 10 ms later | CanSM sees the indication, starts the controller, sets the PDU mode to online |

So the best case is 10 ms. If CanTrcv ran *before* CanSM in the task, the request would wait for the next
activation, and the same change would need 20 ms.

**Debugging hint.** The return value `E_OK` of a mode request says "stored", not "done". If CanSM does not
reach full communication, look for the missing indication. Then check the link to the device.

#### 4. Elsewhere

A simple board has a separate transceiver with one standby pin. One digital output is enough, and the
mode changes in microseconds. A transceiver on SPI offers more, such as wake-up by a chosen frame, but
each step takes a transfer. The combined device saves space and a pin. The price is that one driver
must share the device between the power supply and CAN.

**Related**
- [04 · CAN state manager and bus off](04_can_state_manager_and_bus_off.md)
- [05 · CAN network management](05_can_network_management.md)
- [Complex drivers](../../12_Complex-Drivers/README.md)
- [State manager init lists](../../../08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md)
- [General · CAN driver and transceiver](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
