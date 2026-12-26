---
id: ar-communication-stack-n-07-network-management
title: Network management
kind: concept
packages: [NeoComServices, configuration_output, NeoCanStack]
sources:
  spec:
    - { release: R19-11, document: SWS_NetworkManagementInterface, section: "7.1, 7.2, 8.3.1.3, 8.3.1.4, 8.4.1" }
    - { release: R19-11, document: SWS_CANNetworkManagement, section: "7.1, 7.2.1, 7.2.2, 7.2.3, 7.3, 7.5.2, 7.6, 7.9.3" }
  code:
    - { package: NeoComServices, path: "NeoComServices/Nm/Nm_NetworkRequest.c" }
    - { package: configuration_output, path: "_neoout/Nm_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Nm_Cfg.h" }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm_NetworkRequest.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm.c" }
status: reviewed
---

# Cornell Notes

## Topic: Network management

### Cue Column
- Why can a released network stay awake?
- Where does a generic request become a CAN request?
- Which timer restarts on a received NM PDU?
- What changes if the same PDU arrives during Bus-Sleep?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  state "Network Mode" as Network {
    state "Repeat Message" as Repeat
    state "Normal Operation" as Normal
    state "Ready Sleep" as Ready
    Repeat --> Normal : Repeat ends while requested
    Repeat --> Ready : Repeat ends while released
    Normal --> Ready : Local release
    Ready --> Normal : Local request
  }
  state "Prepare Bus-Sleep" as Prepare
  state "Bus-Sleep" as Sleep
  Sleep --> Repeat : Local request
  Ready --> Prepare : NM timeout
  Prepare --> Sleep : Wait expires
  Prepare --> Repeat : NM PDU received
```
*Follow one active CAN node through a typical shutdown. Ready Sleep still belongs to Network Mode. The example uses a timed exit from Prepare Bus-Sleep.*

A parked vehicle has two controllers on the same CAN network. One has finished updating its display. The
other still needs communication to complete a check. How can the first controller signal that it is ready
to sleep without cutting off the second?

**Network management** (NM) lets nodes coordinate their use of a network. In the CAN algorithm, a node that needs the network can keep it awake by periodically sending NM protocol data units (PDUs). Another node can stop sending its own NM PDUs and continue listening. Its silence and its readiness to sleep are local decisions. Activity elsewhere can delay sleep for the whole group.

##### Follow the request to the bus

The communication manager (`ComM`) uses the generic network management interface (`Nm`). A network handle
identifies the channel. On an active CAN channel using ordinary bus-specific management,
`Nm_NetworkRequest` leads to `CanNm_NetworkRequest`. The corresponding release reaches
`CanNm_NetworkRelease`. The CAN network management module (`CanNm`) runs the protocol for that bus.

Mode notifications travel back through Nm. For example, CanNm reports entry into Network Mode through
`Nm_NetworkMode`, and Nm forwards that indication to ComM. This division lets ComM interact with several
bus types through a common interface. An optional coordinator in Nm can also coordinate shutdown across
multiple buses. The CAN example here concerns just one bus.

##### Separate local demand from the current state

The local network request has two possible values, requested and released. A second question is where the
node has reached in the protocol. Assume an active node with NM communication enabled. On a local request
from Bus-Sleep, the default entry into Network Mode is Repeat Message. The node starts sending NM PDUs so
that other participants can observe its return.

| State within Network Mode | Local behavior | One way out |
|---|---|---|
| Repeat Message | Announce activity for a configured interval | Check local demand at the end of the interval |
| Normal Operation | Keep the network awake | Release the network |
| Ready Sleep | Stop sending NM PDUs and listen | Reach the NM timeout |

When the repeat interval ends, a continuing request leads to Normal Operation. A release during that
interval leads to Ready Sleep at its end. If a node already in Ready Sleep needs the network again, it
can return directly to Normal Operation.

A passive node behaves differently. It receives NM PDUs without transmitting them. Before diagnosing
missing NM traffic from a particular controller, check whether its configuration permits transmission at
all.

##### Reconstruct the timeout

The NM timeout timer starts on entry into Network Mode. With NM transmission ability enabled, successful
reception of an NM PDU restarts it. Successful transmission confirmation also restarts it. Releasing the
network therefore gives you only part of the timing evidence. Find the last event that restarted this
timer.

The kind of frame matters. A wheel speed update by itself tells you nothing about a reset of the NM
timer. Identify the NM PDU first. If it contains a source node identifier, its configured byte position
can help you find which participant is keeping the network awake.

| Node state when the NM timer expires | Result |
|---|---|
| Repeat Message or Normal Operation | Restart the timer |
| Ready Sleep | Enter Prepare Bus-Sleep |

Prepare Bus-Sleep allows time for outstanding traffic to finish. With `CanNmStayInPbsEnabled` disabled, a
separate wait interval then leads to Bus-Sleep. Enabling that option removes the timed exit. Check it
before adding two configured durations to predict the sleep time.

> [!NOTE]
> An NM PDU received successfully during Prepare Bus-Sleep brings the node back to Network Mode. In Bus-Sleep, CanNm instead reports `Nm_NetworkStartIndication` and leaves the wakeup decision to the upper layers.

#### 2. In the Reference Package

In the reference package, start at `NeoComServices/Nm/Nm_NetworkRequest.c`. The generated
`_neoout/Nm_Cfg.h` sets the number of channels and holds the switch for coordinator support. In
`_neoout/Nm_Cfg.c`, find the request and release functions for both CanNm and FrNm.

Follow the CAN branch to `NeoCanStack/CanNm/CanNm_NetworkRequest.c`. Then open `CanNm.c` in the same
folder and locate the scheduled main function and the states from the diagram. Having two bus types in
the configuration does not imply coordinated shutdown. The coordinator switch answers that question.

#### 3. Worked Example

Suppose the display controller releases the network from Normal Operation and enters Ready Sleep at 100
ms. Its NM timeout is 300 ms and its subsequent wait in Prepare Bus-Sleep is 200 ms. The last successful
NM reception occurs at 240 ms. Assume no further timer restarts, no new local demand, a timed exit and
exact timer processing.

The NM timeout now expires at 540 ms. The controller enters Prepare Bus-Sleep then and reaches Bus-Sleep
at 740 ms. Starting both intervals from the local release would predict 600 ms, missing the later
reception.

Now add an NM reception at 620 ms. At that instant the node is preparing to sleep. It returns to Network
Mode, normally through Repeat Message. The earlier prediction of 740 ms no longer applies.

#### 4. Elsewhere

For a different bus, begin with the same Nm channel and find the selected bus-specific module. Check that
module's shutdown rules before reusing a CAN timing calculation. The generic request and release calls
alone cannot establish the waiting intervals.

**Related**
- [06 · CAN state manager](06_can_state_manager.md)
- [11 · FlexRay stack](11_flexray_stack.md)
- [Communication manager](../../07_Mode-Management/01_learning/03_communication_manager.md)
- [Reference package · CAN Stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
