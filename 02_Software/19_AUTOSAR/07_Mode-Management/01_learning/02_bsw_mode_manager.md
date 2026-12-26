---
id: ar-mode-management-n-02-bsw-mode-manager
title: BSW mode manager
kind: concept
packages: [NeoBSMM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWModeManager, section: "1, 5.2, 5.4, 5.5, 7.1, 7.1.1, 7.1.2, 7.1.3, 7.1.3.1, 7.1.4, 7.2, 7.2.1, 7.2.2, 7.2.3, 7.2.4, 7.2.5, 7.3, 7.4, 7.6, 9.1, 9.2, 10.2.49" }
    - { release: R19-11, document: EXP_ModeManagementGuide, section: "2.2, 2.5, 3.1, 3.2, 3.3, 3.4" }
    - { release: R19-11, document: SWS_ECUStateManager, section: "1" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM_Init, BswM_MainFunction, BswM_RequestMode] }
    - { package: configuration_output, path: "_neoout", symbols: [BswM_Cfg_General.h, BswM_Cfg_AC.h, BswM_Cfg_MRP.h, BswM_PBcfg.c, BswM_PBcfg.h, BSWM_IMMEDIATE, BSWM_TRIGGER, BSWM_CONDITION] }
status: reviewed
---

# Cornell Notes

## Topic: BSW mode manager

### Cue Column
- What is the difference between a mode request, a mode indication and a mode switch?
- What is a BswM rule made of, and what may it *not* use as input?
- Immediate or deferred: in whose context is a rule evaluated?
- What is in an action list, and how deep may action lists be nested?
- Triggered or conditional: when does an action list run again?
- How does a rule behave right after `BswM_Init`?
- Which predefined actions exist, and how do you call anything else?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph In["Inputs (mode arbitration requests)"]
    SWC["SW-C mode request (via RTE)"]
    SM["Bus state managers: CanSM, FrSM, LinSM"]
    ECUM["EcuM: wakeup states, RUN requests"]
    OTH["ComM, Dcm, NvM, WdgM, timers"]
  end
  BSWM{{"BswM: rules, then action lists"}}
  subgraph Out["Actions"]
    COM["Com: I-PDU groups"]
    CMM["ComM: allow com, mode limitation"]
    EM["EcuM: target, GoDownHaltPoll, init list"]
    RTE["RTE / SchM: start, stop, mode switch"]
    USR["User callouts"]
  end
  SWC --> BSWM
  SM --> BSWM
  ECUM --> BSWM
  OTH --> BSWM
  BSWM --> COM
  BSWM --> CMM
  BSWM --> EM
  BSWM --> RTE
  BSWM --> USR
  classDef app fill:#cfe8ff
  classDef svc fill:#e6d9ff
  classDef rte fill:#ffe4b3
  classDef ecu fill:#d9f2d9
  class SWC app
  class ECUM,OTH,BSWM,CMM,EM,USR svc
  class RTE rte
  class SM,COM ecu
```
*The BswM is a hub: many modules feed it mode requests and indications, and its action lists reach back into most of the BSW. It owns no hardware itself.*

**What it is.** The BSW Mode Manager arbitrates mode requests from SW-Cs and BSW modules
with simple rules and performs actions on the result (SWS_BSWModeManager 1). It is the BSW
half of vehicle and application mode management, and, with the flexible EcuM, the place
where the ECU's own states are kept as modes (SWS_ECUStateManager 1). The EcuM reports its
wakeup states to it and, with ECU mode handling, its RUN-request status (5.2).

**Three words for mode traffic.** A *mode manager* is the only party that may change a mode;
*mode users* are told about switches and may read the current mode (EXP_ModeManagementGuide
2.2). A *mode request* asks a manager for a mode, without a guarantee; a *mode switch* is the
manager announcing a transition (EXP 2.5). The BswM additionally takes *mode indications* —
current states reported by BSW modules such as the bus state managers, the EcuM or the WdgM —
and treats them exactly like requests (7.1.3).

##### Mode arbitration
A **rule** is a Boolean expression over *mode conditions*, combined with AND, OR, XOR, NOT
or NAND (7.1.1, 7.1.2). A condition compares a request port with a mode (EQUAL / NOT_EQUAL)
or checks an event port (SET / CLEARED). Rules are evaluated when an input changes or in the
main function, and the result selects a *true* or a *false* action list. A rule may **not**
use another rule's result as input (SWS_BswM_00117): chaining goes through action lists
instead.

**Immediate or deferred** is configured per request port (7.1.3.1):

| | Immediate | Deferred |
|---|---|---|
| Evaluated | At once, in the caller's context | In the next `BswM_MainFunction` |
| Rules evaluated | Only those using this condition | All rules with a deferred condition |
| Latency | Shortest (action lists run immediately, SWS_BswM_00062) | Up to one main-function period |
| Risk | Runs in the caller's context — maybe an ISR | Predictable, in the BswM task |

Requests that arrive while the BswM is busy are postponed: an immediate one is processed
right after the current work, a deferred one in the next main function (SWS_BswM_00068,
00069).

```mermaid
sequenceDiagram
  participant M as CanSM
  participant B as BswM
  participant C as Com
  Note over M,B: immediate port
  M->>B: BswM_CanSM_CurrentState(FULL_COM)
  B->>B: evaluate rules that use this port
  B->>C: action list: start I-PDU groups
  B-->>M: return
  Note over M,B: deferred port
  M->>B: BswM_CanSM_CurrentState(NO_COM)
  B-->>M: return (request stored)
  Note over B: next BswM_MainFunction
  B->>B: evaluate all deferred rules
  B->>C: action list: stop I-PDU groups
