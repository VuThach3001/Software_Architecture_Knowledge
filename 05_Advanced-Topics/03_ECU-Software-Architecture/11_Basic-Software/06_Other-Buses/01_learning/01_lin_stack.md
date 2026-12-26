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
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: LIN stack

### Cue Column
- What does the LIN configuration contain, and what does a frame list not tell you?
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

##### What the configuration contains

The generated file `_neoout/LinIf_PBcfg.c` holds channels, frames and tables. The numbers in this table are
**invented**:

| Item | Count (invented) |
|---|---|
| Channels, transceivers | 2 and 2, the ECU is master on both |
| Application frames of channel 1 | 6: two sent, four received |
| Schedule tables of channel 1 | 5: empty, normal, reduced, master request, slave response |
| Entries in the normal table | 4 |

Always compare the frames with the tables. In this example, the four entries of the normal table can serve at most four of
the six frames. A frame that stands in no running table never gets a header from the schedule.
A frame list alone does not tell you the bus traffic.

##### Where it runs

A periodic task calls the main function of LinSM and directly after it the one of LinIf. The schedule
therefore moves in steps of the period of this task. LinIf does not wait for an interrupt. It asks the driver for the
frame status in its main function.

To find the task, search the generated task bodies in the folder `rtegen` for `LinIf_MainFunction`. The name of the file is the
name of the task. By the naming rule `NeoTask_<Core>_<Partition>_<Period>` it also tells you the core and the period.

##### Who changes the table

Three places call `LinSM_ScheduleRequest`:

1. **BswM.** When LinSM reports full communication, a rule runs an action list. It
   requests the normal table, opens the PDU groups of the bus and informs other modules.
2. **The diagnostic software, request side.** After it has handed a request to the transport layer, it
   asks for the master-request table.
3. **The diagnostic software, response side.** Once the request has been sent, a periodic process
   counts a fixed number of its calls. Then it asks for the slave-response table.

The standard describes another way:

| Question | The standard says | This package does |
|---|---|---|
| Who asks for the diagnostic tables? | LinTp informs BswM through `BswM_LinTp_RequestMode`, and BswM can change the table | The diagnostic software calls LinSM itself |
| Is the LinTp call there? | Yes, for request, response and return | It is an option of each channel. BswM reacts only if it has a request port and a rule for it |
| When does the response table start? | LinTp asks for it when the request is complete | After a fixed wait |

The fixed wait gives the slave time to prepare its answer, and it gives the normal table time to run in
between. The price is a longer diagnostic answer time.

##### When the change takes effect

`LinIf_ScheduleRequest` only stores the wanted table and sets a pending mark. A second request
overwrites the first one, unless the project uses the queue option of LinSM. The main
function of LinIf then decides:

| Table that is running | A stored request takes effect |
|---|---|
| Empty table | At once |
| Continuous table | When the running entry is over |
| One-time table | After its last entry. A new table that begins with a master request, or the empty table, waits only for the running entry |

The option `LinIfScheduleChangeNextTimeBase` allows a switch as soon as the frame itself is finished.
Without it, the whole entry delay must pass first. The example below assumes this.

If a one-time table ends and no request is stored, `LinIf_ScheduleTableProc.c` goes back to the
continuous table. LinIf remembered this table and the position where it was interrupted. A
setting of each table decides: continue at that position, or start again from the top. LinIf then reports the change to
LinSM, although nobody requested it.

LinSM watches each request with a timer. It counts main function calls, so its unit is the period of the task.

##### Reading a problem

If a LIN signal does not arrive, ask in this order: Is the frame in the running table? Is the normal
table running? Is a one-time table in the way? Only then look at the driver.

#### 3. Worked Example

Trace one diagnostic request. Request and response each fit in one frame. The switching rules come from the package.
All times are **invented**: the main functions run every 5 ms, a frame needs about 7 ms on the bus, and the wait of 120 ms is
counted by a 10 ms process (12 calls). The normal table has four entries of 20, 20, 30 and 20 ms, continues after an interruption,
and starts at 0 ms. All tasks run on time.

| Time | Event |
|---|---|
| 24 ms | Diagnostics hands over a request and asks for the master-request table |
| 40 ms | Entry 2 of the normal table is over. The request table starts, its one entry lasts 20 ms |
| 50 ms | The status check reports the frame as sent. The counter starts |
| 60 ms | The request table ends. Nothing is pending, so the normal table continues with entry 3 |
| 90 ms | Entry 4 starts |
| 110 ms | Entry 1 starts |
| 130 ms | Entry 2 starts |
| 150 ms | Entry 3 starts |
| 170 ms | 12 calls of 10 ms are over. The slave-response table is requested |
| 180 ms | Entry 3 is over. The response header goes out |
| 190 ms | The status check finds the response and passes it up |
| 200 ms | The normal table continues with entry 4 |

The answer arrives $190 - 24 = 166$ ms after the request. The wait costs 120 ms of that. The wait for
entry ends costs $16 + 10 = 26$ ms. The two frames together cost only 20 ms.

Now change one thing. If the normal table started again from the top each time, entry 3 would lose its
turn at 60 ms. With frequent diagnostics it would be delayed again and again. The
"continue" setting avoids this.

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
