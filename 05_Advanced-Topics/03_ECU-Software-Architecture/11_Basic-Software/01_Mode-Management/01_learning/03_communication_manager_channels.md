---
id: ecu-bsw-mode-management-n-03-communication-manager-channels
title: Communication manager channels
kind: concept
packages: [NeoComServices, NeoComCo, NeoComVeh, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COMManager, section: "7.1.1, 7.1.3.4, 7.2.4.1, 7.2.4.2, 7.5, 8.4.5.1" }
  code:
    - { package: NeoComServices, path: "NeoComServices/ComM", symbols: [ComM_RequestComMode, ComM_CommunicationAllowed] }
    - { package: NeoComCo, path: "NeoComCo" }
    - { package: NeoComVeh, path: "NeoComVeh" }
    - { package: configuration_output, path: "_neoout", symbols: [ComM_Cfg_Internal.h, ComM_PBcfg.c] }
status: reviewed
---

# Cornell Notes

## Topic: Communication manager channels

### Cue Column
- How does a software function wake a bus without knowing the bus?
- Which settings make two channels behave differently?
- How does the ComM learn the real state of a bus here?
- Why does the bus of the example stay on for 5 s after a request of 1 s?
- What does a partial network cluster add to a channel?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["Software functions"] -->|"one demand bit each"| M["Demand word"]
  M --> K["Calibration masks:<br/>function to bus"]
  K -->|"cyclic requests"| U["ComM users"]
  U --> C["ComM channels,<br/>one per bus"]
  C --> S["Bus state managers<br/>and NM"]
  classDef app fill:#cfe8ff
  classDef cdd fill:#fff3b0
  classDef svc fill:#e6d9ff
  class F app
  class M,K cdd
  class U,C,S svc
```
*A project layer sits between the functions and the ComM users. It decides by calibration data which bus a function needs.*

Short recap. A **user** asks the Communication Manager (ComM) for FULL or NO communication. One FULL
request is enough to keep a channel awake. The states, the sub-states and the NM variants are
explained in the general note
[Communication manager](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/01_learning/03_communication_manager.md).
This note shows how a channel is requested, started and released.

#### 2. In the Reference Package

##### What makes a channel
A channel is the ComM's view of one bus. The generated tables in `_neoout/ComM_PBcfg.c` hold one entry
per channel. The table shows the entries for the **invented** example ECU of
[note 01](01_mode_manager_package.md):

| Setting | Bus A | Bus B |
|---|---|---|
| NM variant | FULL | LIGHT |
| Main function | every 10 ms | every 10 ms |
| Users | 3 | 1 |
| Who ends the communication? | Network management, together with the other nodes | A timer in the ComM |

The **NM variant** is the most important line. The standard describes it in 7.5:

| Variant | Can this ECU keep the bus awake? | Shutdown |
|---|---|---|
| FULL | Yes | Synchronised by network management |
| PASSIVE | No | Synchronised by network management |
| LIGHT | No NM frames exist | By a timeout in the ComM |
| NONE | No NM frames exist | By switching off the ECU |

##### Requests in two levels
1. **Function level.** A function of the software, for example diagnostics, owns one bit in a demand
   word. It sets the bit when it needs communication and clears it afterwards.
2. **ComM level.** A cyclic process of the project combines the calibration masks of all set bits. Then
   it calls `ComM_RequestComMode` for the ComM users.

The gain is a clean split. A function says only *that* it needs communication. *Which* bus this means is
written in the **calibration data**, not in the C code. So the same function works in a vehicle with
other buses. The price is one more place to look when a bus does not wake up.

##### Inside the ComM
`ComM_RequestComMode` counts. A **changed** request moves a counter up or down in each channel of the
user. "Highest wins" is then simply "counter above zero". Equal requests change nothing, so
the cyclic calls do no harm. Two more inputs exist besides the counters: an active diagnostic
session (from the Dcm) keeps a channel awake, and a wake-up from the bus starts it passively.

The channel's main function takes a snapshot of all requests and walks through all possible state
changes in one call. From "no communication" it can reach "network requested" at once, if
communication is allowed. Who sets "communication allowed", and how the network holds the after-run, is
explained in
[System control, power and terminal 15](../../../08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md).

##### Polling instead of indications
In the standard, a bus state manager reports its mode through `ComM_BusSM_ModeIndication`
(SWS_COMManager 8.4.5.1). In this package each channel main function **asks** the bus state manager
for its mode and repeats its request while the answer differs. A change is therefore seen up to one
period later. The advantage: the ComM changes its state only in its own main function.

##### Partial network clusters
A bus can stay awake although only a few ECUs have work to do. A **partial network cluster** (PNC) is a
group of functions, spread over several ECUs, that is switched on and off together. The standard gives
each PNC one bit in the NM user data and one small state machine in the ComM (7.1.1):

1. A user requests the PNC. Its state becomes "requested".
2. The ComM sets the bit of this PNC in the transmitted NM data (7.1.3.4) and requests the channels
   that the PNC needs.
3. NM collects the bits of all nodes and passes the sum through Com to the ComM.

In the reference package a project part in `NeoComVeh` can evaluate this sum as well. When you follow a
PNC request from another ECU, search there and in the ComM.

#### 3. Worked Example
**A function needs bus B for only one second.** The values are invented: NM variant LIGHT, minimum full
time 3 s, light timeout 2 s, main function 10 ms. In ticks: 3 s / 10 ms = 300 and 2 s / 10 ms = 200.
(The standard proposes 5 s and 10 s as defaults of the two parameters.)

```mermaid
stateDiagram-v2
  [*] --> NoCom
  NoCom --> Requested: counter above 0 and communication allowed
  Requested --> ReadySleep: 300 ticks over and counter is 0
  ReadySleep --> NoCom: 200 ticks over
  ReadySleep --> Requested: new request
