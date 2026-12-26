---
id: ar-communication-stack-n-05-can-driver-and-transceiver
title: CAN driver and transceiver
kind: concept
packages: [configuration_output, NeoCanStack]
sources:
  spec:
    - { release: R19-11, document: SWS_CANDriver, section: "7.1, 7.2, 7.3, 7.5, 7.6, 8.2.2, 8.3.3.1, 8.5.1.1" }
    - { release: R19-11, document: SWS_CANTransceiverDriver, section: "7.1, 7.2, 7.3, 8.3.2, 8.3.3" }
  code:
    - { package: configuration_output, path: "_neoout/Can.c" }
    - { package: configuration_output, path: "_neoout/Can_Cfg.h" }
    - { package: configuration_output, path: "_neoout/CanTrcv_Cfg.h" }
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv_OpMode.c" }
status: reviewed
---

# Cornell Notes

## Topic: CAN driver and transceiver

### Cue Column
- Why check both the controller and the transceiver?
- Which handle ties a confirmation to a write?
- What can cause CAN_BUSY?
- How can polling affect a measured delay?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant I as CanIf
  participant T as CanTrcv
  participant D as Can
  I->>T: CanTrcv_SetOpMode to NORMAL
  T-->>I: CanIf_TrcvModeIndication
  I->>D: Can_SetControllerMode to STARTED
  D-->>I: CanIf_ControllerModeIndication
  Note over I,D: Assume transmission is enabled
  I->>D: Can_Write with data and handle
  D-->>I: E_OK
  Note over I,D: Hardware completes transmission
  D->>I: CanIf_TxConfirmation with saved handle
```
*This successful example shows the two mode indications and the write result. The final callback reports a separate event after transmission.*

A controller reports that it has started. The wheel speed frame is still missing from the bus. Before
inspecting the two bytes of speed data, check whether the transceiver is in a mode that allows
communication.

The **CAN driver** (`Can`) manages the controller that sends and receives frames. It programs the
hardware buffers and reports events to the CAN interface (`CanIf`). The **CAN transceiver driver**
(`CanTrcv`) manages the operating mode of the device that connects the controller to the physical bus. A
normal frame takes that physical path even though the software makes no call to `CanTrcv` for each
payload.

##### Check two independent modes

After `Can_Init` the driver is ready and the initialized controllers are stopped. Each controller needs
its own start request. When investigating startup, match the controller in `Can_SetControllerMode` with
the corresponding `CanIf_ControllerModeIndication`. A register change can take time to take effect.
Recording the request alone leaves the outcome open.

| Device | Mode | Consequence for the trace |
|---|---|---|
| Controller | STOPPED | The controller does not participate on the bus |
| Controller | STARTED | The controller can participate on the bus |
| Transceiver | NORMAL | The physical interface permits full communication |
| Transceiver | STANDBY | Normal communication stops, with wakeup possible |
| Transceiver | SLEEP | Normal communication stops and power may be removed |

The transceiver has its own identifier and its own mode indication. A successful return from the
asynchronous `CanTrcv_SetOpMode` means the driver accepted the request. Look for
`CanIf_TrcvModeIndication` when the requested mode is reached. A successful `CanTrcv_GetOpMode` can also
establish the current mode.

This distinction matters during shutdown too. To move a transceiver from normal operation to sleep, first
request standby, then request sleep once standby is established. Check hardware support for the requested
modes. A controller can even have a logical sleep state while its hardware remains stopped. Reading that
controller state tells you little about the power supplied to the transceiver.

##### Follow a write through the controller

For an ordinary transmission with the data already available, `CanIf` passes `Can_Write` a hardware
transmit handle (HTH) and a description of the frame. The HTH selects the transmit resource. With
multiplexed transmission one handle can cover several hardware objects. The frame description carries the
CAN identifier, length, data pointer and a software PDU handle.

These identifiers answer different questions. Use the CAN identifier to find a frame in a bus recording.
Use the HTH to investigate competition for a controller buffer. Use `swPduHandle` to match a successful
transmission to the software PDU in `CanIf_TxConfirmation`. The driver saves that handle while the
request is pending.

| Return from Can_Write | What to check next |
|---|---|
| `E_OK` | The driver accepted the write. Look for completion |
| `CAN_BUSY` | Check buffer occupancy and overlapping calls on this HTH |
| `E_NOT_OK` | Check the request and driver setup, including initialization and the configured handle |

The call is nonblocking. If the selected buffer is busy, the driver leaves the existing transmission
alone. A preempting call on the same HTH can also receive `CAN_BUSY` if the driver cannot handle it
concurrently. Treat that return as evidence about this attempt. To establish a later transmission, find
another accepted attempt and its confirmation.

##### Locate the observation point

An interrupt handler can report transmit completion. With polling, `Can_MainFunction_Write` checks for
it. In either case the callback time includes the time it took software to notice completion. On
reception the driver similarly uses an interrupt or polling to report the received frame through
`CanIf_RxIndication`, including the controller, hardware object, CAN identifier and received data.

> [!TIP]
> Capture the write result, the bus timestamp and the confirmation on a common clock. A long interval after the frame is already on the bus points toward completion reporting.

#### 2. In the Reference Package

In the reference package, find `Can_Write` and the calls to `CanIf_TxConfirmation` in `_neoout/Can.c`.
The generated `Can_Cfg.h` in the same folder sets the maximum number of transmit handles.

Now open `NeoCanStack/CanTrcv/CanTrcv_OpMode.c`. It contains the set and get operations and calls to
`CanIf_TrcvModeIndication`. The generated `_neoout/CanTrcv_Cfg.h` sets the number of transceivers. The
two numbers need not match. An **invented** bus with five transmit handles still needs only one
transceiver, because many transmit handles can share a physical connection.

#### 3. Worked Example

Suppose a wheel speed frame on Classic CAN uses identifier `0x321`. A write at 10 ms returns `CAN_BUSY`.
A retry at 11 ms returns `E_OK`. The controller completes transmission at 12 ms. Assume the driver polls
this hardware object at 10 and 15 ms and reports completion immediately on detection.

The delay from the accepted attempt to confirmation is 4 ms. One millisecond elapsed before hardware
completion and three more elapsed before the next poll. Measuring from the first attempt would add a
further millisecond of waiting for a retry. Each interval points to a different part of the system.

#### 4. Elsewhere

On a small board a single application function might enable the transceiver and fill the controller
buffer. Instrument the enable operation, the buffer request and the completion flag separately. Those
observations still distinguish an unavailable physical path from a busy controller and a delayed report.

**Related**
- [04 · CAN interface](04_can_interface.md)
- [06 · CAN state manager](06_can_state_manager.md)
- [Reference package · CAN Stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
