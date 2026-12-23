---
id: ar-diagnostic-stack-n-03-dem
title: DEM
kind: concept
packages: [NeoDSMBas, NeoDSMApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.1, 7.6, 7.7.1.2, 7.7.1.3, 7.7.2.1, 7.7.2.4, 7.7.3, 7.7.3.1, 7.7.3.2, 7.7.3.3, 7.7.4, 7.7.6, 7.7.7.1, 7.7.8, 7.8, 8.3.3.27" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_dem.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_ar42.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_report.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_decouple_inlfct.h" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDem_Deb/neodem_deb_ddrc_arcounter.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf/neodemdcmif_conf.c" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
    - { package: configuration_output, path: "_neoout/neodsm2autosar_dem_intevtid.h" }
status: draft
---

# Cornell Notes

## Topic: DEM

### Cue Column
- What are the eight bits of the UDS status byte?
- When does a bad sample become a failed event?
- What is the difference between an enable condition and a storage condition?
- What does `E_OK` from `Dem_SetEventStatus` promise, and what not?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  R["Report · failed, passed, pre-failed, pre-passed"] --> C{"Enable conditions met?"}
  C -->|"no"| X["Report is ignored"]
  C -->|"yes"| D["Debounce · filter the samples"]
  D -->|"verdict"| S["Status byte · 8 bits"]
  S --> G{"Storage conditions met?"}
  G -->|"yes"| M["Event memory entry"]
  M --> F["Freeze frame and extended data"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef stop fill:#e0e0e0,color:#222222
  class R,C,D,S,G,M,F svc
  class X stop
```
*A report must pass several gates before it leaves a trace that a tester can read.*

The **Diagnostic Event Manager** (Dem) collects the results of all monitors. It filters them, keeps a
status for each event and stores the important faults in the **event memory**.

##### Debouncing

One bad sample can be noise. The standard offers three ways to filter (7.7.3):

| Method | How an event becomes failed |
|---|---|
| Counter based | Each pre-failed report adds a step, each pre-passed report subtracts one. The event fails at the upper threshold. |
| Time based | A pre-failed report starts a timer. The event fails when the time is over. |
| Monitor internal | The monitor filters by itself and reports only passed or failed. |

The **fault detection counter** (FDC) shows the progress on a common scale. It runs from −128, passed,
to +127, failed (7.7.3.1).

##### The status byte

Every event has a status byte with the bits of ISO 14229 (7.7.1.3):

| Bit | Name | It is 1 when |
|---|---|---|
| 0 | testFailed | the latest verdict is failed |
| 1 | testFailedThisOperationCycle | the test failed at least once in this cycle |
| 2 | pendingDTC | the test failed in this or the last completed cycle |
| 3 | confirmedDTC | the fault is confirmed |
| 4 | testNotCompletedSinceLastClear | there is no verdict since the last clear |
| 5 | testFailedSinceLastClear | the test failed at least once since the last clear |
| 6 | testNotCompletedThisOperationCycle | there is no verdict in this cycle |
| 7 | warningIndicatorRequested | a warning lamp is requested |

An **operation cycle** is a period such as one ignition cycle or one driving cycle (7.6). Many bits
refer to it. A fault is **confirmed** after a configured number of failed cycles (7.7.4). After a clear
the byte is `50` hex: only bits 4 and 6 are set.

##### Conditions and memory

- An **enable condition** decides whether a report counts at all. Example: ignore sensor faults while
  the battery voltage is too low.
- A **storage condition** decides whether an event may be stored in the event memory (7.7.6).
- A **freeze frame** is a snapshot of signals at the time of the fault (7.7.7.1).
- When the memory is full, **displacement** may remove a less important entry. A project selects the strategy. The
  full one compares the priority first, then prefers passive entries, and then takes the oldest one (7.7.2.4).
- **Aging** removes an entry after enough cycles without the fault (7.7.8).

#### 2. In the Reference Package

The functions with Dem names are in `NeoDSMBas/NeoDSM2AUTOSAR`. They translate each call for the native
fault manager. Its basic unit is the **fault check**, and each AUTOSAR event becomes one fault check. The
low 12 bits of the 16-bit event id are the number of the fault check. The high 4 bits only tell the eight
native debounce methods apart (0 to 7). All other checks have the value 8. The numbers are sorted by
method, so the adapter finds the method from the number range.

| Debounce method behind a check | Who filters the samples |
|---|---|
| One of the native methods | The native debouncing in `NeoDSMBas/NeoDDRC` |
| AUTOSAR counter or time based | An extra part, `NeoDSMBas/NeoDem_Deb` |
| Monitor internal, or none | The monitor itself. It reports a finished verdict. |

The events of the AUTOSAR configuration use the methods of the standard. The checks from the native format
use the native ones.

##### Standard and package compared

| Topic | R19-11 | Reference package |
|---|---|---|
| Full initialization | `Dem_Init` after the NvM data is restored | The fault manager has its own start processes. |
| Early reports | A queue holds them until `Dem_Init` (7.8) | The adapter keeps them and hands them over when the fault manager is ready. |
| Status processing | Monitor status at once in the call, UDS status later (7.7.1.2) | One report call updates check state, memory entry and inhibition. Freeze-frame data follows in a cyclic task. The UDS byte is computed when someone reads it. |
| Functions that Dcm reads from | Part of the Dem | Same names, but in another package: `NeoDSMApl/NeoDemDcmIf` |

Follow a report through the code. `neodsm2autosar_dem.c` splits the event id and finds the
debounce method. A failed event without Dem debouncing goes straight to the native report in
`NeoDSMBas/NeoDFC/neodfc_report.c`. This function calculates the new state, updates the event memory and then
updates the function permissions, all in the same call.

##### What the return value says

This part is general and holds for every Dem.

`Dem_SetEventStatus` returns `E_OK` when the status was set, and `E_NOT_OK` when the report failed or was not
accepted (8.3.3.27). The answer is about the *report*, not about the *fault*:

| After `E_OK`, is it certain that | Answer | What decides it |
|---|---|---|
| the event is failed? | No | A *pre-failed* report is only one sample. Debouncing gives the verdict. |
| there is an entry in the event memory? | No | Storage conditions and displacement decide later. |
| the fault is confirmed? | No | It may need failed results in several cycles. |

The specification allows a BSW module to ignore the return value. Three design rules follow for a monitor:

1. Report again in each cycle of the test, and not only once. The next report then brings the Dem up to date.
2. Start to report only when the start-up order allows it (7.8).
3. Never use the return value to decide whether a function may run. For this question there is the FiM,
   see [note 04](04_fim.md).

#### 3. Worked Example

An event uses the counter method with these training values: step up 2, step down 1, failed threshold 6,
passed threshold −6. The event was cleared before and starts at 0. The FDC is 127 · counter / 6, rounded.

| Report | Counter | FDC | Status byte |
|---|---|---|---|
| Start, after clear | 0 | 0 | `50` |
| pre-failed | 2 | 42 | `50` |
| pre-failed | 4 | 85 | `50` |
| pre-passed | 3 | 64 | `50` |
| pre-failed | 5 | 106 | `50` |
| pre-failed | 6 (7, limited) | 127 | `2F` |

The byte stays at `50` until the first verdict. Then seven bits change:

1. The event is failed, so bits 0, 1, 2 and 5 become 1.
2. In this example one failed cycle is enough, so bit 3 becomes 1.
3. There is now a verdict, so bits 4 and 6 become 0. No lamp is requested, so bit 7 stays 0.

The sum is 1 + 2 + 4 + 8 + 32 = 47, which is `2F` hex. If two failed cycles were needed, bit 3
would still be 0 and the byte would be `27`.

#### 4. Elsewhere

The native report of the package is itself an alternative to the Dem API. The monitor passes the fault
level and the debounce level as percentages, not only as pre-failed or failed. This gives finer steps,
but the code is then tied to one fault manager. In Adaptive AUTOSAR, Diagnostic Management receives
monitor results through a C++ interface and also supports counter and time based debouncing.

**Related**
- [01 · Diagnostic stack overview](01_diagnostic_stack_overview.md)
- [02 · DCM](02_dcm.md)
- [04 · FIM](04_fim.md)
- [NVRAM manager](../../09_Memory-Stack/01_learning/02_nvram_manager.md)
- [Reference package · Fault management](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
