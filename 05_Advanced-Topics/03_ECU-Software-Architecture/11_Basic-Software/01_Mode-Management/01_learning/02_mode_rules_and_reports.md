---
id: ecu-bsw-mode-management-n-02-mode-rules-and-reports
title: Mode rules and reports
kind: flow
packages: [NeoBSMM, NeoCanStack, NeoComServices, NeoComVeh, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWModeManager, section: "7.1.1, 7.1.4, 7.2.3, 7.2.5, 8.3.3, 8.3.24" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM", symbols: [BswM_CanSM_CurrentState, BswM_RequestMode] }
    - { package: NeoBSMM, path: "NeoBSMM/neo_BswM_ConfigTools" }
    - { package: NeoComServices, path: "NeoComServices/Com", symbols: [Com_IpduGroupStart, Com_TxConfirmation, Com_MainFunctionTx] }
    - { package: configuration_output, path: "_neoout", symbols: [BswM_Report.html, BswM_PBcfg.c] }
status: reviewed
---

# Cornell Notes

## Topic: Mode rules and reports

### Cue Column
- What does a rule table tell you, and in which order do you read it?
- Which files does the rule report consist of?
- Why does "bus A is in full communication" not start the application frames in the example?
- In which task does each step of the Tx start run?
- When is a rule with two ports evaluated for the first time?

### Notes Section

#### 1. Essence

![Starting the application frames of bus A, step by step](assets/02_mode_rules_and_reports-start-tx-trace.svg)
*Two events are needed: the bus is up, and the own network-management frame was really sent. Only then rule 2 starts the application frames. The example is invented.*

Short recap. A rule is a logical expression over ports. A **triggered** list runs only when the
rule result changes; a **conditional** list runs at every evaluation
(SWS_BSWModeManager 7.1.1, 7.2.3). See
[BSW mode manager](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/01_learning/02_bsw_mode_manager.md)
for the general idea and [note 01](01_mode_manager_package.md) for the engine. Here we read a small
rule table and the report that the package makes from such a table.

#### 2. In the Reference Package

##### What the rules switch
The rules of the package connect bus states with a few kinds of actions:

| Action | Function behind it | Effect |
|---|---|---|
| Start or stop a PDU group | `Com_IpduGroupStart`, `Com_IpduGroupStop` | Com handles or ignores these PDUs |
| Enable or disable NM sending | Network management interface | The own NM frames start or stop |
| Callout | Project function | For example set a "Tx flag" that the signal code reads |

##### A rule table to practise with
This table belongs to the **invented** example ECU of note 01. The rules of a real project look
similar, but their number and content depend on its buses.

| Rule | True when | What its list does |
|---|---|---|
| 1 | Bus A: full communication | Start Rx and NM Tx, enable NM |
| 2 | Request is "start Tx" **and** bus A is full | Start application Tx, set Tx flag |
| 3 | Bus A: silent communication or bus-off | Stop application Tx and NM Tx, clear Tx flag |
| 4 | Bus A: no communication | Stop Rx |
| 5 | Bus B: full communication | Start Rx and Tx |
| 6 | Bus B: no communication | Stop Rx and Tx |

```mermaid
flowchart LR
  CS["State port of bus A"] --> R1["Rules 1, 3 and 4"]
  CS --> R2["Rule 2"]
  GR["Start/stop Tx request port"] --> R2
  BS["State port of bus B"] --> R5["Rules 5 and 6"]
  classDef svc fill:#e6d9ff
  class CS,GR,BS,R1,R2,R5 svc
```
*Only rule 2 combines two sources.*

All six lists are triggered, and all initial rule states are FALSE. The ports have no initial value.

Read such a table in three steps:
1. **Pick a port.** Which rules use it? Only these are evaluated when the port changes.
2. **Check the other ports of the rule.** If one of them never got a value, the rule is not evaluated
   (7.1.4). For rule 2 this means: the first bus state alone is not enough.
3. **Look for the opposite.** Every "start" needs a rule that stops the same group again. Here rule 3
   is the partner of rules 1 and 2 for sending, and rule 4 is the partner of rule 1 for reception.

##### The report
The package `neo_BswM_ConfigTools` writes `BswM_Report.html` and graph descriptions, and a
script turns these into pictures. The output folder `_neoout` then holds one graph per rule, one graph
per port and one overview. The example ECU would get 6 + 3 + 1 = 10 graphs. Other tools write pictures
into the same folder, so filter by file name.

The report also lists errors and warnings of the configuration, and it shows for each port whether an
initial value exists. That line matters for the first evaluation, as step 2 above shows.

> [!TIP]
> Start with the graph of a **port**. It answers: "this state changed, what can happen now?"

#### 3. Worked Example
**Start of the application frames on bus A**, from request to last action. The example ECU has a
communication task of 10 ms and a task of 20 ms for network management (invented).

| Step | What happens | Task |
|---|---|---|
| 1 | The CAN state manager reaches full communication and calls `BswM_CanSM_CurrentState` | 10 ms |
| 2 | Rule 1 is true: the Rx and NM Tx groups start, NM is enabled. Rule 2 is skipped, its second port is still undefined | same call |
| 3 | CAN network management sends the own NM frame | 20 ms |
| 4 | The Tx interrupt reports the frame as sent; Com only remembers this | interrupt |
| 5 | `Com_MainFunctionTx` sees the mark and calls the notification, which sets "own NM frame confirmed" | 10 ms, last step |
| 6 | In the next run the project's communication layer sees the new flag and calls `BswM_RequestMode` with "start Tx" | 10 ms |
| 7 | Rule 2 is evaluated for the first time. It is true | same call |
| 8 | Action 1: `Com_IpduGroupStart` for the application Tx group | same call |
| 9 | Action 2, the last one: a callout sets the Tx flag | same call |

Later in the same run `Com_MainFunctionTx` may send the first application frame.

**Why this detour?** A confirmed CAN frame was acknowledged by another node. So the application frames
start only when somebody listens. A project can also choose the simple way and put the application
group into rule 1.

**How long does it take?** The interrupt can come at any time, so step 5 follows within one period of
10 ms. Then the ECU waits for the next run, about 10 ms. From interrupt to rule 2: at most about 20 ms.

**What happens after a bus-off?** Rule 3 becomes true and stops both Tx groups. Rules 1 and 2 become
false, because bus A is no longer "full". When the state manager reports "full" again, the port still
stores "start Tx". Rules 1 and 2 both change from false to true, so both lists run in the same call.
Triggered lists therefore need no extra "restart" rule.

#### 4. Elsewhere

| Question | The standard says | This package does |
|---|---|---|
| First evaluation, initial state FALSE, triggered list | Result true: run the list; result false: do nothing (7.2.5) | Same |
| A port without a value | Rule is not evaluated (7.1.4) | Same, and the report shows such ports |
| Reading the rules | No report defined | HTML report plus one graph per rule and port |

An **alternative** is a state machine written by hand or generated from a state chart, as in a
Zephyr application with its state machine framework. There, "bus up, not confirmed" would be a named
state. In the BswM this state is hidden: it exists only as "rule 1 is true, rule 2 is not". Rules
are easy to add one by one, but a sequence is harder to see.

**Related**
- [01 Mode manager package](01_mode_manager_package.md) · [03 Communication manager channels](03_communication_manager_channels.md)
- [Startup two and mode manager](../../../08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md)
- Atlas: [System services (NeoBSMM)](../../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
