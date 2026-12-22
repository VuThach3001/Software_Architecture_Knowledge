---
id: ecu-startup-and-shutdown-n-09-startup-two-and-mode-manager
title: Startup two and mode manager
kind: concept
packages: [NeoESM, NeoBSMM, Rte, NeoConf, NeoOs]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.1.2, 7.3.3, 7.3.7, 8.3.2.3" }
    - { release: R19-11, document: SWS_BSWModeManager, section: "5.2, 7.1, 7.1.3.1, 7.1.4, 7.2.3, 7.2.4, 7.2.5, 8.3.15" }
  code:
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Startup.c", symbols: [EcuM_StartupTwo] }
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM_Init, BswM_MainFunction] }
    - { package: NeoConf, path: "NeoConf/SWAdp/swadp.c", symbols: [Rte_Start_Proc] }
status: reviewed
---

# Cornell Notes

## Topic: Startup two and mode manager

### Cue Column
- What should StartPostOS do according to the standard, and what does `EcuM_StartupTwo` do here?
- How does the BSW Mode Manager work: ports, rules, action lists?
- What is the difference between immediate and deferred mode requests?
- In this project, which job does the BswM have, and which jobs does it *not* have?
- Where is the RTE started?
- Why can `EcuM_StartupTwo` be called on every core but initialise BswM only once?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph Arb["Mode arbitration"]
    P1["Mode request ports"] --> R["Rules: logical expressions"]
    P2["Mode indications"] --> R
  end
  subgraph Ctl["Mode control"]
    R -->|"true"| AT["Action list (true)"]
    R -->|"false"| AF["Action list (false)"]
    AT --> A["Actions: ComM, PduR, Rte, SchM, Nm, callouts"]
    AF --> A
  end
  classDef svc fill:#e6d9ff
  classDef rte fill:#ffe4b3
  class P1,P2,R,AT,AF svc
  class A rte
