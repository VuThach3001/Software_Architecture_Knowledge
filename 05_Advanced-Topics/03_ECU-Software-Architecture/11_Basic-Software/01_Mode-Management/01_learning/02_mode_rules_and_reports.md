---
id: ecu-bsw-mode-management-n-02-mode-rules-and-reports
title: Mode rules and reports
kind: flow
packages: [NeoBSMM, NeoCanStack, NeoComServices, NeoComVeh, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWModeManager, section: "7.1.1, 7.1.4, 7.2.3, 7.2.5, 8.3.3, 8.3.24" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM_CanSM_CurrentState, BswM_RequestMode, BswM_Dcm_CommunicationMode_CurrentState] }
    - { package: NeoBSMM, path: "NeoBSMM/neo_BswM_ConfigTools" }
    - { package: NeoComServices, path: "NeoComServices/Com", symbols: [Com_IpduGroupStart, Com_TxConfirmation, Com_MainFunctionTx] }
    - { package: configuration_output, path: "_neoout", symbols: [BswM_Report.html, BswM_PBcfg.c, neo_OsArSchedExtn_NeoSched_Reduced.txt] }
status: draft
---

# Cornell Notes

## Topic: Mode rules and reports

### Cue Column
- Which 13 rules exist, and what does each one switch?
- Which files does the rule report consist of, and how many graphs are really about rules?
- Why does "CAN full communication" not start the application frames?
- In which task and on which core does each step of the Tx start run?
- When are the diagnostic rules evaluated for the first time after a start?

### Notes Section

#### 1. Essence

![Starting the application frames of the CAN sub-bus, step by step](assets/02_mode_rules_and_reports-start-tx-trace.svg)
*Two events are needed: the bus is up, and the own network-management frame was really sent. Only then rule 4 starts the application frames.*

Short recap. A rule is a logical expression over ports. A **triggered** list runs only when the
rule result changes; a **conditional** list runs at every evaluation
(SWS_BSWModeManager 7.1.1, 7.2.3). See
[BSW mode manager](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/01_learning/02_bsw_mode_manager.md)
for the general idea and [note 01](01_mode_manager_package.md) for the engine. Here we read the
real rules.

#### 2. In the Reference Package

##### The 13 rules

| Rule | True when | What its list does |
|---|---|---|
| 0 | CAN: bus-off | Report bus-off, stop application Tx and NM Tx, disable NM, clear Tx flag |
| 1 | CAN: full communication | Start Rx and NM Tx, enable NM |
| 2 | CAN: no communication | Stop Rx |
| 3 | CAN: silent communication | Stop application Tx and NM Tx, disable NM, clear Tx flag |
| 4 | Request is "start Tx" **and** CAN is full | Start application Tx, set Tx flag |
| 5 | Request is "stop Tx" | Stop application Tx, clear Tx flag |
| 6 | FlexRay: online, passive | Stop Tx, disable NM, clear Tx flag |
| 7 | FlexRay: online | Start Rx, Tx and the PNC group, enable NM, set Tx flag |
| 8 | FlexRay: ready, wakeup, startup or halt request | Stop Rx and Tx, disable NM, clear Tx flag |
| 9 | LIN: full communication | Select schedule, start Rx and Tx, two callouts |
| 10 | LIN: no communication | Two callouts, stop Rx and Tx |
| 11 | Diagnostics: "Rx on, Tx off" on **any** of 3 buses | Start Rx, stop Tx on all three buses; if false: list of rule 12 |
| 12 | Diagnostics: "Rx and Tx on" (with NM) on **any** bus | Start all Rx and Tx groups |

```mermaid
flowchart LR
  CS["CAN state port"] --> R1["Rules 0 to 3"]
  CS --> R4["Rule 4"]
  GR["Start/stop Tx request port"] --> R4
  GR --> R5["Rule 5"]
  FS["FlexRay state port"] --> R6["Rules 6 to 8"]
  LS["LIN state port"] --> R9["Rules 9 and 10"]
  D["3 diagnostic ports"] --> R11["Rules 11 and 12"]
  classDef svc fill:#e6d9ff
  class CS,GR,FS,LS,D,R1,R4,R5,R6,R9,R11 svc
```
*Only rule 4 combines two different sources. Rules 11 and 12 need all three diagnostic ports.*

