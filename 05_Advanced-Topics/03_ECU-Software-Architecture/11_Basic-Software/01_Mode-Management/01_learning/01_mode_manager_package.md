---
id: ecu-bsw-mode-management-n-01-mode-manager-package
title: Mode manager package
kind: concept
packages: [NeoBSMM, NeoConf, NeoComVeh, NeoComDia, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWModeManager, section: "7.1, 7.1.3.1, 7.1.4, 7.2.3, 7.4" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM_Init, BswM_Deinit, BswM_RequestMode, BswM_CanSM_CurrentState, BswM_MainFunction] }
    - { package: NeoBSMM, path: "NeoBSMM/BswM/BswM_Prv_IntrptQueue.c" }
    - { package: NeoConf, path: "NeoConf/NeoBSMM/BswM" }
    - { package: configuration_output, path: "_neoout", symbols: [BswM_Cfg_General.h, BswM_PBcfg.c, neo_OsArSchedExtn_NeoSched_Reduced.txt] }
status: draft
---

# Cornell Notes

## Topic: Mode manager package

### Cue Column
- Which part of the mode manager is code, and which part is configuration?
- Who writes the rules, if the package holds none?
- Why does nothing happen right after `BswM_Init`?
- What happens when a second request arrives while the first one is still running?
- On which core does an action list run?
- What is left to do for `BswM_MainFunction`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Mode request<br/>on a port"] --> B{"Another request<br/>in progress?"}
  B -->|"no"| C["Store the mode,<br/>evaluate the port's rules"]
  B -->|"yes"| Q["Wait in a queue<br/>(6 places)"]
  C --> D["Run the action lists"]
  D --> E{"Queue empty?"}
  E -->|"no"| C
  Q -.-> E
  E -->|"yes"| F["Return to the caller"]
  classDef svc fill:#e6d9ff
  class A,B,C,D,E,F,Q svc
