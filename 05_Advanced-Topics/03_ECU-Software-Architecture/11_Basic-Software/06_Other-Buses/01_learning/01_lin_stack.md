---
id: ecu-bsw-other-buses-n-01-lin-stack
title: LIN stack
kind: flow
packages: [NeoLinStack, NeoBSMM, NeoComDia, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_LINInterface, section: "7.2, 7.2.1, 7.6.3.1" }
    - { release: R19-11, document: SWS_LINStateManager, section: "7.1.6, 7.1.8" }
  code:
    - { package: configuration_output, path: "_neoout/LinIf_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/LinIf_Tp_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/LinSM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/BswM_Cfg_MRP.h" }
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinIf_ScheduleTableProc.c" }
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinIf_ScheduleRequest.c" }
    - { package: NeoLinStack, path: "NeoLinStack/LinIf/LinTp_Prv.h" }
    - { package: NeoBSMM, path: "NeoBSMM/BswM/BswM_Prv_AC.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
status: draft
---

# Cornell Notes

## Topic: LIN stack

### Cue Column
- Is LIN really used in this build, and how big is it?
- Who may change the schedule table?
- How does a diagnostic request get onto the bus?
- What happens when a one-time table ends?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  B["BswM<br/>full communication reached"] -->|normal table| S["LinSM"]
  D["Diagnostic software<br/>request to a slave"] -->|request table, response table| S
  S --> I["LinIf<br/>stores the wish, switches later"]
  I --> L["Lin driver"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#16324a
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class B,S svc
  class D app
  class I ecu
  class L mcal
```
*Two users ask for schedule tables. Only LinIf decides when the change takes place.*

On LIN the master sends every frame header. A **schedule table** lists which header goes out and how
long to wait before the next one. The general note [LIN stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/10_lin_stack.md)
explains frames, polling and confirmations. Three points are needed here:

- A `RUN_CONTINUOUS` table repeats. A `RUN_ONCE` table runs from first to last entry and then hands back.
- The bus is silent with the empty table `NULL_SCHEDULE`.
- Diagnostics need two special frames: a **master request** and a **slave response**.

#### 2. In the Reference Package

##### Is it used?

Yes. The stack is configured, linked and scheduled. The counts below are entries of the generated
configuration.

| Item | Count |
|---|---|
| Channels, transceivers | 1 and 1, the ECU is master |
| Application frames | 5: two sent, three received |
| Sporadic and event-triggered frames | 0 |
| Schedule tables | 4: empty, normal, master request, slave response |
| Transport connections | 7 to send, 7 to receive |

Compare the frames with the tables. The normal table has three entries, but they use only two of the
five frames. A frame that is configured but stands in no table never gets a header from the schedule.
So a frame list alone does not tell you the bus traffic.

##### Where it runs

`NeoTask_C2_Q1_10ms` calls the main function of LinSM and directly after it the one of LinIf. The
schedule therefore moves in steps of 10 ms on core 2. The interrupt list of the operating system has no
entry for LIN frames. LinIf asks the driver for the frame status in its main function instead.

##### Who changes the table

The linker map shows three callers of `LinSM_ScheduleRequest`:

1. **BswM.** When LinSM reports full communication, a rule runs an action list with four items. The
   first requests the normal table. The next one opens the PDU groups of the bus. The last two inform
   monitoring and diagnostics.
2. **The diagnostic software, request side.** After it has handed a request to the transport layer, it
   asks for the master-request table.
3. **The diagnostic software, response side.** Once the request has been sent, a 5 ms process on core 5
   counts 20 calls. Then it asks for the slave-response table.

The standard describes another way:

| Question | The standard says | This package does |
|---|---|---|
| Who asks for the diagnostic tables? | LinTp informs BswM through `BswM_LinTp_RequestMode`, and BswM can change the table | The diagnostic software calls LinSM itself |
| Is the LinTp call there? | Yes, for request, response and return | Yes, it is enabled for the channel. BswM has zero LinTp request channels, so no rule reacts |
| When does the response table start? | LinTp asks for it when the request is complete | After a fixed wait of about 100 ms |

The fixed wait gives the slave time to prepare its answer, and it gives the normal table time to run in
between. The price is a longer diagnostic answer time.

##### When the change takes effect

`LinIf_ScheduleRequest` only stores the wanted table and sets a pending mark. A second request
overwrites the first one. LinSM has a queue option for requests, and it is switched off here. The main
function of LinIf then decides:

| Table that is running | A stored request takes effect |
|---|---|
| Empty table | At once |
| Continuous table | When the running entry is over |
| One-time table | After its last entry. A new table that begins with a master request, or the empty table, waits only for the running entry |

The option to switch as soon as the frame itself is finished
(`LinIfScheduleChangeNextTimeBase`) is off. The whole entry delay must pass first.

If a one-time table ends and no request is stored, `LinIf_ScheduleTableProc.c` goes back to the
continuous table. LinIf remembered this table and the position where it was interrupted. The normal
table is configured to continue at that position, not from the top. LinIf then reports the change to
LinSM, although nobody requested it.

LinSM watches each request with a timer of 100 main function calls, so one second.

##### Reading a problem

If a LIN signal does not arrive, ask in this order: Is the frame in the running table? Is the normal
table running? Is a one-time table in the way? Only then look at the driver.

#### 3. Worked Example

Trace one diagnostic request. Request and response each fit in one frame. The entry times are invented.
The 10 ms step, the 100 ms wait and the switching rules come from the package. The normal table has
three entries of 20, 20 and 30 ms and starts at 0 ms. All tasks run on time.

| Time | Event |
|---|---|
| 24 ms | Diagnostics hands over a request and asks for the master-request table |
| 40 ms | Entry 2 of the normal table is over. The request table starts, its one entry lasts 20 ms |
| 50 ms | The status check reports the frame as sent. The 5 ms counter starts |
| 60 ms | The request table ends. Nothing is pending, so the normal table continues with entry 3 |
| 90 ms | Entry 1 starts |
| 110 ms | Entry 2 starts |
| 130 ms | Entry 3 starts |
| 150 ms | 20 calls of 5 ms are over. The slave-response table is requested |
| 160 ms | Entry 3 is over. The response header goes out |
| 170 ms | The status check finds the response and passes it up |
| 180 ms | The normal table continues with entry 1 |

The answer arrives $170 - 24 = 146$ ms after the request. The wait costs 100 ms of that. The wait for
entry ends costs $16 + 10 = 26$ ms. The two frames together cost only 20 ms.

Now change one thing. If the normal table started again from the top each time, entry 3 would lose its
turn at 60 ms. With frequent diagnostics it would be delayed again and again. This is what the
"continue" setting avoids.

#### 4. Elsewhere

Many ECUs let the transport layer lead. LinTp reports its mode, BswM has one rule per mode, and each
rule requests the matching table. The response table then starts as soon as the request is out. That is
faster and keeps the sequence in the configuration, but the slave must be ready to say "not yet".

A small body ECU may have only one table that always contains a request and a response entry. No switch
is needed, but the two entries use bus time even when nobody runs diagnostics.

**Related**
- [02 · FlexRay stack](02_flexray_stack.md)
- [LIN stack in general](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/10_lin_stack.md)
- [BSW mode manager](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)
- [Package page: NeoLinStack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
