---
id: ar-diagnostic-stack-n-01-diagnostic-stack-overview
title: Diagnostic stack overview
kind: flow
packages: [NeoComDia, NeoDSMBas, NeoDSMApl, NeoDiaBas, NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.2.1, 7.5.2.1, 7.5.2.5.2" }
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3, 7.4, 7.7.1, 7.7.1.3, 7.7.3.1, 7.11.4" }
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.1, 7.2.2.4" }
    - { release: R19-11, document: SWS_DefaultErrorTracer, section: "7.3" }
  code:
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_dem.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_fim.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_report.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/Det/Det.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf/neodemdcmif.c" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt" }
    - { package: configuration_output, path: "_neoout/Dem_EcucValuesPro.arxml" }
    - { package: configuration_output, path: "_neoout/neodsm2autosar_dem_intevtid.h" }
status: reviewed
---

# Cornell Notes

## Topic: Diagnostic stack overview

### Cue Column
- Which module talks to the tester, and which one remembers the fault?
- What is the difference between an event, a DTC and a FID?
- Which error does not belong in the event memory?
- Which two standard modules are only a thin front in the reference package?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  M["Monitor · tests a sensor or signal"] -->|"event status"| E["Dem · debounce, status, event memory"]
  E -->|"status changed"| F["FiM · permission per function"]
  F -->|"allowed or not"| A["Application function"]
  T["Tester"] <-->|"UDS or OBD service"| C["Dcm · sessions and services"]
  C <-->|"read and clear faults"| E
  B["BSW module"] -->|"wrong API use"| D["Det · error reports for developers"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  class M,A,T,B app
  class E,F,C,D svc
```
*One fault feeds three readers: the event memory, the functions that must react, and the tester. Det stands apart because it reports software mistakes.*

A vehicle must notice its own faults, react to them and explain them later in a workshop.
AUTOSAR Classic splits this job over four modules.

| Module | Question it answers | Who asks |
|---|---|---|
| Dcm, Diagnostic Communication Manager | What does the tester want, and is it allowed now? | The tester, over CAN, FlexRay or Ethernet |
| Dem, Diagnostic Event Manager | Which faults are present, and what was stored about them? | Monitors report, Dcm reads |
| FiM, Function Inhibition Manager | May this function run with the present faults? | Application functions |
| Det, Default Error Tracer | Which module was used wrongly? | The developer |

Three identifiers are easy to mix up:

- An **event** is the result of one diagnostic test, for example "pressure sensor, short to ground".
- A **DTC** (diagnostic trouble code) is the number that a tester shows. Several events can share one.
- A **FID** (function identifier) names a piece of functionality that a fault can switch off.

A **monitor** is the code that performs the test. It reports passed or failed. It can also report
*pre-passed* or *pre-failed*, which means "one more sample, not yet a verdict". The Dem then filters
the samples. This filtering is called **debouncing**. The standard asks monitors to report as soon as
a result is available (SWS Dem 7.7.1).

FiM does not measure anything. It turns the state of events into a permission for each FID, and the
function asks for this permission before it runs (SWS FiM 7.1).

Det is different. It receives reports about programming mistakes, such as a call before
initialization. A broken sensor belongs in Dem. A null pointer belongs in Det.

#### 2. In the Reference Package

The four module names all exist in the package. The code behind them is very different.
`NeoDSMBas` contains a fault manager of its own, and it does the work that the standard gives to Dem
and FiM.

| Module | What the code shows | Verdict |
|---|---|---|
| Dcm | Full session, dispatcher and service code in `NeoComDia`. The OBD requests are handed on to `NeoDiaBas`. | Real module, one part replaced |
| Dem | The Dem functions are in `neodsm2autosar_dem.c`. `Dem_SetEventStatus` forwards each report to the native fault manager, which does the work. | Adapter |
| FiM | The permission query is in `neodsm2autosar_fim.c`. The native fault manager calculates the permission behind it. | Adapter |
| Det | Complete small module in `NeoDSMBas/Det`, with a generated configuration and a hook from the project. | Real module |

An **adapter** offers the standard function names and translates each call to other code. New or
bought-in AUTOSAR modules can therefore report faults without knowing the native fault manager.

##### Two sources of fault checks

A fault check can come from two places. `_neoout/Dem_EcucValuesPro.arxml` holds the events of the AUTOSAR
configuration. The generated list in `_neoout/neodsm2autosar_dem_intevtid.h` holds **all** fault checks: those
events, and also the checks that the components describe in the package's own format. So the AUTOSAR file alone
does not tell you how many faults an ECU can detect.

The notes of this topic use one **invented** training project. All its numbers are chosen for easy calculation:

| Item | Training project (invented) |
|---|---|
| Fault checks in the generated list | 100 |
| Of these, events of the AUTOSAR configuration | 20 |
| Places in the event memory | 10 |
| Function identifiers (FIDs) | 40 |
| Period of the Dcm main function | 10 ms |
| Response times P2 and P2\* in the default session (note 02) | 50 ms and 5 s |

Here the AUTOSAR events are 20 % of all fault checks. Make this comparison in your own project before you
discuss a number.

##### Two doors to the same fault manager

| Task | Standard door | Native door |
|---|---|---|
| Report a fault | `Dem_SetEventStatus`, forwarded by the adapter | Report functions of `NeoDSMBas/NeoDFC` and its debouncing |
| Ask for permission | `FiM_GetFunctionPermission`, forwarded by the adapter | Permission functions of `NeoDSMBas/NeoDINH` |

Basic software modules normally use the standard door. Application functions that were written for the native fault
manager use the other one. To find all users of a fault, search for both names, and remember that
components can also reach the standard functions through RTE ports.

On the tester side, the picture turns around. `NeoDSMApl/NeoDemDcmIf/neodemdcmif.c` implements the standard
services that Dcm calls, such as `Dem_SetDTCFilter` and `Dem_ClearDTC`, on top of the native event
memory. Dcm does not notice the difference.

#### 3. Worked Example

![Four stages show three pre-failed reports, a counter that reaches its threshold, a stored entry with an inhibited function, and a tester that reads status 2F](assets/01_diagnostic_stack_overview-one-fault.svg)
*One fault from the first bad sample to the tester. The numbers are training values.*

A monitor of the training project runs every 10 ms. Its event uses a counter with step +2 and a failed threshold of 6.
The sensor breaks just before time 0.

1. At 0, 10 and 20 ms the monitor reports pre-failed. The counter goes 2, 4, 6.
2. At 20 ms the counter reaches the threshold. The event is now **failed**.
3. The fault manager makes an entry in the event memory. The FID of the dependent function loses its
   permission, and at its next query the function chooses a substitute value.
4. A tester sends `19 02 08`: "report all DTCs whose *confirmed* bit is set". Assume that one failed
   cycle is enough to confirm. For DTC `12 34 56` the answer is `59 02 FF 12 34 56 2F`.

Read the answer from the left: `59` is the request `19` plus `40` hex, `02` repeats the sub-function,
and `FF` says which status bits the ECU supports. Then come three bytes of DTC and one status byte.
The value `2F` is decoded in note 03. One DTC costs four bytes, so an answer with *n* DTCs has
3 + 4·*n* bytes.

#### 4. Elsewhere

Adaptive AUTOSAR combines the work of Dcm and Dem in one functional cluster, Diagnostic Management.
A small ECU without AUTOSAR often has a table of fault flags, a UDS library and `assert()`.
The three questions stay useful there too: who detects, who remembers, who reacts?

**Related**
- [02 · DCM](02_dcm.md)
- [03 · DEM](03_dem.md)
- [04 · FIM](04_fim.md)
- [05 · Default error tracer](05_default_error_tracer.md)
- [Development and production errors](../../05_BSW-General/01_learning/06_development_and_production_errors.md)
- [UDS and OBD](../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)
- [Reference package · Fault management](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
