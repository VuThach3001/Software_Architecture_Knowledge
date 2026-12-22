---
id: ecu-bsw-can-stack-n-04-can-state-manager-and-bus-off
title: CAN state manager and bus off
kind: flow
packages: [NeoCanStack, configuration_output, generated_intermediates, NeoDSMBas, NeoBSMM]
sources:
  spec:
    - { release: R19-11, document: SWS_CANStateManager, section: "7.2.23, 7.2.23.6, 7.2.23.12, 7.2.23.13, 7.3.5.1" }
    - { release: R19-11, document: SWS_CANInterface, section: "7.19.2.1, 8.4.4" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_ControllerBusoff.c", symbols: [CanSM_ControllerBusOff, CanSM_BusOffTransitions] }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_Main.c", symbols: [CanSM_MainFunction] }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_InternalStateTransition.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Controller.c", symbols: [CanIf_ControllerBusOff] }
    - { package: configuration_output, path: "_neoout/Can.c", symbols: [Can_MainFunction_BusOff] }
    - { package: configuration_output, path: "_neoout/CanSM_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/CanSM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/BswM_Cfg_LE.h" }
    - { package: configuration_output, path: "_neoout/BswM_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_monbuserr_auto_bus.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_dem.c" }
    - { package: NeoBSMM, path: "NeoBSMM/BswM/BswM_CanSM.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C5_Q1_5ms.c" }
status: draft
---

# Cornell Notes

## Topic: CAN state manager and bus off

### Cue Column
- Does the package restart the controller before or after the waiting time?
- Why is a 50 ms recovery only 45 ms long?
- What still works while transmission is blocked?
- Which monitor leads to the stored bus-off fault?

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

A CAN controller whose transmit error counter passes 255 leaves the bus. This is **bus-off**. CanSM
decides when the ECU may send again. See the general note
[CAN state manager](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/06_can_state_manager.md).

#### 2. In the Reference Package

| Parameter | Seconds | Ticks of 5 ms |
|---|---|---|
| L1, short wait | 0.05 | 10 |
| L2, long wait | 0.2 | 40 |
| TxEnsured, quiet time | 0.06 | 12 |
| Bus-offs that may use L1 | 1 | |
| Repeat time for a mode request | 0.005 | 1 |
| Refused mode requests before a runtime error | 100 | |

**One task does it all.** In `NeoTask_C5_Q1_5ms` the driver polls for bus-off, then CanSM runs. The
detection and the restart of the controller happen in the same activation.

| Actor | Reaction to bus-off |
|---|---|
| Driver | Notes STOPPED, calls `CanIf_ControllerBusOff` |
| CanIf | Sets the PDU mode to Tx offline, clears its transmit buffers |
| CanSM | Informs BswM, sets ComM to silent, reports to Dem |
| BswM | Sets a flag for the bus-off monitor, stops two groups of transmit PDUs, stops NM sending, then calls the diagnosis software |

BswM acts immediately, inside the call from CanSM. No other task is needed.

**The end of the watch phase is a pure timeout.** CanSM could wait for a real transmit confirmation.
That option is off. "Healthy" therefore means: no new bus-off for the TxEnsured time.

**After recovery** CanSM reports full communication to BswM. The normal transmit group has one more
condition, a start request from the NM side. That request is still stored, so the group starts again
at once.

| Topic | The standard | This package |
|---|---|---|
| Restart | Restart, then wait with Tx off (7.2.23) | Same order. The wait has two states, one for L1 and one for L2 |
| Start of L1 and L2 | Counted from the bus-off event (7.2.23.12) | Same. The first tick comes in the same activation |
| Report to Dem | PRE_FAILED at each bus-off (7.3.5.1) | Sent. The configuration of the event decides its effect, see below |

**Which report counts?** The CanSM event is configured as "the monitor debounces itself". For this class
of event the Dem adapter takes only final results. PRE_FAILED is an intermediate result, so it does not
change the event. This is an effect of the configuration.

The stored fault comes from a second monitor in the vehicle communication package. BswM sets a flag for
it. The monitor runs later in the same 5 ms task and counts bus-offs until CanSM is back in "no bus-off".

| Counter | Meaning |
|---|---|
| 1 | Temporary error |
| 3 | Confirmed error |

A single bus-off that heals never becomes a confirmed error.

#### 3. Worked Example

Time 0 is the task activation that detects the bus-off. The event itself is up to 5 ms older.

```mermaid
sequenceDiagram
  participant D as neo_Can
  participant I as CanIf
  participant S as CanSM
  Note over D,S: 0 ms, 5 ms task on core 5
  D->>I: CanIf_ControllerBusOff
  I->>I: Tx offline, clear buffers
  I->>S: CanSM_ControllerBusOff
  S->>I: start controller
  I->>D: Can_SetControllerMode
  Note over D,S: 45 ms, tick 10
  S->>I: PDU mode online
  Note over D,S: 110 ms, 13 more ticks
  S->>S: No bus-off, counter = 0
```
*One bus-off that heals. The same task drives every step.*

| Time | Tick counter | Event |
|---|---|---|
| 0 ms | 0, then 1 | Detection, controller restarted |
| 45 ms | 10 | 10 ≥ L1: online again, counter restarts |
| 105 ms | 12 | 12 > 12 is false: still watching |
| 110 ms | 13 | 13 > 12: healthy, bus-off counter = 0 |

**Why 45 and not 50?** The timer starts and gets its first tick in the same activation. Ten ticks
span only nine periods: 9 × 5 = 45 ms. With L2 it is 39 × 5 = **195 ms**.

**Is 45 ms long enough for the hardware?** This part is general CAN knowledge, not a value from the
package or the AUTOSAR documents. A restarted controller must first see 129 times 11 recessive bits. That is 1,419 bits, or 2.8 ms at 500 kbit/s on an idle bus. So it can normally receive again long
before it may send.

**A permanent short circuit.** Assume each return to the bus fails, and the next 5 ms poll sees it.

| Bus-off | Detected at | Wait | Online at |
|---|---|---|---|
| 1 | 0 ms | L1, 45 ms | 45 ms |
| 2 | 50 ms | L2, 195 ms | 245 ms |
| 3 | 250 ms | L2, 195 ms | 445 ms |

The second monitor confirms the error at the third event, 250 ms after the first. The fault manager then
adds its own short debounce before it stores the fault. Its length was not determined here.

#### 4. Elsewhere

Some controllers recover from bus-off by themselves. That is simple and fast. But a node with a
broken transceiver then disturbs the bus again and again. AUTOSAR forbids it in the driver. A middle
way is a random extra delay, so that several nodes do not return together. The standard offers this
option. It is off here.

**Related**
- [02 · CAN driver](02_can_driver.md)
- [03 · CAN interface](03_can_interface.md)
- [05 · CAN network management](05_can_network_management.md)
- [General · CAN state manager](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/06_can_state_manager.md)
- [Mode management](../../01_Mode-Management/README.md)
- [Fault management](../../09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
