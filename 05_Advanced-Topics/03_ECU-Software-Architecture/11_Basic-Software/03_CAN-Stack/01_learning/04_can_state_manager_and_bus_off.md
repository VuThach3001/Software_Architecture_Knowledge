---
id: ecu-bsw-can-stack-n-04-can-state-manager-and-bus-off
title: CAN state manager and bus off
kind: flow
packages: [NeoCanStack, configuration_output, NeoBSMM]
sources:
  spec:
    - { release: R19-11, document: SWS_CANStateManager, section: "7.2.23, 7.2.23.1, 7.2.23.6, 7.2.23.12, 7.2.23.13, 7.3.5.1" }
    - { release: R19-11, document: SWS_CANInterface, section: "7.19.2.1" }
    - { release: R19-11, document: SWS_CANDriver, section: "7.3.6" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_ControllerBusoff.c", symbols: [CanSM_ControllerBusOff] }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_Main.c", symbols: [CanSM_MainFunction] }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Controller.c", symbols: [CanIf_ControllerBusOff] }
    - { package: configuration_output, path: "_neoout/Can.c", symbols: [Can_MainFunction_BusOff] }
    - { package: configuration_output, path: "_neoout/CanSM_PBcfg.c" }
    - { package: NeoBSMM, path: "NeoBSMM/BswM/BswM_CanSM.c" }
status: reviewed
---

# Cornell Notes

## Topic: CAN state manager and bus off

### Cue Column
- Is the controller restarted before or after the waiting time?
- Why are there two waiting times, a short and a long one?
- What still works while transmission is blocked?
- Why can a wait of 20 ticks be only 19 periods long?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> OK
  OK --> Restart: bus-off
  Restart --> Wait: controller started
  Wait --> Check: L1 or L2 elapsed
  Check --> OK: quiet for TxEnsured
  Check --> Restart: bus-off again
  OK: No bus-off
  Restart: Restart controller
  Wait: Tx offline, Rx works
  Check: Online, under watch
```
*The controller restarts at once. Only transmission waits.*

A CAN controller whose transmit error counter passes 255 leaves the bus. This is **bus-off**. It protects
the other nodes from a node with a fault. CanSM decides when the ECU may send again. See the general note
[CAN state manager](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/06_can_state_manager.md).

#### 2. In the Reference Package

##### The parameters
The standard defines the parameters below (SWS_CANStateManager 7.2.23). It gives no default for the times,
because they depend on the network. The values belong to bus A of the **invented** example ECU, where
CanSM runs every 10 ms.

| Parameter | Meaning | Example | Ticks of 10 ms |
|---|---|---|---|
| L1 | Short wait before sending again | 0.2 s | 20 |
| L2 | Long wait before sending again | 1 s | 100 |
| Counter L1 to L2 | Number of bus-offs that use the short wait | 3 | |
| TxEnsured | Quiet time after which the bus counts as healthy | 0.5 s | 50 |

**Why two waits?** A short disturbance, for example a loose contact for a moment, should not cost much time.
So the first tries use L1. When the bus-off comes back each time, the fault is probably permanent. Then
L2 gives the other nodes more free bus time between the tries.

**How long must TxEnsured be?** A bus-off can only happen while the ECU sends. The time must therefore be
longer than the period of the fastest cyclic PDU. Otherwise the check ends before anything was sent. The
standard gives this advice at the parameter.

##### Who does what

| Actor | Reaction to bus-off |
|---|---|
| Driver | Reports the event with `CanIf_ControllerBusOff`; the controller is stopped |
| CanIf | Sets the PDU mode to Tx offline, clears its transmit buffers, informs CanSM |
| CanSM | Informs BswM, ComM and Dem, restarts the controller, starts the waiting time |
| BswM | Runs the project's rules, for example "stop the application PDUs" |

BswM acts immediately, inside the call from CanSM. The rules of the example ECU are in
[Mode rules and reports](../../01_Mode-Management/01_learning/02_mode_rules_and_reports.md).

After the recovery CanSM reports full communication to BswM again, and the rules start the PDU groups.

##### Standard and package side by side

| Topic | The standard | This package |
|---|---|---|
| Restart | Restart, then wait with Tx off (7.2.23) | Same order. The wait has two states, one for L1 and one for L2 |
| Start of L1 and L2 | Counted from the bus-off event (7.2.23.12) | Same |
| End of the check | TxEnsured is over, or a real transmit confirmation (7.2.23.1) | A project chooses one of the two |
| Fault memory | CanSM reports to Dem; the project defines the debouncing (7.3.5.1) | A project configures the event and its monitors |

The last row has a practical meaning. One bus-off is an event, not yet a stored fault. **Debouncing**
decides how many events are needed. When you look for a bus-off fault, read the configuration of the event
in Dem, not only the code of CanSM. How faults are stored is the subject of
[Fault management](../../09_Fault-Management/README.md).

#### 3. Worked Example

All times come from the invented table above. Time 0 is the task activation that detects the bus-off.

```mermaid
sequenceDiagram
  participant D as neo_Can
  participant I as CanIf
  participant S as CanSM
  Note over D,S: 0 ms, 10 ms task
  D->>I: CanIf_ControllerBusOff
  I->>I: Tx offline, clear buffers
  I->>S: CanSM_ControllerBusOff
  S->>I: start controller
  I->>D: Can_SetControllerMode
  Note over D,S: about 200 ms, L1 is over
  S->>I: PDU mode online
  Note over D,S: about 700 ms, TxEnsured is over
  S->>S: No bus-off, counter = 0
```
*One bus-off that heals. The same task drives every step.*

The short wait costs 200 ms, and the bus counts as healthy after 200 + 500 = 700 ms.

**Counting ticks.** A timer that counts calls has a small trap. Suppose it starts and gets its first tick
in the *same* activation. Then 20 ticks span only 19 periods: 19 × 10 = **190 ms**. If the first tick
comes one activation later, 20 ticks are 200 ms. Look into the code before you compare a trace with a
configured time. One period of difference is normal.

**Is 200 ms long enough for the hardware?** This part is general CAN knowledge from ISO 11898-1. A
restarted controller must first see 128 times 11 recessive bits. That is 1,408 bits, or 2.8 ms at
500 kbit/s on an idle bus. On bus B with 250 kbit/s it takes 5.6 ms. So the controller can normally receive
again long before it may send.

**A fault that stays.** Assume that each return to the bus fails, and the next poll after 10 ms sees it.

| Bus-off | Detected at | Wait | Online at |
|---|---|---|---|
| 1 | 0 ms | L1, 200 ms | 200 ms |
| 2 | 210 ms | L1, 200 ms | 410 ms |
| 3 | 420 ms | L1, 200 ms | 620 ms |
| 4 | 630 ms | L2, 1,000 ms | 1,630 ms |

From the fourth bus-off on, the ECU disturbs the bus only about once per second. The other nodes can work
in between.

#### 4. Elsewhere

Some controllers recover from bus-off by themselves. That is simple and fast. But a node with a
broken transceiver then disturbs the bus again and again. AUTOSAR forbids it in the driver
(SWS_CANDriver 7.3.6). A middle way is a random extra delay, so that several nodes do not return together.
The standard offers this as an option of CanSM (7.2.23.12).

**Related**
- [02 · CAN driver](02_can_driver.md)
- [03 · CAN interface](03_can_interface.md)
- [05 · CAN network management](05_can_network_management.md)
- [General · CAN state manager](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/06_can_state_manager.md)
- [Mode management](../../01_Mode-Management/README.md)
- [Fault management](../../09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