```
*One request is served completely before the next one starts. The caller that is already inside also serves the requests that arrive meanwhile.*

Short recap. The BSW Mode Manager (BswM) receives modes on **request ports**, evaluates
**rules** and runs **action lists**. An *immediate* port is served in the caller's context,
a *deferred* port in the next main function (SWS_BSWModeManager 7.1.3.1). The general note
[BSW mode manager](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/01_learning/02_bsw_mode_manager.md)
explains these terms. This note looks at the package itself: what it contains, who configures
it, and how it behaves when several cores call it at once.

#### 2. In the Reference Package

##### A small engine with foreign rules
`NeoBSMM/BswM` has 84 files: 26 C files, 27 headers, 17 generator templates, and the rest are
workflows, checks and descriptions. The C code is generic and contains no rule. The project
folder `NeoConf/NeoBSMM/BswM` contains no rule either. Its 3 files are the general settings, a header
that maps the lock, and a C file with one empty project hook. The rules come from the packages that own a bus or a service:

| Configuration owner | Rules | Ports | Action lists | Actions |
|---|---|---|---|---|
| CAN sub-bus (`NeoComVeh`) | 6 | 2 | 6 | 11 |
| FlexRay main bus (`NeoComVeh`) | 3 | 1 | 3 | 8 |
| LIN bus (`NeoComVeh`) | 2 | 1 | 2 | 8 |
| Diagnostics (`NeoComDia`) | 2 | 3 | 2 | 4 |
| **Sum** | **13** | **7** | **13** | **31** |

The generator merges them into one configuration (`_neoout/BswM_PBcfg.c`). It holds 30 actions,
not 31: the LIN file defines two schedule switches, but only one is used by a list.
`NeoComVeh` also holds a file for a second LIN variant. Its rules are not in the result.

##### Start: valid, but silent
`BswM_Init` checks the configuration pointer and the generator version, copies the initial rule
states and sets an "initialised" flag. If the version does not fit, it calls a project hook and
skips the initialisation. That hook is empty here, so the only sign is that the BswM stays
uninitialised. How `BswM_Init` is reached is told in
[Startup two and mode manager](../../../08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md).

No port has an initial mode. The standard then treats the condition as *undefined* and does not
arbitrate a rule that contains it (7.1.4). So after the start no rule runs until **every** port in
its expression has received a first request.

##### One request at a time
Each port function first asks for the engine, under a lock that works across cores:
- **Engine free:** set the "in progress" flag, store the mode, evaluate the rules of this port,
  run the lists, then serve the queue.
- **Engine busy:** put the request into a ring queue with 6 places and return at once.

The lock protects only the flag and the queue. It is not held while an action list runs.

> [!NOTE]
> The queue has a fixed size. While all 6 places are taken, a further request is not stored. The
> request services have no return value (as in the standard), so a design must keep the number of
> overlapping requests below this size.

A development aid counts nested calls and stores the last function involved in non-volatile
memory. So overlapping requests leave a trace.

##### Three cores, one instance
The generated settings say "multicore: off", and there is one instance. Still, three cores can enter it
(`_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt`):

| Requester | Task | Core |
|---|---|---|
| CAN state manager, diagnostics (Dcm), Tx start of the sub-bus | `NeoTask_C5_Q1_5ms` | 5 |
| FlexRay state manager | `NeoTask_FrSyncnJob3` | 2 |
| LIN state manager, `BswM_MainFunction` | `NeoTask_C2_Q1_10ms` | 2 |
| Project code of the diagnostics, only while a received signal asks for it | `NeoTask_C0_Q1_1000ms` | 0 |

The consequence: a queued action list runs in the task of the caller that is **already inside**,
not in the task of its own requester.

##### What the main function does
All 7 ports are immediate, so there is no deferred rule. `BswM_MainFunction` runs every 10 ms and
only serves requests that are still in the queue. This covers a small gap: a request can be
queued just after the active caller looked at the queue for the last time. The next request would
serve it too; the main function limits the wait to 10 ms.

#### 3. Worked Example
Core 5 and core 2 report a new bus state at nearly the same time.

```mermaid
sequenceDiagram
  participant C5 as CanSM (core 5)
  participant B as BswM
  participant C2 as FrSM (core 2)
  C5->>B: CAN sub-bus: full communication
  Note over B: engine free, set "in progress"
  B->>B: rules 0 to 4, CAN list with 3 actions
  C2->>B: FlexRay: online
  Note over B: engine busy, 1 of 6 places used
  B-->>C2: return, nothing switched yet
  B->>B: rules 6 to 8, FlexRay list with 4 actions
  B-->>C5: clear "in progress", return
```
*The four FlexRay actions run on core 5, inside the 5 ms task that wanted to report a CAN state.*

1. Core 5 enters first. Its request is not in the queue; it is being served.
2. Core 2 finds the engine busy. Its request takes place 1 and the function returns. The FlexRay
   PDU groups are still off at this moment.
3. Core 5 finishes the CAN list, finds the queued request and runs the FlexRay list too: 3 + 4 = 7
   actions in one call.
4. How many overlapping requests fit? One being served plus 6 waiting: **7**. An eighth would
   not be stored.

With 7 ports and few callers this limit is far away in normal operation (own reading). Check it again
before you add a requester in a fast interrupt.

#### 4. Elsewhere

| Question | The standard says | This package does |
|---|---|---|
| Request during another request | Postpone it, process it directly afterwards (7.1.3.1) | Same, but limited to 6 waiting requests |
| Several partitions | One instance with its own configuration per partition (7.4) | One instance, entered from three cores |
| Deferred ports | Possible, evaluated in every main function | None configured |
| Triggered and conditional lists | Both possible (7.2.3) | 11 triggered, 2 conditional (see note 02) |

An **alternative** outside AUTOSAR is an event queue with one owner task, for example a FreeRTOS
queue read by a "mode task". Then all actions always run in one known task and core. The price is
a delay until that task runs. The BswM chooses the opposite: a fast reaction, but in the context
of whoever called.

**Related**
- [02 Mode rules and reports](02_mode_rules_and_reports.md) · [03 Communication manager channels](03_communication_manager_channels.md)
- [Shutdown and after-run](../../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)
- Atlas: [System services (NeoBSMM)](../../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
