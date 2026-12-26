---
id: ecu-bsw-can-stack-n-05-can-network-management
title: CAN network management
kind: concept
packages: [NeoCanStack, configuration_output, NeoComCo]
sources:
  spec:
    - { release: R19-11, document: SWS_CANNetworkManagement, section: "7.1, 7.2.1, 7.2.1.1, 7.2.2, 7.2.3, 7.6, 7.7.1, 7.7.2, 7.9.1, 7.9.3, 7.11" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm.c", symbols: [CanNm_MainFunction] }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm_RxIndication.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm_Inl.h" }
    - { package: configuration_output, path: "_neoout/CanNm_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/CanNm_Cfg_Internal.h" }
    - { package: NeoComCo, path: "NeoComCo/NeoNmAppl_UsrData/neonmappl_usrdata.c" }
status: reviewed
---

# Cornell Notes

## Topic: CAN network management

### Cue Column
- Who is called first when a network management frame arrives?
- How long after the last frame does the bus go to sleep?
- Which two values must you read together for a fast start?
- How do you choose the timeout for a given message cycle?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> BusSleep
  BusSleep --> Repeat: network request
  Repeat --> Normal: repeat time over, still needed
  Repeat --> Ready: repeat time over, released
  Normal --> Ready: release
  Ready --> Normal: request
  Ready --> Prepare: NM timeout, no NM frame
  Prepare --> Repeat: request or NM frame
  Prepare --> BusSleep: wait time over
  BusSleep: Bus sleep
  Repeat: Repeat message
  Normal: Normal operation
  Ready: Ready sleep
  Prepare: Prepare bus sleep
```
*A node in normal operation keeps the others awake.*

Every node that needs the bus sends an NM frame again and again. When all are silent, all go to sleep
together. The idea is explained in
[Network management](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/07_network_management.md).

#### 2. In the Reference Package

##### The times
The generated table `_neoout/CanNm_PBcfg.c` holds the times of each channel. The values here belong to
bus A of the **invented** example ECU from [note 01](01_can_package_tour.md).

| Parameter | Example | Question it answers |
|---|---|---|
| Main function | 20 ms | How exact are all other times? |
| Message cycle | 500 ms | How often does an awake node show itself? |
| Repeat message time | 3,000 ms | How long does a node stay visible after a start? |
| NM timeout | 2,000 ms | How long may the bus be quiet before we prepare to sleep? |
| Wait before bus sleep | 1,500 ms | How long do the last frames have to leave the buffers? |

The standard asks for the same timeout and the same wait time in **all** nodes of the network (7.2.3).
Otherwise the nodes do not fall asleep together, and a late node can wake the others again.

The standard describes a frame of 8 bytes as an example: node id, control bits, then 6 bytes of user data
(7.6).

**Two values for a fast start.** After a start, a node can send its first NM frames faster than normal. This
needs a number of immediate frames *and* an immediate cycle time (7.7.1). If the number is 0, the cycle time
has no meaning. Always read such pairs together.

##### The receive path
The standard path is CanIf straight to CanNm (7.7.2). In this package CanIf can call a user function in
`NeoComCo` first.

```mermaid
sequenceDiagram
  participant I as CanIf
  participant U as User function
  participant N as CanNm
  Note over I,N: CAN interrupt
  I->>U: any id of the NM range
  U->>U: sort by sender
  U->>N: CanNm_RxIndication
  N->>N: copy data, set flag
  Note over N: next main function call
  N->>N: restart NM timeout
```
*The interrupt only stores data and a flag. The state machine reacts in the task.*

The user function exists because one CanIf entry covers a whole block of ids. It knows which id belongs to
which sender, so the project can observe single nodes. CanNm itself does not need this: for its state
machine it is enough that *any* node still sends.

##### Optional features
A project switches these features on or off in the configuration.

| Feature | What it gives |
|---|---|
| User data through Com | Signals travel inside the NM frame |
| Remote sleep indication | A node learns that only it keeps the bus awake (7.9.1) |
| Passive mode | The node receives NM frames but never sends any (7.9.3) |
| Partial networking | Bits in the frame request groups of functions (7.11) |

##### NM and the normal traffic
NM frames and application frames are separate PDU groups. BswM can start them one after the other. The
example in [Mode rules and reports](../../01_Mode-Management/01_learning/02_mode_rules_and_reports.md) waits
until the first own NM frame is confirmed, and only then starts the application frames.

| Topic | The standard | This package |
|---|---|---|
| NM timeout | Restarted by reception and by own transmission (7.2.1) | Same, at the next main function call |
| Receive call | CanIf to CanNm | CanIf, user function, CanNm |
| NM frame during bus sleep | Report a possible network start (7.2.3) | Same |

#### 3. Worked Example

All times come from the invented table above.

**Start.** The network is requested. The repeat message state lasts 3,000 ms with a frame every 500 ms:
3,000 / 500 = about **6 frames**. Only after that may the node become quiet.

**Shutdown.** The ECU no longer needs the bus. Another node still does. Times are in seconds.

| Time | Event |
|---|---|
| 10.0 | Own release. The state becomes ready sleep, own NM frames stop |
| 10.0 to 12.5 | The other node keeps sending. Each frame restarts the 2 s timeout |
| 12.5 | Last NM frame on the bus |
| 14.5 | Timeout: prepare bus sleep |
| 16.0 | Bus sleep |

The bus sleeps 2.0 + 1.5 = **3.5 s** after the last NM frame. It does not matter when this ECU
released the network. The call period of 20 ms adds a little to each step.

**Reading a trace.** An ECU that stays awake is often not guilty. Find who sent the last NM frame.
Then subtract 3.5 s from the moment of sleep. If both agree, this ECU did its job.

**Choosing the timeout.** The timeout must be clearly longer than the message cycle. Otherwise one lost
frame could end the communication. With a cycle of 500 ms:

| Timeout | Frames that may be lost in a row |
|---|---|
| 1,000 ms | 0 for sure; the second frame arrives exactly at the limit |
| 2,000 ms | 2; the third frame arrives at 1,500 ms |
| 3,000 ms | 4 |

In general, with timeout = n × cycle, n − 2 lost frames are safe. A longer timeout is more robust, but the
whole network stays awake longer and uses more energy.

#### 4. Elsewhere

LIN needs no such agreement: one commander sends a sleep command. Older vehicle networks used a
logical ring, where each node passed a token to the next. That shows exactly who is alive, but it is
slow with many nodes. AUTOSAR NM has no ring. Each node decides alone from what it hears.

**Related**
- [03 · CAN interface](03_can_interface.md)
- [04 · CAN state manager and bus off](04_can_state_manager_and_bus_off.md)
- [06 · CAN transceiver](06_can_transceiver.md)
- [General · Network management](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/07_network_management.md)
- [Shutdown and after-run](../../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