```
*Mode requests feed rules; each rule's result selects an action list, and actions call other modules. One idea: arbitration decides, control acts.*

With the "flexible" ECU State Manager (EcuM-Flex, SWS_BSWModeManager 5.2) the EcuM
only starts and stops the ECU; everything in between is the **BSW Mode Manager's**
job. StartPostOS is short: start the schedule manager, initialise the BswM, initialise
the schedule manager, start timing (SWS_ECUStateManager 7.3.3). From then on the BswM
drives the rest of the start-up, for example through `EcuMDriverInitListBswM` or rules
that start communication and the RTE (7.1.2, 7.3.7).

The BswM itself is a rule engine with two halves, arbitration and control (SWS_BSWModeManager 7), as drawn above.

Requests are **immediate** (rules evaluated in the caller's context) or **deferred**
(evaluated in the next `BswM_MainFunction`) (7.1.3.1). Action lists can be *triggered*
(run only when the rule result changes) or *conditional* (run every time) (7.2.3).
After `BswM_Init`, a port with a configured initial value can be used at once. A port
without one is undefined until its first request, and rules that use it wait (7.1.4). The
first result of a rule is handled in a special way (7.2.5). The general topic is
`02_Software/19_AUTOSAR/07_Mode-Management`.

#### 2. In the Reference Package

##### `EcuM_StartupTwo`
`NeoESM/EcuM/EcuM_Startup.c` keeps a flag per core so that each core runs it once:
- the **start-up core** sets the private phase to "post-OS start-up" and calls
  `BswM_Init` with the post-build configuration;
- **every core** calls `SchM_Init()`.

There is no `SchM_Start` and no `SchM_StartTiming`; the schedule manager is the RTE
generator's, and the BSW main functions are mapped as processes into OS tasks (note
08). The call comes from the global OS `StartupHook`, so this all happens inside
`StartOS`, before the first task (note 08).

##### Where the RTE starts
`Rte_Start` is called by `Rte_Start_Proc` (in `NeoConf/SWAdp/swadp.c`), an early process of
the first init task `NeoTask_C1_Q1_Ini`, right after `Dem_Init` and two driver processes
(`_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt`). So the RTE is started by the task
configuration, not by a BswM action. It is stopped by system control when the ECU
prepares to shut down (note 11).

##### What the BswM does here
The BswM (`NeoBSMM/BswM`, generated `_neoout/BswM_Cfg*.c`, report `_neoout/BswM_Report.html` with
one graph per rule) has 7 mode request ports and 13 rules, all about **communication**:

| Port source | Rules (examples) | Actions |
|---|---|---|
| CAN state manager indication (sub-bus) | full, silent, no communication, bus-off | Enable or disable PDU groups, bus-off indication |
| FlexRay state manager indication (main bus) | online, online passive, ready/wakeup/halt | PDU group switching |
| LIN state manager indication | full / no communication | LIN schedule and PDU groups |
| Diagnostic comm mode (3 buses) | enable or disable Rx/Tx | Enable or disable transmission |
| Diagnostic generic request (sub-bus) | start / stop Tx | Enable or disable bus transmission |

All 7 ports are processed **immediately** (`BSWM_IMMEDIATE` in `_neoout/BswM_PBcfg.c`; the
number of deferred requests is 0). `BswM_MainFunction` still runs every 10 ms, in
`NeoTask_C2_Q1_10ms`. The actions are 9 user callouts into the project's communication
layer, 16 PDU-group switches, 4 network-management controls and 1 LIN schedule switch
(`_neoout/BswM_Cfg_AC.h`).

What the BswM does **not** do here:
- no EcuM mode indications, run requests or wakeup sources are configured;
- no EcuM actions (`GoDown`, `SelectShutdownTarget`, state switch) are configured;
- the BswM driver init list is empty (the memory and comm stacks are initialised in
  the EcuM list, note 07);
- RUN/POST_RUN handling in the EcuM is switched off.

> [!TIP]
> If you look for "who decides to go to drive, after-run or shutdown", do not search the
> BswM. In this project that is system control's state machine (`neo_SyC_States`,
> note 10); the BswM only reacts to bus states.

<details>
<summary>Why split the work this way? (own reading)</summary>

The system-control package predates EcuM-Flex and contains platform logic that the BswM
cannot express easily: debounced terminal 15, prolongers of the after-run, NvM-backed
timeout history, main relay diagnosis. Keeping it means the BswM stays small and
standard, while the ECU life cycle uses a proven, platform-wide state machine
(interpretation, to verify).
</details>

#### 3. Worked Example
The CAN state manager reports "bus-off" on the sub-bus:
1. It calls the BswM's request interface for its port. The port is immediate, so the BswM
   looks at the 5 rules that use this port at once, in the CAN state manager's context
   (SWS_BSWModeManager 7.1.3.1). The port has no initial value: before its first report
   these rules are not evaluated (7.1.4).
2. The bus-off rule becomes true.
3. Its action list calls the project's bus-off callout, stops the two transmit groups
   (application and network management), disables network management and ends with a callout
   that disables bus transmission.
4. When the indication returns to "full communication", the full-com rule turns true. Its
   action list starts only the receive group and the network-management transmit group,
   and enables network management. A second rule starts the application transmit group
   and enables bus transmission again. It needs "full communication" and a stored
   "start Tx" request. After a bus-off this request is normally still stored, so both
   rules become true in the same call.

#### 4. Elsewhere

| Item | AUTOSAR standard | Reference package |
|---|---|---|
| StartPostOS | `SchM_Start`, `BswM_Init`, `SchM_Init`, `SchM_StartTiming` | `BswM_Init` (master), `SchM_Init` (all cores) |
| Caller | First autostart task | OS `StartupHook` |
| BSW init after OS | `EcuMDriverInitListBswM` or rules | None (done pre-OS) |
| RTE start | BswM action `Rte_Start` | Init-task process |
| ECU life cycle | BswM rules with EcuM run requests | System control state machine |
| BswM scope | Whole ECU mode management | Communication modes only |

**Related**
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)
- [08 Starting the OS](08_starting_the_os.md), [10 System control, power and terminal 15](10_system_control_power_and_terminal_15.md)
- Package pages: [System services atlas (NeoBSMM, NeoESM)](../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
