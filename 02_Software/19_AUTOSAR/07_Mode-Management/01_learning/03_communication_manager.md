---
id: ar-mode-management-n-03-communication-manager
title: Communication manager
kind: concept
packages: [NeoComServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COMManager, section: "1, 5.3, 5.4, 7, 7.1.1, 7.2, 7.2.2, 7.2.3, 7.2.4, 7.3.1, 7.3.1.1, 7.3.1.2, 7.4, 7.5, 9.1, 9.2, 9.3" }
    - { release: R19-11, document: EXP_ModeManagementGuide, section: "3.4" }
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.6.2" }
  code:
    - { package: NeoComServices, path: "NeoComServices/ComM", symbols: [ComM_RequestComMode, ComM_CommunicationAllowed, ComM_EcuM_WakeUpIndication] }
    - { package: configuration_output, path: "_neoout", symbols: [ComM_Cfg_Internal.h, ComM_PBcfg.c, nmappl_std_comm_lcfg.c, NmAppl_Std_Proc_Ini, neocomco_lyr_commusrif_cfg.c] }
status: draft
---

# Cornell Notes

## Topic: Communication manager

### Cue Column
- What is a ComM *user*, and why does a user not know about channels?
- Which three communication modes exist, and which two may a user request?
- What does "highest wins" mean?
- What are the sub-states of NO and FULL communication for?
- What does the `CommunicationAllowed` flag gate, and who sets it?
- How do the NM variants FULL, PASSIVE, LIGHT, LINSLAVE and NONE differ?
- What are wake-up inhibition and "limit to no communication"?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> NO_COM
  state NO_COM {
    NoPending --> RequestPending: user or Dcm request, or wakeup
    RequestPending --> NoPending: request withdrawn
  }
  state FULL_COM {
    NetworkRequested --> ReadySleep: no request left
    ReadySleep --> NetworkRequested: new user request
  }
  RequestPending --> FULL_COM: CommunicationAllowed = TRUE
  FULL_COM --> SILENT_COM: NM prepare bus-sleep
  SILENT_COM --> FULL_COM: user request or NM network mode
  SILENT_COM --> NO_COM: NM bus-sleep
  FULL_COM --> NO_COM: NM bus-sleep
```
*One such machine runs per channel. Users see only the three main states; the sub-states exist to leave the bus together with the other nodes.*

**Purpose.** The Communication Manager is a resource manager: it collects *bus communication
requests* from users and switches the communication capability of each channel on or off
through the bus state managers (SWS_COMManager 1). A **user** — a SW-C, a runnable, the BswM
or the Dcm — asks for a *communication mode* and never needs to know on which channel or
bus it communicates (1, 7). ComM controls BSW modules only; the actual bus state belongs to
CanSM, FrSM, LinSM or EthSM (7.4).

**Modes and arbitration.** There are three modes per channel (7, 7.2):

| Mode | Transmit | Receive | NM (variant FULL) | Can be requested by a user? |
|---|---|---|---|---|
| FULL_COMMUNICATION | on | on | network requested | yes |
| SILENT_COMMUNICATION | off | on | network released | no — only for NM shutdown synchronisation |
| NO_COMMUNICATION | off | off | network released | yes |

Requests are combined with **"highest wins"**: one user asking for FULL is enough
(SWS_ComM_00686). Requests are not queued; a user's newer request overwrites its older one
(SWS_ComM_00500). With NM variant FULL, LIGHT or NONE, an active diagnostic session indicated by the Dcm counts
as a FULL request (SWS_ComM_00866). Every channel has its own state machine, so a LIN channel can be awake
while the CAN channel sleeps (SWS_ComM_00051).

**The sub-states.** NO_COMMUNICATION splits into *no pending request* and *request pending*
(7.2.2). A request, a validated wakeup from the EcuM or an NM restart moves it to *pending*,
and only there is the `CommunicationAllowed` flag read: when it is TRUE the channel enters
FULL_COMMUNICATION (SWS_ComM_00895, 00896). The flag is FALSE after init and is set through
`ComM_CommunicationAllowed` — with the flexible EcuM, by the BswM (SWS_ComM_00884, 5.4).
FULL_COMMUNICATION splits into *network requested* and *ready sleep* (7.2.4): while a user
still wants the bus, ComM calls `Nm_NetworkRequest`; when the last request goes, it moves to
ready sleep and releases the network. The cluster then agrees on bus sleep, NM reports
*prepare bus-sleep* (→ SILENT) and *bus-sleep* (→ NO). Leaving in this coordinated way
avoids other nodes logging timeouts because one ECU just went silent (rationale of
SWS_ComM_00879/00880).

```mermaid
sequenceDiagram
  participant U as User
  participant C as ComM
  participant S as CanSM
  participant N as Nm
  U->>C: ComM_RequestComMode(user, FULL)
  Note over C: NO_COM: request pending, CommunicationAllowed is TRUE
  C->>S: CanSM_RequestComMode(channel, FULL)
  S-->>C: ComM_BusSM_ModeIndication(FULL)
  C->>N: Nm_NetworkRequest(channel)
  Note over C: FULL_COM: network requested
  U->>C: ComM_RequestComMode(user, NO)
  C->>N: Nm_NetworkRelease(channel)
  N-->>C: ComM_Nm_PrepareBusSleepMode, later ComM_Nm_BusSleepMode
