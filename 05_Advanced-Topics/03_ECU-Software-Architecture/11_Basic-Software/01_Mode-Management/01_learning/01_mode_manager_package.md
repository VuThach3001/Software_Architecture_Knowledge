---
id: ecu-bsw-mode-management-n-01-mode-manager-package
title: Mode manager package
kind: concept
packages: [NeoBSMM, NeoConf, NeoComVeh, NeoComDia, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWModeManager, section: "7.1, 7.1.3.1, 7.1.4, 7.2.3" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM_Init, BswM_RequestMode, BswM_CanSM_CurrentState, BswM_MainFunction] }
    - { package: NeoConf, path: "NeoConf/NeoBSMM/BswM" }
    - { package: configuration_output, path: "_neoout", symbols: [BswM_Cfg_General.h, BswM_PBcfg.c] }
status: reviewed
---

# Cornell Notes

## Topic: Mode manager package

### Cue Column
- Which part of the mode manager is code, and which part is configuration?
- Who writes the rules, if the package holds none?
- Why can it be right that nothing happens directly after `BswM_Init`?
- What happens when a second request arrives while the first one is still running?
- In whose task does an action list run?
- What is `BswM_MainFunction` for?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Mode request<br/>on a port"] --> B{"Another request<br/>in progress?"}
  B -->|"no"| C["Store the mode,<br/>evaluate the port's rules"]
  B -->|"yes"| Q["Wait in a queue"]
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
it, and what a design must consider when several tasks or cores use it.

#### 2. In the Reference Package

##### A small engine with foreign rules
`NeoBSMM/BswM` holds C files, headers, generator templates, workflows and checks. The C code is a
generic engine and contains no rule. The project folder `NeoConf/NeoBSMM/BswM` contains no rule
either. It holds the general settings, a header that maps the lock, and a C file for project hooks.
The rules come from the packages that own a bus or a service:

| Configuration owner | What its rules are about |
|---|---|
| Vehicle communication (`NeoComVeh`) | One set of rules per bus: which PDU groups run in which bus state |
| Diagnostics (`NeoComDia`) | Requests of the diagnostic module |

The generator merges all parts into one configuration, `_neoout/BswM_PBcfg.c`. Two things follow:
- To change a rule, find its owner first. A change in the BswM folder is the wrong place.
- Count rules in the **merged** result. An input file can also describe a variant that a project
  does not select.

##### The example ECU
All three communication notes of this topic use the same small, **invented** ECU. Its buses are not
those of a real product.

| | Bus A | Bus B |
|---|---|---|
| Type | CAN, 500 kbit/s | CAN, 250 kbit/s |
| Network management (NM) | Yes, with NM frames | No NM frames |
| BswM ports | Bus state; "start or stop Tx" request | Bus state |
| BswM rules | 4 | 2 |

Together these are 3 ports and 6 rules. Note 02 lists them.

##### Start: initialised, but still quiet
`BswM_Init` takes the configuration, sets the initial rule states and marks the module as
initialised. How it is reached is told in
[Startup two and mode manager](../../../08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md).

What happens next depends on the ports. A port can have an **initial mode**. Without one, the
standard treats the condition as *undefined* and does not arbitrate a rule that contains it (7.1.4).
Such a rule starts to work only when **every** port in its expression has received a first request.
This is often wanted: no list runs before the state of the bus is really known.

##### One request at a time
A request can arrive while another one is processed. The standard demands that the BswM postpones it
and processes it directly afterwards, if its port is immediate (7.1.3.1). The package solves this in
the usual way:
- **Engine free:** mark it as busy, store the mode, evaluate the rules of this port, run the lists,
  then serve the waiting requests.
- **Engine busy:** put the request into a queue and return.

A lock protects the "busy" mark and the queue, also across cores. It is not held while an action list
runs, because an action list can call many other modules and take long.

> [!TIP]
> When you add a requester, check the size of the queue. It must hold the largest number of requests
> that can overlap. The worked example shows how to count them.

##### Several tasks, one instance
Bus state managers, diagnostics and project code run in different tasks, and these can be on
different cores. When they share one BswM instance, a waiting action list runs in the task of the
caller that is **already inside**, not in the task of its own requester. The integrator must
therefore plan the run time of all lists for every calling task. The standard says the same about
immediate requests: the integrator is responsible for the effect on the system (7.1.3.1).

##### What the main function does
`BswM_MainFunction` is a cyclic function. By the standard it evaluates all rules with a deferred
port. In this package it also serves requests that are still in the queue. That closes a small gap: a
request can be queued just after the active caller looked at the queue for the last time.

#### 3. Worked Example
The example ECU gets two tasks on two cores. The state manager of bus A runs on core 1, that of bus B
on core 2. Both report a new state at nearly the same time. All numbers are invented.

```mermaid
sequenceDiagram
  participant C1 as State manager A (core 1)
  participant B as BswM
  participant C2 as State manager B (core 2)
  C1->>B: Bus A: full communication
  Note over B: engine free, set "busy"
  B->>B: rules of bus A, list with 3 actions
  C2->>B: Bus B: full communication
  Note over B: engine busy, request waits
  B-->>C2: return, nothing switched yet
  B->>B: rules of bus B, list with 2 actions
  B-->>C1: clear "busy", return
```
*The two actions of bus B run on core 1, inside the task that wanted to report a state of bus A.*

1. Core 1 enters first. Its request is not in the queue; it is being served.
2. Core 2 finds the engine busy. Its request waits and the function returns. The PDU groups of bus B
   are still off at this moment.
3. Core 1 finishes the list of bus A, finds the waiting request and runs the list of bus B too:
   3 + 2 = 5 actions in one call.
4. If one action takes 20 µs, the task on core 1 is busy for about 5 × 20 = 100 µs, not for 60 µs.

**How long must the queue be?** Three callers use this BswM: the state managers of bus A and bus B,
and the project code that requests "start Tx". They run in three different tasks, and each one makes
only one request at a time. In the worst case one request is served and the other two wait. So the
queue needs **2** places. In general: number of requesters that can overlap, minus one. A caller
that makes two requests one after the other counts twice.

#### 4. Elsewhere

| Question | The standard says | This package does |
|---|---|---|
| Who supplies the rules? | The configuration of the ECU | The packages that own a bus or service; the generator merges them |
| Request during another request | Postpone it, process it directly afterwards (7.1.3.1) | Same, with a queue and a lock across cores |
| List type | Triggered or conditional (7.2.3) | Both can be generated (see note 02) |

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