```
*The same input, configured two ways: immediate runs the actions inside the caller; deferred only stores the value (compare 9.1 and 9.2).*

**After `BswM_Init`.** A condition whose port has no initial value is *undefined*, and a
rule with an undefined condition is not evaluated until a first request arrives
(SWS_BswM_00064, 00241). Event ports start CLEAR (7.1.4).

##### Mode control
An **action list** is an ordered list whose items are actions, references to other action
lists, or rules to evaluate in place — so a hierarchy of rules can be built, at most seven
levels deep (7.2, SWS_BswM_00037). Items run in increasing index order (SWS_BswM_00260); an
action that returns `E_NOT_OK` aborts the list if "abort on fail" is set (7.2.3). If several
top-level lists are due, the higher list priority runs first (SWS_BswM_00275).

An action list is either **triggered** — it runs only when its rule's result *changes* (false
→ true for the true list) — or **conditional** — it runs *every time* the rule evaluates to
that result (7.2.3). The first evaluation after init compares with a configured "previous
result" (true, false or undefined), so a triggered list can fire at start-up or stay silent
(7.2.5).

**Actions.** A predefined set covers the common jobs: ComM allow-communication and mode
limitation, EcuM shutdown target, `GoDownHaltPoll`, state switch and the BswM driver init list,
I-PDU group switching, LIN schedule switch, NM control, RTE start, stop and mode switch, SchM
switch, timer control (10.2.49 and the containers after it). Anything else is a
user callout or any other BSW function (SWS_BswM_00039, 00040).

**Timers** are request sources too: an action starts or stops them, they count down in the
main function and are always arbitrated deferred (7.3). **Multicore:** there is one BswM per
partition, each with its own configuration, executing its action lists locally (7.4).

#### 2. In the Reference Package
- The module is `NeoBSMM/BswM`. The generated `_neoout/BswM_Cfg_General.h` holds the main function
  period and the switch for multicore support.
- There is no single rule file. Each package that owns a bus supplies the rules for it, and the
  generator merges them into `_neoout/BswM_PBcfg.c`.
- The request ports are in `_neoout/BswM_Cfg_MRP.h`. Typical ports are the indications of the bus
  state managers, the communication-mode requests of diagnostics and generic requests.
- The actions are in `_neoout/BswM_Cfg_AC.h`: I-PDU group switches, NM control, LIN schedule switches
  and user callouts.

To read such a configuration, count its parts first. A small **invented** ECU has two CAN buses:

| Part | Number | Content |
|---|---|---|
| Request ports | 3 | State of bus A, state of bus B, one generic request "start or stop transmission" |
| Rules | 6 | Initial state FALSE; four for bus A, two for bus B |
| Action lists | 6 | One triggered true list per rule |
| Actions | 13 | 10 I-PDU group switches, 1 NM control, 2 callouts |

Such a BswM is a switchboard for communication modes. In the reference package, the ECU life cycle
runs elsewhere. See
[09 Startup two and mode manager](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md)
(rules and a bus-off walk-through) and
[10 System control, power and terminal 15](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md).

#### 3. Worked Example
A self-written rule in pseudo-C, the shape a BswM generator typically produces (not taken
from any specification or tool):

```c
/* Rule R_DiagTx: deferred, triggered true list, init state FALSE */
boolean R_DiagTx(void)
{
    return (Mrp_CanSm == CANSM_FULL_COM) && (Mrp_DcmComMode != DISABLE_TX);
}
/* true list:  BswM_Action_PduGroupStart(PDUGRP_CAN_TX);   */
/* false list: BswM_Action_PduGroupStop(PDUGRP_CAN_TX);    */
```

Trace: after init the CAN state is NO_COM, so the rule is false; the stored previous result
is also false, so nothing happens. CanSM reports FULL_COM: at the next main function the rule
becomes true and the true list starts the Tx group, once. A tester disables transmission:
the rule turns false and the false list stops the group. Had the true list been *conditional*,
it would restart the group in every main function while the rule stays true.

> [!WARNING]
> An immediate port called from an interrupt runs your action lists in that interrupt
> (7.1.3.1). Keep such action lists short, or make the port deferred.

#### 4. Elsewhere

| | BswM (Classic) | Linux systemd | Zephyr SMF | AUTOSAR Adaptive |
|---|---|---|---|---|
| Model | Flat rules over mode inputs, action lists | Unit dependencies and targets | Hierarchical state machines in C | State machines of State Management (to verify) |
| Configured | ECU configuration, generated code | Unit files at run time | Application code | Manifests (to verify) |
| Inputs | Mode requests and indications | Events, sockets, devices | Application events | Requests from applications, platform events (to verify) |
| Outputs | Predefined BSW actions, callouts | Start or stop units | Entry, run and exit functions | Function group state changes (to verify) |

A BswM rule set is closest to a production-rule system: no explicit current state, only
inputs and reactions. Zephyr's State Machine Framework (SMF) and Adaptive's State Management
keep explicit states instead; if you need a state, the BswM way is to make it a mode (an
`SchM` mode switch) and test it as an input, as the guide does (EXP 3.3).

**Related**
- [01 ECU state manager](01_ecu_state_manager.md) · [03 Communication manager](03_communication_manager.md) · [04 Startup and shutdown sequence](04_startup_and_shutdown_sequence.md)
- [RTE (modes in the RTE)](../../04_RTE/README.md)
- Advanced: [09 Startup two and mode manager](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
