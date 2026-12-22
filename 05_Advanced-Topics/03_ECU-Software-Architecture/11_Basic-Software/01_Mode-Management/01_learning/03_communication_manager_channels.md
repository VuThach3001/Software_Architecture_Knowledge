---
id: ecu-bsw-mode-management-n-03-communication-manager-channels
title: Communication manager channels
kind: concept
packages: [NeoComServices, NeoComCo, NeoFrStack, NeoComVeh, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COMManager, section: "7.1.3.4, 7.2.2.2, 7.2.4.1, 7.2.4.2, 7.3.1, 7.5, 8.4.5.1" }
  code:
    - { package: NeoComServices, path: "NeoComServices/ComM", symbols: [ComM_RequestComMode, ComM_BusSM_ModeIndication, ComM_CommunicationAllowed] }
    - { package: NeoComCo, path: "NeoComCo" }
    - { package: NeoFrStack, path: "NeoFrStack/FrNm" }
    - { package: NeoComVeh, path: "NeoComVeh" }
    - { package: configuration_output, path: "_neoout", symbols: [ComM_Cfg_Internal.h, ComM_PBcfg.c, neocomco_lyr_commusrif_cfg.c, neo_OsArSchedExtn_NeoSched_Reduced.txt] }
status: draft
---

# Cornell Notes

## Topic: Communication manager channels

### Cue Column
- How does a software function wake a bus without knowing the bus?
- Which settings differ between the three channels?
- How does the ComM learn the real state of a bus here?
- Why does the LIN channel stay on for 5 s after a request of 1 s?
- Which way do the partial-network requests of other ECUs take?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["Functions: ignition,<br/>diagnostics, pump, ..."] -->|"one demand bit each"| M["32-bit demand word"]
  M --> K["Calibration masks:<br/>function to bus and PNC"]
  K -->|"60 requests<br/>every 5 ms"| U["ComM users"]
  U --> C["3 channels"]
  U --> P["56 PNC machines"]
  P -->|"keep awake"| C
  C --> S["Bus state managers<br/>and NM"]
  classDef app fill:#cfe8ff
  classDef cdd fill:#fff3b0
  classDef svc fill:#e6d9ff
  class F app
  class M,K cdd
  class U,C,P,S svc