```
*Bus B of the example. The minimum time starts when "network requested" is entered.*

1. *t = 0:* the function sets its bit. The project process requests FULL for the user of bus B, and the
   counter goes from 0 to 1.
2. The next ComM main function enters "network requested", asks the state manager for full
   communication and loads the timer with 300 ticks.
3. *t = 1 s:* the function clears its bit. The counter is 0, but the timer still has about 200 ticks.
   The bus stays on.
4. *t ≈ 3 s:* the timer reaches 0 and no request is left. The channel enters "ready sleep" (7.2.4.1)
   and starts the light timeout.
5. *t ≈ 5 s:* the light timeout is over. The channel enters "no communication" (7.2.4.2). The state
   manager stops the bus and reports it to the BswM. Rule 6 of note 02 stops the PDU groups of bus B.

| Request held for | "Ready sleep" at about | Bus off at about |
|---|---|---|
| 1 s | 3 s | 5 s |
| 2.5 s | 3 s | 5 s |
| 8 s | 8 s | 10 s |

In the last row the minimum time is already over when the request ends. Only the light timeout is left.

On bus A the result would be different. With NM variant FULL the minimum time is not used, and the
network management decides when the bus sleeps.

#### 4. Elsewhere

| Question | The standard says | This package does |
|---|---|---|
| Who calls the ComM? | Users, for example software components (through the RTE) | One project process for its users |
| Real bus mode | Indicated by the bus state manager (8.4.5.1) | Polled in each main function |
| Leaving FULL with LIGHT | Minimum time, then light timeout (7.2.4.1, 7.2.4.2) | Same |

An **alternative** is runtime power management in Linux. A driver calls "get" and "put" on a device,
and a usage counter decides, just like the ComM counter. "Autosuspend" adds a delay before the
device sleeps. The difference: autosuspend counts from the **last use**, while the ComM minimum time
counts from the **start**. So a long use gets no extra time from the minimum time.

**Related**
- [01 Mode manager package](01_mode_manager_package.md) · [02 Mode rules and reports](02_mode_rules_and_reports.md)
- [Shutdown and after-run](../../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)
- Atlas: [Communication stack (NeoComServices)](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
