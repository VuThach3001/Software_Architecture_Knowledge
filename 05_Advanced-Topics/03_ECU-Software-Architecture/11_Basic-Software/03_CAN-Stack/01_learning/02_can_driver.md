---
id: ecu-bsw-can-stack-n-02-can-driver
title: CAN driver
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANDriver, section: "7.3.6, 7.5, 7.6.1, 7.11.2" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Src_c.xpt" }
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Reg.h" }
    - { package: configuration_output, path: "_neoout/Can.c", symbols: [Can_Write, Can_SetControllerMode, Can_MainFunction_BusOff] }
    - { package: configuration_output, path: "_neoout/Can_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Can_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: CAN driver

### Cue Column
- Which events use an interrupt, and which one is polled?
- Where do the 1,904 bytes of message RAM go?
- Why does every extended frame on the bus cost an interrupt?
- How long may the receive interrupt be late before a frame is lost?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  RX["Frame from bus A"] --> F{"35 filters"}
  F -->|"match"| Q["Receive FIFO 0<br/>64 places"]
  F -->|"no match"| X["Dropped in hardware"]
  Q -->|"interrupt"| L["Read loop<br/>copy, then acknowledge"]
  L --> C["CanIf_RxIndication"]
  W["Can_Write"] --> B["25 transmit buffers"]
  B --> E["Transmit event FIFO<br/>32 places"]
  E -->|"interrupt"| K["CanIf_TxConfirmation"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  class F,Q,L,W,B,E,X mcal
  class C,K ecu
```
*Two FIFOs feed one interrupt. Bus-off is missing here on purpose: a task polls for it.*

The driver hides one CAN controller behind calls such as `Can_Write` and `Can_SetControllerMode`. The
general side is in
[CAN driver and transceiver](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md).

#### 2. In the Reference Package

The controller is an **M_CAN**, a common CAN block that chip makers license. The driver is
generated C code, configured before compiling.

| Setting | Value |
|---|---|
| Bit rate | 500 kbit/s, no CAN FD |
| Bit | 20 time quanta: 1 + 7 + 8 + 4 |
| Sample point | (1 + 7 + 8) / 20 = 80 % |
| Prescaler | 8 |
| Controller clock | 80 MHz, **derived**: 500 kbit/s × 20 × 8 |
| Receive, transmit confirmation | Interrupt |
| Bus-off | Polling, every 5 ms |

The clock is a calculated value. The generated CAN report leaves its clock field empty.

**Message RAM.** An M_CAN has no fixed mailboxes. The configuration divides a block of RAM.

| Area | Elements × bytes | Bytes |
|---|---|---|
| Standard-id filters | 14 × 4 | 56 |
| Extended-id filters | 21 × 8 | 168 |
| Receive FIFO 0 | 64 × 16 | 1,024 |
| Transmit event FIFO | 32 × 8 | 256 |
| Transmit buffers | 25 × 16 | 400 |
| **Total** | | **1,904** |

Receive FIFO 1 is empty. All 35 filters send their frames to FIFO 0, so one slow handler delays every
frame alike.

**The filters.** 33 of them accept exactly one id. One accepts a whole block of ids. The last one is
a catch-all for extended frames: it accepts **every extended id** that the earlier filters did not take. A foreign standard frame is stopped in hardware. A foreign
extended frame is not: it reaches the interrupt, and CanIf has to reject it.

**The interrupt handler** does the transmit side first, then the receive side. For each it clears the
flag before it reads the FIFO. A frame that arrives during the loop sets the flag again, so it is not
forgotten. The receive loop reads the fill level **once** and handles exactly that many frames.

**Transmit.** `Can_Write` returns `CAN_BUSY` when the buffer still waits, or when 25 transmissions are
not confirmed yet. The driver counts them itself. The interrupt lowers the counter when it collects the
confirmations. The second reason is easy to miss: the bus may be fine, but nobody collected them. The
limit of 25 is below the 32 places of the event FIFO, so that FIFO cannot overflow.

| Topic | The standard | This package |
|---|---|---|
| Lost frame | Runtime error `CAN_E_DATALOST` (7.6.1) | Same, reported from the interrupt |
| Bus-off | Controller goes to STOPPED, no automatic recovery (7.3.6) | Same. The hardware stops itself, the driver reports it |
| Pending frames after bus-off | Cancel after detection (7.3.6) | Cancelled when the controller is started again |
| Mode change | May finish later, in a main function | `Can_SetControllerMode` calls the mode main function itself |

The last row matters for note 04. When the hardware is quick, the mode indication reaches CanSM
**before** the request returns.

The bus-off check needs two conditions: the bus-off status bit and the bit that says the controller
is halted. After a restart the status bit can stay set for a while. The second bit is then clear, so
the driver does not report the same event twice.

#### 3. Worked Example

**How long may the receive interrupt be blocked?** FIFO 0 has 64 places. Assume a full bus with only
accepted frames, 11-bit ids and no stuff bits.

| Payload | Bits per frame with gap | Time at 500 kbit/s | 64 frames |
|---|---|---|---|
| 8 bytes | 47 + 64 = 111 | 222 µs | 14.2 ms |
| 0 bytes | 47 | 94 µs | 6.0 ms |

Even the worst case gives 6 ms. That is a long time for a handler with a high priority. If `CAN_E_DATALOST` ever appears, look for a long interrupt lock. The FIFO size is not
the first suspect.

**What does the catch-all filter cost?** Suppose another node sends an extended 8-byte frame every
10 ms, and this ECU does not need it. That is 100 interrupts per second. Each one ends with a
failed search in CanIf.

#### 4. Elsewhere

Older controllers have fixed mailboxes, for example 32 slots. Each important id gets its own slot, and
a new frame overwrites the old one. That always gives the latest value but can lose a frame in
between. A FIFO keeps the order and every frame, until it is full. A small sensor node often polls
its few mailboxes and needs no interrupt.

**Related**
- [01 · CAN package tour](01_can_package_tour.md)
- [03 · CAN interface](03_can_interface.md)
- [04 · CAN state manager and bus off](04_can_state_manager_and_bus_off.md)
- [CAN bus basics](../../../../../03_Interfaces-and-Protocols/05_Automotive/01_CAN/README.md)
- [General · CAN driver and transceiver](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
