---
id: ar-communication-stack-n-06-can-state-manager
title: CAN state manager
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANStateManager, section: "7.1, 7.2, 7.2.6, 7.2.7, 7.2.8, 7.2.13, 7.2.14, 7.2.15, 7.2.20, 7.2.22, 7.2.23, 8.3.3, 8.3.4, 8.3.9, 8.3.10, 8.3.11, 8.4.1" }
    - { release: R19-11, document: SWS_COMManager, section: "9.4" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_RequestComMode.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_Main.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_ControllerBusoff.c" }
    - { package: configuration_output, path: "_neoout/CanSM_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: CAN state manager

### Cue Column
- What does an accepted mode request establish?
- Which indications complete startup?
- Why can a silent indication have two causes?
- When can transmission resume after bus-off?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  state "No communication" as Off
  state "Preparing full communication" as Starting
  state "Full communication" as Full
  state "Silent communication" as Silent
  state "Preparing no communication" as Stopping
  Off --> Starting : Full requested
  Starting --> Full : Required modes reached
  Full --> Silent : Silent requested
  Silent --> Full : Full requested
  Silent --> Stopping : No communication requested
  Full --> Stopping : Direct shutdown request
  Stopping --> Off : Shutdown complete
```
*These are selected paths for one CAN network after initialization. The two preparation states explain why a request and its completion can appear at different times.*

The communication manager asks for full communication on a CAN network. The request succeeds, but a trace
still shows no outgoing wheel speed frames. Did startup fail? The answer depends on which step the trace
captured.

The **CAN state manager** (`CanSM`) runs a state machine for each configured CAN network. It takes
communication requests from the communication manager (`ComM`) and uses the CAN interface (`CanIf`) to
put the associated controllers and transceiver into the necessary modes. It also reports changes to the
basic software mode manager (`BswM`). A single network request can therefore lead to several hardware
requests and several indications.

##### Read a request as the beginning of a transition

`CanSM_RequestComMode` takes a network handle and a desired communication mode. Its return value answers
whether CanSM accepted the request. The service is asynchronous. A valid network handle matters, as does
the point in startup when the call occurs. CanSM denies the request while that network is still
completing its initial transition after `CanSM_Init`.

For the initiating side of the exchange, see the CAN request sequence in SWS_COMManager section 9.4. For
an accepted request, find the next `ComM_BusSM_ModeIndication` for the same channel and inspect its mode.
You can also query the current communication mode with `CanSM_GetCurrentComMode`. If the result still
differs from the request, inspect the intermediate steps.

| Observation | What it establishes |
|---|---|
| Full communication requested | ComM wants the network available |
| `E_OK` returned | CanSM accepted the request |
| Controller started indication | One identified controller reached its target |
| Full communication indicated to ComM | CanSM reported the network mode |

##### Trace a normal startup

Consider a network with a transceiver and one controller, starting from no communication. CanSM requests
normal transceiver operation through `CanIf_SetTrcvMode`. Look for `CanSM_TransceiverModeIndication` for
that device. A network without a configured transceiver skips this exchange.

CanSM next establishes the stopped controller state and then the started state, requesting changes
through `CanIf_SetControllerMode` where needed. Match each `CanSM_ControllerModeIndication` to its
controller and target mode. With multiple controllers on a network, the first start indication can leave
another controller outstanding.

An accepted lower-layer request can still leave CanSM waiting for its indication. A timeout can lead to
another attempt. Repeated failures beyond the configured repetition limit produce a mode request timeout
error. Include the scheduled `CanSM_MainFunction` in the trace when investigating delays.

For an active ECU, entry into full communication puts the controllers' PDU channels online through
`CanIf_SetPduMode`. The ECU passive option changes this behavior. When tracing the ordinary active case,
look for `CANIF_ONLINE` and the full communication indication. A particular wheel speed frame still needs
a transmit request of its own.

##### Explain a silent indication

During an orderly transition from full to silent communication, CanSM selects `CANIF_TX_OFFLINE` and
reports silent communication. The network can subsequently return to full communication or proceed toward
no communication. A direct request for no communication can also start shutdown from full communication.

A bus-off event during full communication gives a second explanation for a silent indication. The
callback `CanSM_ControllerBusOff` identifies the affected controller. CanSM reports bus-off to BswM and
silent communication to ComM. Recovery proceeds within the full communication state machine. An engineer
seeing only the ComM trace could mistake that recovery for an orderly shutdown.

| Recovery checkpoint | Evidence |
|---|---|
| Fault detected | Bus-off callback and affected controller |
| Restart completed | Required controller start indications |
| Transmission permitted again | Recovery delay satisfied and PDU mode restored |
| Recovery checked | Configured confirmation polling or elapsed observation time |

The recovery delay depends on the number of retries since the previous successful recovery check. At the
configured threshold the second delay applies. With additional delay disabled, measure the selected
interval from the latest bus-off event. The controller restart can occupy part of that same interval.

#### 2. In the Reference Package

In the reference package, `_neoout/CanSM_Cfg.h` sets the number of CAN networks and CAN controllers and
the switch for transceiver support. Under `NeoCanStack/CanSM/`, start with the request handler in
`CanSM_RequestComMode.c`. Next inspect `CanSM_Main.c` for the scheduled processing and
`CanSM_ControllerBusoff.c` for the callback and recovery logic. The latter file contains both controller
mode and PDU mode requests.

#### 3. Worked Example

All times here are **invented**. Assume a bus-off event at 100 ms, a first recovery delay of 200 ms
and no additional delay. The controller restart indication arrives at 130 ms. Assume the network
still needs full communication and CanSM can act exactly when the delay expires.

The earliest return to online operation in this example is 300 ms. At controller restart, 30 ms of the
recovery interval have already passed. Only 170 ms remain. Starting a fresh 200 ms timer at the restart
indication would predict 330 ms and overestimate the interruption.

If the restart indication arrives at 320 ms instead, the delay alone cannot restore transmission at 300
ms. Both conditions must hold. On a target, also record the processing instant when CanSM acts on them.

#### 4. Elsewhere

A standalone controller might manage recovery in a periodic service routine. Record the fault time, the
successful restart and the instant when transmission is enabled. Those observations let you separate a
slow restart from an intentional recovery delay.

**Related**
- [04 · CAN interface](04_can_interface.md)
- [05 · CAN driver and transceiver](05_can_driver_and_transceiver.md)
- [07 · Network management](07_network_management.md)
- [Communication manager](../../07_Mode-Management/01_learning/03_communication_manager.md)
- [Reference package · CAN Stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
