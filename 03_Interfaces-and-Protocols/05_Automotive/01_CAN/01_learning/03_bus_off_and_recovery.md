---
id: can-n-03-bus-off-and-recovery
title: Bus-off and recovery
kind: concept
packages: [NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CANDriver, section: "7.3.6" }
    - { release: R19-11, document: SWS_CANStateManager, section: "7.2.23.1, 7.2.23.6, 7.2.23.12, 7.2.23.13" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_ControllerBusoff.c" }
    - { package: configuration_output, path: "_neoout/Can.c" }
  ref:
    - { title: "CAN Specification 2.0 (1991), Part B", section: "3.2.3, 3.2.5, 8" }
    - { title: "ISO 11898-1, Road vehicles: Controller area network, data link layer" }
status: reviewed
---

# Cornell Notes

## Topic: Bus-off and recovery

### Cue Column
- Why does a transmit error cost 8 points and a success gives back only 1?
- What changes when a node becomes error passive?
- Why does a node alone on the bus never go to bus-off?
- What must the controller see before it may return?
- Why does the software wait even longer?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  state "Error active" as A
  state "Error passive" as P
  state "Bus-off" as B
  [*] --> A
  A --> P : TEC or REC reaches 128
  P --> A : both 127 or less
  P --> B : TEC reaches 256
  B --> A : restart and 128 x 11 recessive bits
```
*Three states limit the damage one node can do. Only transmit errors lead to bus-off.*

On CAN every node may destroy a bad frame with an error flag. This keeps the data equal in all nodes. But a node with a defect would then destroy *every* frame, and the whole network would be dead. So each controller watches itself and leaves the bus when it is probably the guilty one. This is **fault confinement**.

##### Two counters

Each controller has a **transmit error counter** (TEC) and a **receive error counter** (REC). The main rules are:

| Event | Counter |
|---|---|
| Sender sends an error flag | TEC + 8 |
| Frame sent successfully | TEC − 1, not below 0 |
| Receiver finds an error | REC + 1 |
| Receiver reads a dominant bit directly after its own error flag | REC + 8 |
| Frame received successfully | REC − 1, not below 0. From above 127 it goes back to a value between 119 and 127 |

The fourth rule finds the guilty receiver. If the others send their flags *after* mine, I was the first to complain. If this happens often, the problem is probably mine.

**Why 8 and 1?** Good frames must clearly outnumber bad ones. One failure costs as much as eight successes give back. If exactly one frame in nine fails, the TEC stays in balance. If more fail, it rises until bus-off.

##### Three states

| State | Condition | Error flag | Behaviour |
|---|---|---|---|
| **Error active** | TEC and REC both below 128 | Six dominant bits | Normal |
| **Error passive** | TEC or REC 128 or more | Six recessive bits | Still sends and receives, but waits 8 extra bits after each own frame |
| **Bus-off** | TEC 256 or more | None | No influence on the bus |

The recessive flag of an error-passive *receiver* cannot destroy the frame of another node. This is the point of the state: the node may still take part, but it can no longer disturb others. "Error active" sounds bad, but it is the healthy state.

> [!NOTE]
> A node that is alone on the bus gets no acknowledge and repeats its frame. Its TEC rises to 128 and stays there. An acknowledge error of an error-passive sender does not count when nobody else answers. So a missing partner alone never causes bus-off.

##### The way back

After bus-off, the CAN specification allows a return with both counters at 0, but only after the controller has seen 11 recessive bits in a row, and this **128 times**. Every good frame ends with ACK delimiter 1 + EOF 7 + intermission 3 = 11 recessive bits. Inside a frame, stuffing prevents such a long row. So on a full bus each frame counts once, and the node waits for about 128 frames of others. Both times below are calculated from this rule.

| Bus at 500 kbit/s | Wait |
|---|---|
| Idle | 128 × 11 = 1,408 bits = 2.8 ms |
| Frames of 135 bits without a gap ([note 01](01_frame_arbitration_errors.md)) | 128 × 135 = 17,280 bits = 34.6 ms |

##### Why the software waits longer

A few milliseconds are too short for a permanent defect. The node would return, need only about 6 ms to fail again (part 3), and return again. It would disturb a large part of the bus time. So AUTOSAR forbids the automatic return in the driver (SWS_CANDriver 7.3.6). The CAN state manager decides, with two waiting times:

| | Quick recovery | Slow recovery |
|---|---|---|
| Used for | The first bus-offs | After a configured number of bus-offs without a healthy phase between them |
| Idea | The fault was short, for example a loose contact | The fault stays, so protect the others |
| Name in AUTOSAR | `CanSMBorTimeL1` | `CanSMBorTimeL2` |

The reception can start before the transmission. The details, with a time line, are in [CAN state manager and bus off](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/04_can_state_manager_and_bus_off.md).

##### What the application sees

The application does not see the counters. It sees missing data, on both sides:

- **In the faulty node:** transmit requests fail or are not confirmed. Received values become old, because a node in bus-off does not receive either. The communication mode falls back to silent.
- **In all other nodes:** the messages of this node do not come. After the time-out they use substitute values and may store a fault "message missing". The node that reports the fault is not the node that has it.

An **invented** example: `Demo_Climate_01` comes every 100 ms, and its receiver has a time-out of 500 ms. The last good frame was at 0 ms. The next one, at 100 ms, leads to bus-off.

| Wait | Sending allowed at | Next cycle | Gap | Receiver |
|---|---:|---:|---:|---|
| 250 ms | about 356 ms | 400 ms | 400 ms | Notices nothing |
| 1,000 ms | about 1,106 ms | 1,200 ms | 1,200 ms | Time-out |

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| TEC stays at 128, no bus-off | Other nodes, connector | No acknowledge |
| Bus-off a few ms after each start | Transceiver, short circuit, bit rate | Every own frame fails |
| Bus-off once in a while | Loose contact, supply | More than one frame in nine fails for a time |
| REC high, TEC low | Sample point, cable of this node | Only this node receives badly |

#### 2. In the Reference Package

The CAN controller counts the errors in hardware. The generated driver `_neoout/Can.c` detects the bus-off, `NeoCanStack/CanIf` passes it on, and `NeoCanStack/CanSM` runs the recovery with its waiting times. The general view of the modes is in [CAN state manager](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/06_can_state_manager.md). How a project reacts, for example by stopping message groups, is in [Mode rules and reports](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/01_Mode-Management/01_learning/02_mode_rules_and_reports.md).

#### 3. Worked Example

**A node with a broken transmitter.** All conditions are invented. The output stage lets the bus go too slowly, so in every own frame bit 60 should be recessive but is read as dominant. This is a bit error. The controller sends an error flag and repeats the frame. No other node sends, and the TEC starts at 0.

| Attempt | TEC after it | State | What happens |
|---:|---:|---|---|
| 1 | 8 | Error active | Six dominant bits, all nodes drop the frame |
| 2, 3, 4 … | 16, 24, 32 … | Error active | The same |
| 12 | 96 | Error active | Many controllers now set a warning flag |
| 15 | 120 | Error active | |
| 16 | **128** | **Error passive** | This flag is still dominant, the next ones are recessive |
| 17 | 136 | Error passive | Before this try the node waits 8 extra bits |
| 18 … 31 | 144 … 248 | Error passive | |
| 32 | **256** | **Bus-off** | The controller stops |

Check: 128 / 8 = 16 and 256 / 8 = 32.

**How long does it take?** At 500 kbit/s:

1. Error active: 60 bits of the frame + up to 12 bits of error flags + 8 delimiter + 3 intermission = 83 bits.
2. Error passive: 8 bits more = 91 bits.
3. 16 × 83 + 16 × 91 = 2,784 bits × 2 µs = **5.6 ms**.

Real buses take longer, because other nodes win the arbitration in between.

**The others.** Each bad frame costs a receiver 1 point. After 32 attempts its REC is about 32, far below 128. After 32 good frames it is 0 again. The healthy nodes never left the error-active state.

**With a fault that comes and goes:** every fifth attempt fails, and the TEC starts at 0. The first four good frames change nothing, because the TEC cannot go below 0. So the first group of five gives 8, and each later group gives −4 + 8 = +4. 256 = 8 + 62 × 4, so the bus-off comes after 63 groups = 315 attempts. Four of five attempts deliver a message: 252 messages. With one message every 10 ms the bus-off comes after about 2.5 seconds.

#### 4. Elsewhere

Ethernet with a switch has no such counters. Each node has its own cable, so an electrical defect disturbs only this one link. On a shared bus the protection must sit in every node.

**Related**
- [01 · CAN frame, arbitration and errors](01_frame_arbitration_errors.md)
- [04 · Network management basics](04_network_management_basics.md)
- [CAN driver](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/01_learning/02_can_driver.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
