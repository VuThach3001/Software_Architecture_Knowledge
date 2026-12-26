---
id: ecu-bsw-can-stack-n-02-can-driver
title: CAN driver
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANDriver, section: "7.3.6, 7.5, 7.6.1, 7.11.2, 8.5.1.3" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Src_c.xpt" }
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan_Reg.h" }
    - { package: configuration_output, path: "_neoout/Can.c", symbols: [Can_Write, Can_SetControllerMode, Can_MainFunction_BusOff] }
    - { package: configuration_output, path: "_neoout/Can_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Can_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: CAN driver

### Cue Column
- Which events can use an interrupt, and which can be polled?
- How do you get from a clock and a bit rate to the bit timing registers?
- What shares the message RAM of an M_CAN controller?
- Why does the handler clear the interrupt flag before it reads the FIFO?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  RX["Frame from the bus"] --> F{"Acceptance<br/>filters"}
  F -->|"match"| Q["Receive FIFO"]
  F -->|"no match"| X["Dropped in hardware"]
  Q -->|"interrupt"| L["Read loop<br/>copy, then acknowledge"]
  L --> C["CanIf_RxIndication"]
  W["Can_Write"] --> B["Transmit buffers"]
  B --> E["Transmit event FIFO"]
  E -->|"interrupt"| K["CanIf_TxConfirmation"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  class F,Q,L,W,B,E,X mcal
  class C,K ecu
```
*Two FIFOs feed the interrupt: one for received frames, one for finished transmissions.*

The driver hides one CAN controller behind calls such as `Can_Write` and `Can_SetControllerMode`. The
general side is in
[CAN driver and transceiver](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md).

#### 2. In the Reference Package

The controller is an **M_CAN**, a common CAN block that chip makers license. The driver is
generated C code, configured before compiling. For each event a project chooses between an interrupt
and polling. Frames usually use the interrupt. Bus-off is rare and needs no fast reaction, so a cyclic
call of `Can_MainFunction_BusOff` can be enough.

##### Bit timing
One bit is divided into equal pieces, the **time quanta** (tq). The prescaler makes the tq from the
controller clock. The bit has four parts: 1 tq for synchronisation, then the propagation segment, phase
segment 1 and phase segment 2. The controller samples the level between the two phase segments.

The three formulas are general CAN knowledge:

- Quanta per bit = clock / (bit rate × prescaler)
- Quanta per bit = 1 + propagation + phase 1 + phase 2
- Sample point = (1 + propagation + phase 1) / quanta per bit

Section 3 calculates an example. The generated file `_neoout/Can_PBcfg.c` holds the results for the
configured controllers.

##### Message RAM
An M_CAN has no fixed mailboxes. The configuration divides a block of RAM. The element sizes follow from
the M_CAN block and from 8 bytes of payload. The element **counts** are invented; they fit bus A of the
example ECU from [note 01](01_can_package_tour.md).

| Area | Elements × bytes | Bytes |
|---|---|---|
| Standard-id filters | 12 × 4 | 48 |
| Receive FIFO | 32 × 16 | 512 |
| Transmit event FIFO | 8 × 8 | 64 |
| Transmit buffers | 5 × 16 | 80 |
| **Total** | | **704** |

The 12 filters belong to 11 single ids and one block of ids for network management. The FIFO takes most
of the RAM. An extended-id filter would need 8 bytes instead of 4.

##### The interrupt handler
The handler serves the transmit side and the receive side. For each it clears the
flag before it reads the FIFO. A frame that arrives during the loop sets the flag again, so it is not
forgotten. The receive loop reads the fill level **once** and handles exactly that many frames. The time
spent in one interrupt therefore has an upper limit.

##### Transmit
`Can_Write` returns `CAN_BUSY` when no transmit buffer is free. The driver also limits the number of
transmissions that are not confirmed yet. The interrupt lowers this count when it collects the
confirmations. When the limit is not larger than the transmit event FIFO, that FIFO always has room.

##### Standard and package side by side

| Topic | The standard | This package |
|---|---|---|
| Lost frame | Runtime error `CAN_E_DATALOST` (7.6.1) | Same |
| Bus-off | Controller goes to STOPPED, no automatic recovery (7.3.6) | Same. The hardware stops itself, the driver reports it |
| Mode change | May finish later, in a main function | `Can_SetControllerMode` calls the mode main function itself |

The last row matters for [note 04](04_can_state_manager_and_bus_off.md). When the hardware is quick, the
mode indication reaches CanSM **before** the request returns. A caller must be prepared for both orders.

#### 3. Worked Example

**Bit timing for two buses.** The controller clock is 40 MHz. The clock and the segments are invented.

*Bus A, 500 kbit/s.* We want 16 quanta per bit.

1. Prescaler = 40,000,000 / (500,000 × 16) = **5**. It is a whole number, so the bit rate is exact.
2. One tq lasts 5 / 40 MHz = 125 ns. The bit lasts 16 × 125 ns = 2 µs, which is 500 kbit/s.
3. Segments: 1 + 5 + 6 + 4 = 16.
4. Sample point = (1 + 5 + 6) / 16 = **75 %**.

*Bus B, 250 kbit/s.* Keep the segments and double the prescaler to 10. One tq is now 250 ns, the bit
4 µs. The sample point stays at 75 %.

What if we want the sample point nearer to 80 %?

| Quanta per bit | Prescaler at 500 kbit/s | Possible split | Sample point |
|---|---|---|---|
| 16 | 5 | 1 + 5 + 6 + 4 | 75 % |
| 16 | 5 | 1 + 6 + 6 + 3 | 81.25 % |
| 20 | 4 | 1 + 8 + 7 + 4 | 80 % |
| 10 | 8 | 1 + 3 + 4 + 2 | 80 % |
| 15 | 5.33 | not possible | |

More quanta allow finer steps. The last row shows the usual trap: the prescaler must be a whole number.
With a prescaler of 5 or 6 and 15 quanta, the bit rate would be 533 or 444 kbit/s, and no other node could
understand the frames.

**Which side does a longer cable need?** The propagation segment covers the way of the signal to the
farthest node and back. A longer cable needs a longer propagation segment, or a lower bit rate.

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
