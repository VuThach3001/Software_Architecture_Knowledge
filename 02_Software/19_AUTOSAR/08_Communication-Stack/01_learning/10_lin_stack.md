---
id: ar-communication-stack-n-10-lin-stack
title: LIN stack
kind: concept
packages: [NeoLinStack, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_LINInterface, section: "7.1.1, 7.1.2, 7.1.3, 7.1.4, 7.1.5, 7.2, 7.3, 7.6.3" }
    - { release: R19-11, document: SWS_LINStateManager, section: "7.1.6, 8.3.2, 8.4.1, 8.5.1" }
    - { release: R19-11, document: SWS_LINDriver, section: "7.4" }
  code:
    - { package: NeoLinStack, path: "NeoLinStack/LinSM/LinSM_ScheduleRequest.c" }
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinIf_ScheduleRequest.c" }
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinIf_Mainfunction.c" }
    - { package: NeoLinStack, path: "NeoLinStack/Lin/Lin.c" }
    - { package: configuration_output, path: "_neoout/LinIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/LinIf_Tp_PBcfg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
    - { package: configuration_output, path: "_neoout/LinIf_Cfg.c" }
status: draft
---

# Cornell Notes

## Topic: LIN stack

### Cue Column
- Why does a receive slot start with Lin_SendFrame?
- Which event proves a schedule change took effect?
- How does a diagnostic response get bus time?
- What determines the interval between two polls?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant I as LinIf on master
  participant D as LIN Driver
  participant S as Slave node
  participant U as Upper layer
  Note over I,D: A receive entry becomes due
  I->>D: Lin_SendFrame with receive direction
  D->>S: Frame header on bus
  S-->>D: Response on bus
  Note over I,D: At the scheduled status check
  I->>D: Lin_GetStatus
  D-->>I: LIN_RX_OK and received data
  I->>U: Receive indication
```
*A successful unconditional receive slot on the master. The middle two arrows show bus traffic. The other arrows show software interactions on the master.*

A door module has a new switch position ready. Its software has updated the response buffer, yet the
central controller keeps seeing the old value. Before inspecting the switch logic, find out when the
controller last asked for that frame.

The Local Interconnect Network (LIN) divides a frame into a header and a response. The master initiates
the header. The publisher of that particular frame supplies the response. A master receiving a switch
position therefore starts by **sending a header**. The direction in a driver request describes what to do
with the response.

##### Follow one slot

On a master, the LIN Interface (LinIf) runs a schedule table for each channel. Its periodic channel main
function checks which entry is due and starts the corresponding frame. For an unconditional frame,
compare three possible assignments of the response.

| Publisher and subscriber | What the master does after initiating the header |
|---|---|
| Slave to master | Receive the response, check driver status and report successful reception |
| Master to slave | Supply the response and check transmission status |
| Slave to another slave | Leave the response to those two nodes and skip the response status check |

For the first row, `Lin_SendFrame` sets up the driver to receive after the header. LinIf calls
`Lin_GetStatus` after the maximum frame duration has elapsed and by the time the next entry is due. With
`LIN_RX_OK` it passes the data to the configured upper layer. A trace containing just the call that
starts the header leaves reception unproven.

For the second row, follow the data back one step. LinIf first asks the upper layer for the outgoing
payload through a trigger-transmit callback. If that request fails, LinIf skips transmission of the
unconditional frame. If it succeeds, the driver gets the payload with the frame request. LinIf can later
issue a successful transmit confirmation on `LIN_TX_OK`.

A slave sees a different sequence. When its driver recognizes a header, it calls
`LinIf_HeaderIndication`. The interface uses the protected identifier to determine the appropriate
response action. An irrelevant frame can be ignored. This is why a trace of a slave waiting for a
particular header needs the identifier as well as a timestamp.

##### Understand a change of schedule

The time between successive entry starts must be a multiple of `LinIfMainFunctionPeriod`. A
`RUN_CONTINUOUS` table repeats. A `RUN_ONCE` table normally runs through its entries before handing
control back. The configured resume position matters when a one-time table interrupts a repeating table.
A channel can also have the empty `NULL_SCHEDULE`.

On a master in full communication, the LIN State Manager (LinSM) forwards a valid schedule request to
LinIf immediately. An `E_OK` result from `LinSM_ScheduleRequest` means acceptance. To establish when the
switch took effect, look for `LinSM_ScheduleRequestConfirmation`. LinSM can supervise the wait with a
timer serviced by its own main function.

For a switch away from a repeating table, the default timing lets the current entry end. Enabling
`LinIfScheduleChangeNextTimeBase` allows a switch once the status check establishes completion of the
frame transfer. This difference matters when a long slot leaves spare time after the response.

##### Account for unusual traffic

A sporadic slot lets the master select a pending frame according to configured priority. An
event-triggered header instead gives several eligible slaves a chance to respond. If responses collide,
the master switches to the configured collision resolution table at the end of that slot.

Diagnostics also need space in the schedule. The optional LIN transport protocol (LinTp) in LinIf carries
diagnostic requests and responses. A schedule needs master request frames to send a request and slave
response frames to collect a reply. Even a slave with its complete answer ready must wait for a suitable
header.

#### 2. In the Reference Package

In the reference package, follow `NeoLinStack/LinSM/LinSM_ScheduleRequest.c` into
`LinIf_ScheduleRequest`. Inspect the schedule handling in `NeoLinStack/LinIf/LinIf_ScheduleRequest.c`.
Follow the indirect send call in `LinIf_Mainfunction.c` to the `Lin_SendFrame` entry in
`_neoout/LinIf_Cfg.c`. Open the driver in `NeoLinStack/Lin/Lin.c` for the status interface.

The generated `NeoTask_C2_Q1_10ms.c` calls the LinSM main function before the LinIf main function. Use
`_neoout/LinIf_PBcfg.c` for the channel configuration and `_neoout/LinIf_Tp_PBcfg.c` for transport
settings. To establish a particular frame's actual recurrence, also identify the active table and any
switches during the observation.

#### 3. Worked Example

Suppose a master checks its table every 5 ms. A repeating table contains a switch poll, a lamp command
and a temperature poll. Their delays are 10, 15 and 10 ms respectively. Assume each frame fits its slot,
every check runs on time and the table remains active.

| Entry | First start | Next start |
|---|---|---|
| Switch poll | 0 ms | 35 ms |
| Lamp command | 10 ms | 45 ms |
| Temperature poll | 25 ms | 60 ms |

A switch update becomes available at 8 ms, after the first response has already gone out. The next header
for the switch arrives at 35 ms. The waiting time to that header is 27 ms, even though the master checks
the schedule every 5 ms. Allow additional time for the response and status check before the upper layer
can observe the change.

#### 4. Elsewhere

A controller polling devices on a serial link faces a similar calculation. Write down when each device
gets a turn, how long the reply can take and when software inspects it. Changing the polling loop
frequency only helps the first delay if it also changes the times at which that particular device gets a
turn.

**Related**
- [03 · PDU Router](03_pdu_router.md)
- [11 · FlexRay stack](11_flexray_stack.md)
- [Communication manager](../../07_Mode-Management/01_learning/03_communication_manager.md)
- [Reference package · Other Buses](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