The "Tx flag" is a project flag per bus. The generated signal code reads it and prepares a frame only while
it is set. All initial rule states are FALSE. The lists of rules 11 and 12 are conditional; the
other 11 lists are triggered.

##### The report
The package `neo_BswM_ConfigTools` (12 files) writes `BswM_Report.html` and graph descriptions, and a
script turns these into pictures. `_neoout` holds **22** of them: 13 rule graphs, 7 port graphs, one
overview and a logo. The folder has 1,367 SVG files in total, but the other 1,345 belong to `neo_Nds`
and describe network data, not mode rules.

The report shows 0 errors and 1 warning: no event request port is configured. It also says for each
port that no initial value exists. That line matters most, as the next sections show.

> [!TIP]
> Start with the graph of a **port**. It answers: "this state changed, what can happen now?"

##### Rules that need three ports: diagnostics
Rules 11 and 12 read all three diagnostic ports, and none has an initial value. The standard does not
arbitrate a rule with an undefined condition (7.1.4). So, after a start:
- *A request for one bus only:* the mode is stored, but the ports of the other two buses are still
  undefined. The rules are **not evaluated yet**.
- *A request for all channels:* the diagnostic module reports 3 buses one after another. The
  first two reports only store a mode. The third one evaluates the rules.

And because "any bus" is enough, one bus in "Rx on, Tx off" stops Tx on all three.

#### 3. Worked Example
**Start of the application frames on the CAN sub-bus**, from request to last action:

| Step | What happens | Task | Core |
|---|---|---|---|
| 1 | The CAN state manager reaches full communication and calls `BswM_CanSM_CurrentState` | `NeoTask_C5_Q1_5ms` | 5 |
| 2 | Rules 0–4 are checked. Rule 1 is true: Rx and NM Tx groups start, NM is enabled. Rule 4 is skipped, its second port is still undefined | same call | 5 |
| 3 | CAN network management sends the own NM frame | `NeoTask_C2_Q1_10ms` | 2 |
| 4 | The Tx interrupt reports the frame as sent; Com only remembers this | interrupt | 2 |
| 5 | `Com_MainFunctionTx` of the sub-bus sees the mark and calls the notification, which sets "own NM frame confirmed" | `NeoTask_C5_Q1_5ms`, last step | 5 |
| 6 | In the next run the project's communication layer sees the new flag and calls `BswM_RequestMode` with "start Tx" | `NeoTask_C5_Q1_5ms` | 5 |
| 7 | Rules 4 and 5 are checked. Rule 4 is now true | same call | 5 |
| 8 | Action 1: `Com_IpduGroupStart` for the application Tx group | same call | 5 |
| 9 | Action 2, the last one: a callout sets the Tx flag | same call | 5 |

Later in the same run `Com_MainFunctionTx` may send the first application frame. The way back is
shorter: when network management prepares the bus sleep, the project layer clears its "confirmed" flag
and requests "stop Tx" (rule 5).

**Why this detour?** A confirmed CAN frame was acknowledged by another node. So the application frames
start only when somebody listens (own reading).

**How long does it take?** The interrupt can come at any time, so step 5 follows within one period of
5 ms. Then the ECU waits for the next run, about 5 ms. From interrupt to rule 4: at most about 10 ms.

**After a bus-off.** Rule 0 stops both Tx groups, and rule 4 becomes false because CAN is no longer
"full". When CAN reports "full" again, the port still stores "start Tx", unless the bus prepared to
sleep in between. So one single call makes
rule 1 **and** rule 4 true, and the application frames return without a new NM confirmation.

#### 4. Elsewhere

| Question | The standard says | This package does |
|---|---|---|
| First evaluation, initial state FALSE, triggered list | Result true: run the list; result false: do nothing (7.2.5) | Same |
| A port without a value | Rule is not evaluated (7.1.4) | Same, and all 7 ports start like this |
| Reading the rules | No report defined | HTML report plus one graph per rule and port |

An **alternative** is a state machine written by hand or generated from a state chart, as in a
Zephyr application with its state machine framework. There, "bus up, not confirmed" would be a named
state. In the BswM this state is hidden: it exists only as "rule 1 is true, rule 4 is not". Rules
are easy to add one by one, but a sequence is harder to see.

**Related**
- [01 Mode manager package](01_mode_manager_package.md) · [03 Communication manager channels](03_communication_manager_channels.md)
- [Startup two and mode manager](../../../08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md)
- Atlas: [System services (NeoBSMM)](../../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