```
*An active start-up on CAN (after 9.1), then the release (after 9.3). A passive wakeup is the same, but ComM calls `Nm_PassiveStartUp` instead (9.2).*

**NM variants** set how a channel leaves the bus (7.5):

| Variant | May keep the bus awake? | How shutdown is synchronised |
|---|---|---|
| FULL | yes | AUTOSAR NM |
| PASSIVE | no | AUTOSAR NM |
| LIGHT | — | ComM timeout (`ComMNmLightTimeout`) |
| LINSLAVE | no (the LIN SM repeats wakeups) | by the LIN master |
| NONE | — | none; the ECU's power is switched off |

Only FULL and PASSIVE guarantee that all nodes go to sleep together; with LIGHT a node can
keep restarting because of a late frame from another node (7.5).

**Inhibition** (7.3.1) lets a privileged SW-C limit communication: **wake-up inhibition**
ignores new FULL requests while the channel is not yet in FULL, so a faulty local wakeup cannot
wake the whole network (7.3.1.1); passive wakeups are never inhibited. **Limit to NO
communication** forces a channel that was actively requested into ready sleep and ignores new
FULL requests — the tool a network master uses against an ECU that keeps the bus awake
(7.3.1.2). Both are suspended during an active diagnostic session (SWS_ComM_00182).

**Partial networks.** With PNC support, ComM runs one more state machine per *partial network
cluster*; each PNC is a bit in the NM user data, and users request PNCs instead of whole
channels (7.1.1). I-PDU groups of the PNCs are switched by the BswM, not by ComM (7.1.1,
EXP_ModeManagementGuide 3.4).

#### 2. In the Reference Package
- ComM is `NeoComServices/ComM`; configuration in `_neoout/ComM_Cfg_Internal.h` and
  `_neoout/ComM_PBcfg.c`. **3 channels**: FlexRay main bus (NM FULL, partial networking on,
  5 ms), LIN (NM LIGHT, 10 ms) and a CAN sub-bus (NM FULL, 5 ms).
- **56 PNCs**, all on the FlexRay channel, and **60 users**: 56 named like the PNCs, one per
  channel and one reserved CAN user. Synchronous wakeup is off; wake-up inhibition and limit to
  no-com are enabled; reset after forced no-com is off.
- `CommunicationAllowed` is not set by the BswM (it has no ComM actions, note 02). The
  network-management process `NmAppl_Std_Proc_Ini`, in the init task `NeoTask_C1_Q1_Ini`, sets
  it TRUE for every channel; `NmAppl_Std_Proc_FrSyncnJob`, in a FlexRay-synchronised task, sets
  it FALSE once system control is in PREPARE_SHUTDOWN or SHUTDOWN
  (`_neoout/nmappl_std_comm_lcfg.c`, `_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt`).
- User requests come from a project communication layer: `_neoout/neocomco_lyr_commusrif_cfg.c`
  calls `ComM_RequestComMode` per bus user and per PNC user.
- Channel main functions run in `NeoTask_C2_Q1_10ms` (LIN), `NeoTask_C5_Q1_5ms` (CAN) and a
  FlexRay-synchronised task (FlexRay channel and PNCs) (`_neoout/neo_OsArSchedExtn_OsOverallConf.xml`).

`ComM_Init` itself runs pre-OS in the EcuM init list
([07 State manager init lists](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md));
the BswM's reactions to bus states are in
[09 Startup two and mode manager](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md),
and how network prolongers hold the after-run in
[10 System control, power and terminal 15](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md).

#### 3. Worked Example
Two users share a CAN channel with NM variant FULL; `CommunicationAllowed` is TRUE.
1. User A requests FULL. Highest wins → target FULL. The channel goes NO (pending) → FULL
   (network requested): `CanSM_RequestComMode(FULL)`, then `Nm_NetworkRequest`.
2. User B requests FULL too: nothing changes on the bus.
3. User A releases (requests NO). B still wants FULL, so the target stays FULL.
4. User B releases. No request is left: FULL (ready sleep), `Nm_NetworkRelease`. The ECU still
   transmits while other nodes keep the bus awake.
5. All nodes are ready: NM indicates prepare bus-sleep → SILENT (Rx only, Tx off), then
   bus-sleep → NO_COMMUNICATION, and ComM requests NO from CanSM.
6. If user A asks again during step 5's SILENT phase, the channel returns to FULL at once
   (SWS_ComM_00877).

> [!TIP]
> "ComM said FULL" means "the ECU may communicate", not "the bus is up". The real bus state
> comes from the bus state manager; the target and actual mode can differ for a while
> (SWS_ComM_00092).

#### 4. Elsewhere

| | AUTOSAR ComM | Linux SocketCAN | Zephyr | AUTOSAR Adaptive |
|---|---|---|---|---|
| Who switches the bus | ComM via bus state manager | Administrator: `ip link set can0 up` | Driver API `can_start` / `can_stop` (to verify) | Network management in State Management via network handles (to verify) |
| Arbitration of users | Highest wins per channel | None; any open socket just uses it | Reference counting with runtime PM `get` / `put` | Requests per network handle (to verify) |
| Coordinated sleep | AUTOSAR NM | Not built in | Not built in | AUTOSAR NM (to verify) |

The nearest general-purpose idea is reference-counted power management, such as Zephyr's
device runtime PM: each user takes and releases the device, and it powers down when the
count is zero. ComM adds what a vehicle network needs on top: a cluster-wide agreement on
when to stop transmitting.

**Related**
- [01 ECU state manager](01_ecu_state_manager.md) (wakeup validation) · [02 BSW mode manager](02_bsw_mode_manager.md) · [04 Startup and shutdown sequence](04_startup_and_shutdown_sequence.md)
- [Communication stack (general)](../../08_Communication-Stack/README.md)
- Atlas: [Communication stack packages](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
