---
id: can-n-04-network-management-basics
title: Network management basics
kind: concept
packages: [NeoCanStack, NeoComServices]
sources:
  spec:
    - { release: R19-11, document: SWS_CANNetworkManagement, section: "7.1, 7.2.1, 7.2.1.1, 7.2.1.2, 7.2.1.3, 7.2.2, 7.2.3, 7.6, 7.7.1, 7.9.3, 7.11.3" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm.c" }
    - { package: NeoComServices, path: "NeoComServices/Nm/Nm_NetworkRequest.c" }
  ref:
    - { title: "ISO 17356-5:2006, Open interface for embedded automotive applications, Part 5: OSEK/VDX Network Management" }
status: reviewed
---

# Cornell Notes

## Topic: Network management basics

### Cue Column
- Why can a node not simply switch itself off?
- Which message says "I still need the bus", and how do you say "I do not"?
- What is the difference between ready sleep and prepare bus sleep?
- How do three nodes fall asleep at the same moment without a master?
- What does a token ring do that AUTOSAR NM does not?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  state "Bus sleep" as S
  state "Prepare bus sleep" as P
  state "Network mode" as N {
    state "Repeat message" as R
    state "Normal operation" as O
    state "Ready sleep" as D
    R --> O : time over, bus needed
    R --> D : time over, not needed
    O --> D : release
    D --> O : request
    O --> R : repeat request
    D --> R : repeat request
  }
  [*] --> S
  S --> N : request or wake-up
  D --> P : NM timeout
  P --> N : request or NM message
  P --> S : wait time over
```
*Each node runs this state machine alone. The NM messages keep the machines together. "Repeat request" is control bit 0 below.*

##### Why together?

A parked car must live from its battery for weeks. So all control units must sleep. But any traffic on the bus wakes a sleeping transceiver. If one node goes to sleep early, the next frame wakes it again. If one node stays awake and sends, nobody sleeps. A node that is already off cannot answer either, and the others would store "message missing" faults. So the nodes of a bus must go to sleep **at the same time**.

##### The idea in one sentence

A node that needs the bus sends a **network management message** (NM message) again and again. A node that does not need it any more stays silent and listens. When nobody has sent for a fixed time, everybody knows: nobody needs the bus.

No master is needed. No node must know how many others exist.

##### The modes

| Mode and state | Own NM messages | Meaning |
|---|---|---|
| **Network mode** | | The bus is awake |
| · Repeat message | Yes | "Here I am." Every start becomes visible, for a fixed time |
| · Normal operation | Yes | "I need the bus" |
| · Ready sleep | No | "I am ready, I wait for the others" |
| **Prepare bus sleep** | No | Nobody needs the bus. The last frames leave the buffers, then it is quiet |
| **Bus sleep** | No | Controller and transceiver save power and wait for a wake-up |

Two times control the way down:

- The **NM timeout**. It starts again with every NM message, received or sent. If it ends in ready sleep, the node goes to prepare bus sleep.
- The **wait time** in prepare bus sleep.

Both should have the same value in all nodes (SWS_CANNetworkManagement 7.2.3). Only then do they reach bus sleep together. The small rest difference comes from clocks and task cycles.

In ready sleep the normal application messages may still run. The bus is awake, only the own need has ended.

##### The NM message

It is a normal CAN frame. A usual layout with 8 bytes (7.6):

| Byte | Content |
|---|---|
| 0 | Number of the sending node |
| 1 | Control bits |
| 2 to 7 | User data, for example the reason for staying awake |

The most useful control bits are:

| Bit | Meaning when 1 |
|---:|---|
| 0 | Please go to repeat message, so that all present nodes show themselves |
| 4 | Active wake-up: the sender itself woke the bus |
| 6 | The message contains requests for partial networks |

An invented message `15 10 00 …` says: node 0x15 has woken the bus. This is valuable when you search for the node that wakes a car at night.

##### Active and passive wake-up

- **Active:** the node has its own reason, for example a key or a door contact. It requests the network and sends NM messages.
- **Passive:** the transceiver sees traffic and wakes the node. The node has no own need. It goes through repeat message to ready sleep and follows the others.

Do not mix this up with **passive mode**: a node in this configuration never sends NM messages at all (7.9.3). It cannot keep the bus awake.

##### Partial networking in short

Sometimes only a few functions are needed, for example during charging. With **partial networking** the user data holds one bit per group of functions. A node compares these bits with its own mask. An NM message without a bit for this node does not restart its timeout. So the node can sleep while others still talk (7.11.3). It needs a transceiver that wakes up only by a certain frame, not by any traffic.

Invented numbers: request byte 0x24, own mask 0x06. 0x24 AND 0x06 = 0x04, not zero, so this node must stay awake.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Bus never sleeps | Sender of the last NM messages | This node still has a request |
| Bus sleeps and wakes at once | First frame after the sleep | A node with a longer time still sends |
| One node never shows up in the NM trace | Its configuration | Passive mode, or it sleeps |
| Battery empty, bus is quiet | Current of each node | Bus sleep is reached, but a node does not switch off |

#### 2. In the Reference Package

`NeoCanStack/CanNm` holds the state machine for CAN. `NeoComServices/Nm` is the common interface above it, and the communication manager decides whether the bus is needed.

- [Network management](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/07_network_management.md): the way of a request through the modules
- [CAN network management](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/05_can_network_management.md): receive path, fast start, how to choose the timeout
- [Shutdown and after-run](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md): what the ECU does after the bus

#### 3. Worked Example

Three nodes A, B and C are in normal operation. All values are invented: NM cycle 300 ms, NM timeout 1,500 ms, wait time 800 ms. The NM messages of B come 50 ms after those of A, the messages of C 100 ms after them.

| Time in s | Event | A | B | C |
|---:|---|---|---|---|
| 2.20 | Last NM message of A | Normal | Normal | Normal |
| 2.30 | A releases the bus | **Ready sleep** | Normal | Normal |
| 3.15 | Last NM message of B | Ready sleep | Normal | Normal |
| 3.20 | B releases the bus | Ready sleep | **Ready sleep** | Normal |
| 4.10 | Last NM message of C. All timeouts start again | Ready sleep | Ready sleep | Normal |
| 4.25 | C releases the bus | Ready sleep | Ready sleep | **Ready sleep** |
| 5.60 | 4.10 + 1.50: timeout in all nodes | **Prepare** | **Prepare** | **Prepare** |
| 6.40 | 5.60 + 0.80: wait time over | **Bus sleep** | **Bus sleep** | **Bus sleep** |

What we learn:

1. Only the **last NM message** counts. The bus sleeps 1.5 + 0.8 = 2.3 s after it.
2. A waited 4.10 s after its own release, C only 2.15 s. Both did everything right.
3. C released at 4.25 s, but its timer already ran since 4.10 s.

**Now with a mistake.** Node B has a timeout of 2,500 ms. It would enter prepare bus sleep at 6.60 s, not at 5.60 s. Until then it still sends its application messages. At 6.40 s A and C fall asleep. The next frame of B, for example at 6.50 s, wakes them. They start again with repeat message, send NM messages, and restart the timer of B. The bus goes up and down without end. In the trace A and C look guilty, but the cause is one number in B.

#### 4. Elsewhere

**OSEK NM** is the older solution (ISO 17356-5). In its direct form the nodes build a **logical ring**: each node passes a ring message to the next one.

| | AUTOSAR NM | OSEK NM, direct |
|---|---|---|
| Who sends | Every node that needs the bus | Every node, one after the other |
| "I want to sleep" | Silence | A bit in the ring message |
| Decision | Each node alone, by timeout | When all nodes in the ring agree |
| Knows who is present | Only during repeat message | Always |
| Reaction time | Does not depend on the number of nodes | Grows with the number of nodes |

The ring gives more information, but it is more complex, and a lost node breaks the ring until it is built again.

**Related**
- [03 · Bus-off and recovery](03_bus_off_and_recovery.md)
- [CAN transceiver](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/06_can_transceiver.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
