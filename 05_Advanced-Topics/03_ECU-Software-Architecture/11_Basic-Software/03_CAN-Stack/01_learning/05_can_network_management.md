---
id: ecu-bsw-can-stack-n-05-can-network-management
title: CAN network management
kind: concept
packages: [NeoCanStack, configuration_output, generated_intermediates, NeoComCo]
sources:
  spec:
    - { release: R19-11, document: SWS_CANNetworkManagement, section: "7.2.1, 7.2.1.1, 7.2.1.3, 7.2.2, 7.2.3, 7.6, 7.7.1, 7.7.2" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm.c", symbols: [CanNm_MainFunction] }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm_RxIndication.c" }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm_Inl.h" }
    - { package: configuration_output, path: "_neoout/CanNm_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/CanNm_Cfg_Internal.h" }
    - { package: configuration_output, path: "_neoout/BswM_Cfg_LE.h" }
    - { package: NeoComCo, path: "NeoComCo/NeoNmAppl_UsrData/neonmappl_usrdata.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
status: draft
---

# Cornell Notes

## Topic: CAN network management

### Cue Column
- Who is called first when a network management frame arrives?
- How long after the last frame does the bus go to sleep?
- Which configured value has no effect at all?
- Why does the first own NM frame matter for all other frames?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> BusSleep
  BusSleep --> Repeat: network request
  Repeat --> Normal: 4 s, still needed
  Repeat --> Ready: 4 s, released
  Normal --> Ready: release
  Ready --> Normal: request
  Ready --> Prepare: 1 s without NM frame
  Prepare --> Repeat: request or NM frame
  Prepare --> BusSleep: 0.75 s
  BusSleep: Bus sleep
  Repeat: Repeat message
  Normal: Normal operation
  Ready: Ready sleep
  Prepare: Prepare bus sleep
```
*The times are the configured values of bus A. A node in normal operation keeps the others awake.*

Every node that needs the bus sends an NM frame again and again. When all are silent, all go to sleep
together. The idea is explained in
[Network management](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/07_network_management.md).

#### 2. In the Reference Package

| Parameter | Value |
|---|---|
| Main function | 10 ms, core 2 |
| Message cycle | 200 ms |
| Repeat message time | 4,000 ms |
| NM timeout | 1,000 ms |
| Wait before bus sleep | 750 ms |
| Transmit timeout | 60 ms |
| Remote sleep indication | 500 ms |

The frame has 8 bytes: node id, control bits, then 6 bytes of user data.

**One value does nothing.** An "immediate" cycle of 10 ms is configured for a fast start. The number of
immediate frames is 0. So the fast phase never happens. Always read such pairs together.

**The receive path has an extra stop.** The standard path is CanIf straight to CanNm. Here CanIf calls
a user function in `NeoComCo` first.

```mermaid
sequenceDiagram
  participant I as CanIf
  participant U as User function
  participant N as CanNm
  Note over I,N: CAN interrupt, core 2
  I->>U: any id of the NM range
  U->>U: drop own id, count per sender
  U->>N: CanNm_RxIndication, length 8
  N->>N: copy data, set flag
  Note over N: next 10 ms call, core 2
  N->>N: restart NM timeout
```
*The interrupt only stores data and a flag. The state machine reacts in the task.*

The user function exists because one CanIf entry covers a whole block of ids. It sorts out the
sender and passes a fixed length of 8 on to CanNm. The minimum length was already checked by CanIf.

| Feature | Bus A |
|---|---|
| User data through Com, remote sleep, communication control | On |
| Node detection, bus load reduction, passive mode | Off |
| Partial networking, coordinator support | Off |

**NM opens the gate for normal traffic.** Reaching full communication does not start the normal
transmit PDUs. BswM starts the receive group and the NM group. The normal transmit group waits for the
**confirmation of the first own NM frame**. A dead bus gives no confirmation, so the ECU does not fill
it with normal frames. The request is cleared in prepare bus sleep and must be earned again.

| Topic | The standard | This package |
|---|---|---|
| NM timeout | Restarted by reception and by own transmission (7.2.1) | Same, but only at the next 10 ms call |
| Receive call | CanIf to CanNm | CanIf, user function, CanNm |
| NM frame during bus sleep | Report a possible network start, and an error to DET (7.2.3) | Same |

#### 3. Worked Example

**Start.** The network is requested. The repeat message state lasts 4,000 ms with a frame every 200 ms:
4,000 / 200 = about **20 frames**. Only after that may the node become quiet.

**Shutdown.** The ECU no longer needs the bus. Another node still does. Times are in seconds.

| Time | Event |
|---|---|
| 10.0 | Own release. The state becomes ready sleep, own NM frames stop |
| 10.0 to 12.3 | The other node keeps sending. Each frame restarts the 1 s timeout |
| 12.3 | Last NM frame on the bus |
| 13.3 | Timeout: prepare bus sleep |
| 14.05 | Bus sleep |

The bus sleeps 1.0 + 0.75 = **1.75 s** after the last NM frame. It does not matter when this ECU
released the network. The 10 ms call period adds a little to each step.

**Reading a trace.** An ECU that stays awake is often not guilty. Find who sent the last NM frame.
Then subtract 1.75 s from the moment of sleep. If both agree, this ECU did its job.

**How many lost frames are safe?** The timeout is 1,000 ms and the cycle 200 ms. After three lost
frames the next one arrives at 800 ms, which is safe. After four lost frames it arrives at 1,000 ms,
exactly at the limit. Then the result depends on small delays.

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
