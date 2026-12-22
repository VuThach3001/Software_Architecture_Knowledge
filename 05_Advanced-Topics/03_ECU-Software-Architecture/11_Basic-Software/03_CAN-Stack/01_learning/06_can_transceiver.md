---
id: ecu-bsw-can-stack-n-06-can-transceiver
title: CAN transceiver
kind: concept
packages: [NeoCanStack, configuration_output, NeoIoExtDev]
sources:
  spec:
    - { release: R19-11, document: SWS_CANTransceiverDriver, section: "7.1, 7.1.1, 8.3.1, 8.3.2, 8.4.1" }
    - { release: R19-11, document: SWS_CANInterface, section: "8.4.9" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv_OpMode.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv_MainFunction.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv_Init.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_InternalStateTransition.c" }
    - { package: configuration_output, path: "_neoout/CanTrcv_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/CanTrcv_Cfg.c" }
    - { package: configuration_output, path: "_neoout/CanTrcv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neonmappl_std_comm_lcfg.c" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev" }
status: draft
---

# Cornell Notes

## Topic: CAN transceiver

### Cue Column
- Why does this ECU have no separate transceiver chip driver?
- What does a successful return of the mode request really promise?
- Which configured mode can the hardware not reach?
- Why does start-up call three main functions three times?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["CanSM"] -->|"request NORMAL"| I["CanIf"]
  I --> T["CanTrcv<br/>stores the request"]
  T -->|"main function"| W["Function table"]
  W --> X["Device driver<br/>other package"]
  X -->|"serial command"| H["Device<br/>supply and CAN transceiver"]
  H -.->|"mode read back"| T
  T -.->|"indication"| I
  classDef srv fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef cdd fill:#fff3b0,color:#3d3300
  class S srv
  class I,T,W ecu
  class X,H cdd
```
*CanTrcv manages the request. Another package talks to the hardware.*

The controller thinks in bits. The **transceiver** turns bits into voltages on two wires. It has a
normal mode and one or more modes that save power. The basics are in
[CAN driver and transceiver](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md).

#### 2. In the Reference Package

**There is no transceiver chip of its own.** The transceiver is one function inside a larger
`<Device>` that also supplies power. A driver in `NeoIoExtDev` owns that device. CanTrcv must not
write to it directly, so the channel has the type **CDD**, complex driver.

The package also holds code templates for two dedicated transceiver types. Both are switched off in
this configuration, and so are the SPI and pin access paths.

CanTrcv reaches the other driver through a generated table of functions:

| Table entry | Used here |
|---|---|
| Set mode, get mode | Yes |
| Wake-up reason, check wake-up | Filled, but wake-up by CAN is configured off |
| Set wake-up mode | Filled, but the device driver only reports "not supported" |
| Init, main function, the rest | Empty |

**A mode change has two halves.**

| Half | Where | What |
|---|---|---|
| Request | `CanTrcv_SetOpMode`, called by CanSM through CanIf | Stores the wish and returns |
| Work | `CanTrcv_MainFunction`, 5 ms task | Sends the command, **reads the mode back**, compares |

`CanIf_TrcvModeIndication` follows only when the mode that was read back equals the request. When it
differs, CanTrcv drops the request without a report of its own. CanSM sees no indication and asks again after 5 ms.
CanSM also has a limit of 100, but it counts only requests that are **refused** with `E_NOT_OK`. A
missing indication does not count.

If the transceiver is already in the requested mode, the indication comes at once, inside the request.

**SLEEP exists only on paper.** The device driver knows NORMAL and STANDBY and refuses SLEEP. Yet the
configured initial mode is SLEEP. The init entry of the table is empty, so nothing is sent to the
hardware. SLEEP is just a value in RAM. It makes the first NORMAL request count as a real change.

| Topic | The standard | This package |
|---|---|---|
| Init | Moves to SLEEP or STANDBY (7.1) | Writes a RAM value, no command |
| Indication | After the mode has been reached (7.1.1) | Same, proved by reading back |
| Request for the current mode | Allowed, no error (7.1.1) | Same, indication at once |

#### 3. Worked Example

**Start-up.** ComM, CanSM and CanTrcv should run in the 5 ms task. But the initialisation code calls
their main functions itself, three times in a row. Why three?

| Round | CanSM | CanTrcv |
|---|---|---|
| 1 | Requests NORMAL | Switches to NORMAL |
| 2 | Requests STANDBY | Switches to STANDBY |
| 3 | Reaches "no communication" | Nothing to do |

The standard path to "no communication" goes through NORMAL before STANDBY. Each switch needs one round,
and the final state needs one more. Without the loop the same steps would take three activations of
the 5 ms task. From the first to the third that is 2 × 5 = **10 ms**. The loop finishes them before the
tasks start.

**Going online.** ComM asks for full communication.

| Activation | Steps |
|---|---|
| First | CanSM requests NORMAL. CanTrcv runs next in the same task, switches and indicates |
| Second, 5 ms later | CanSM sees the indication, stops and starts the controller, sets the PDU mode to online |

So the best case is 5 ms. If one read-back fails, add 5 ms for each new try.

**Debugging hint.** The return value `E_OK` of a mode request says "stored", not "done". If CanSM hangs
before full communication, look for the missing indication. Then check the serial link to the device.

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