```
*A project layer sits between the functions and the ComM users. It decides by calibration data which bus a function needs.*

Short recap. A **user** asks the Communication Manager (ComM) for FULL or NO communication. One FULL
request is enough to keep a channel awake. The states, the sub-states and the NM variants are
explained in the general note
[Communication manager](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/01_learning/03_communication_manager.md).
This note shows how the three real channels are requested, started and released.

#### 2. In the Reference Package

##### The channels

| | FlexRay main bus | LIN bus | CAN sub-bus |
|---|---|---|---|
| NM variant | FULL | LIGHT | FULL |
| Main function | 5 ms | 10 ms | 5 ms |
| Task | `NeoTask_FrSyncnJob3` | `NeoTask_C2_Q1_10ms` | `NeoTask_C5_Q1_5ms` |
| Core | 2 | 2 | 5 |
| Users | 57 (1 direct, 56 through PNCs) | 1 | 1 |
| Partial network clusters (PNC) | 56 | none | none |

That makes 59 users with an effect. The 60th is a reserved CAN user without a channel: its requests
go nowhere.

##### Requests in two levels
1. **Function level.** Up to 32 functions own one bit each in a demand word. The project's request
   function sets or clears this bit and always returns "OK". Callers are, for example, the ignition
   logic, diagnostics, the fuel pump, sensor drivers, and the NM callbacks of two buses.
2. **ComM level.** Every 5 ms a process in `NeoTask_FrSyncnJob3` combines the calibration masks of
   all set bits. Then it calls `ComM_RequestComMode` for 4 bus users and 56 PNC users. A PNC demand
   stays set for at least 4 s after it appears.

Two consequences:
- *Which bus does this function wake?* The answer is in the **calibration data**, not in the C code.
- The "OK" says only "bit stored". A limitation inside the ComM is not visible to the function.

For LIN there is an extra gate: when the battery voltage is low, the LIN demand is removed.

##### Inside the ComM
`ComM_RequestComMode` counts. A **changed** request moves a counter up or down in each channel or PNC
of the user. "Highest wins" is then simply "counter above zero". Equal requests change nothing, so
60 calls every 5 ms do no harm. Two more inputs exist besides the counters: an active diagnostic
session (from the Dcm) keeps a channel awake, and a wake-up from the bus starts it passively.

The channel's main function takes a snapshot of all requests and walks through **all possible state
changes in one call**. From "no communication" it can reach "network requested" at once, if
communication is allowed.

##### Polling instead of indications
In the standard, a bus state manager reports its mode through `ComM_BusSM_ModeIndication`, and the
ComM passes it on (SWS_COMManager 8.4.5.1). Here this function checks its parameters and does
nothing else. Instead, each channel main function **asks** the bus state manager for its mode and
repeats its request while the answer differs. A change is therefore seen up to one period later.

The ComM also reports mode changes to the BswM. But no BswM port is configured for them
([note 02](02_mode_rules_and_reports.md)), so these calls have no effect. The BswM hears about the
buses only from the bus state managers.

##### PNCs
A user request moves the PNC to "requested". The PNC then sets its bit in the transmitted NM data
(7.1.3.4) and keeps the FlexRay channel awake through a second counter.

> [!NOTE]
> Requests of **other** ECUs take a different way. FlexRay NM collects the relevant PNC bits from
> received and own NM frames and passes the sum through the PduR to Com. A project part in `NeoComVeh`
> reads this signal every 5 ms. It decides which clusters are active, and so which received frames are
> monitored. The ComM is not on this path: its receive-signal ids are "invalid", so its 56 PNC machines
> do not see these requests.

##### What is switched off
Inhibition can be used (prevent wake-up, limit to no communication), but its state is not stored in
non-volatile memory. Only one caller was found: a function that takes the ECU off the FlexRay bus
on purpose. Synchronous wake-up, the PNC gateway and the RTE interface are off. Who sets
"communication allowed", and how the network holds the after-run, is explained in
[System control, power and terminal 15](../../../08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md).

#### 3. Worked Example
**A function needs LIN for only one second.** Channel data: NM variant LIGHT, minimum full time
500 ticks, light timeout 0, main function 10 ms.

```mermaid
stateDiagram-v2
  [*] --> NoCom
  NoCom --> Requested: counter above 0 and communication allowed
  Requested --> ReadySleep: 500 ticks over and counter is 0
  ReadySleep --> NoCom: light timeout 0, same call
```
*The LIN channel. The minimum time starts when "network requested" is entered.*

1. *t = 0:* the function sets its bit. The 5 ms process requests FULL for the LIN user, and the
   counter goes from 0 to 1.
2. The next LIN main function enters "network requested", asks the LIN state manager for full
   communication and loads the timer: 500 × 10 ms = **5 s**.
3. *t = 1 s:* the function clears its bit. The counter is 0, but the timer still has about 400 ticks.
   The bus stays on.
4. *t ≈ 5 s:* the timer reaches 0 and no request is left. The channel enters "ready sleep". The light
   timeout is 0, so the **same call** goes on to "no communication".
5. The LIN state manager stops the bus and reports it to the BswM. Rule 10 runs its list with 3
   actions; the last one stops the LIN PDU groups.

If the function held LIN for 8 s, the timer would already be 0. The channel would then stop in the next
main function after the release: at most about 15 ms later (5 ms process plus 10 ms main function).

The same numbers on the CAN sub-bus would give another result: with NM variant FULL the
minimum time is not used, and the network management decides when the bus sleeps.

#### 4. Elsewhere

| Question | The standard says | This package does |
|---|---|---|
| Who calls the ComM? | Users, for example software components (through the RTE) | One project process for all 60 users |
| Real bus mode | Indicated by the bus state manager (8.4.5.1) | Polled in each main function |
| Leaving FULL with LIGHT | Minimum time, then light timeout (7.2.4.1, 7.2.4.2) | Same: 5 s, then 0 s |
| Remote PNC request | The ComM reads it from Com signals | A project part reads the Com signal, not the ComM |

An **alternative** is runtime power management in Linux. A driver calls "get" and "put" on a device,
and a usage counter decides, just like the ComM counter. "Autosuspend" adds a delay before the
device sleeps. The difference: autosuspend counts from the **last use**, while the ComM minimum time
counts from the **start**. So a long use gets no extra time in the ComM.

**Related**
- [01 Mode manager package](01_mode_manager_package.md) · [02 Mode rules and reports](02_mode_rules_and_reports.md)
- [Shutdown and after-run](../../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)
- Atlas: [Communication stack (NeoComServices)](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
