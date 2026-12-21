---
id: ar-diagnostic-stack-n-03-dem
title: DEM
kind: concept
packages: [NeoDSMBas, NeoDSMApl, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.1, 7.6, 7.7.1.2, 7.7.1.3, 7.7.2.1, 7.7.2.4, 7.7.3, 7.7.3.1, 7.7.3.2, 7.7.3.3, 7.7.4, 7.7.6, 7.7.7.1, 7.7.8, 7.8" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_dem.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_ar42.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_report.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_decouple_inlfct.h" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDem_Deb/neodem_deb_ddrc_arcounter.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf/neodemdcmif_conf.c" }
    - { package: NeoConf, path: "NeoConf/NeoESM/EcuM/EcuM_Callout_Stubs.c" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
    - { package: configuration_output, path: "_neoout/neodsm2autosar_dem_intevtid.h" }
    - { package: configuration_output, path: "_neogen/neobuild/filegroup/includes/data/neodfes_dat.h" }
    - { package: configuration_output, path: "_neogen/neobuild/filegroup/includes/data/neodsm2autosar_dat.h" }
status: draft
---

# Cornell Notes

## Topic: DEM

### Cue Column
- What are the eight bits of the UDS status byte?
- When does a bad sample become a failed event?
- What is the difference between an enable condition and a storage condition?
- Why does `E_OK` from `Dem_SetEventStatus` prove little in the reference package?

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
- When the memory is full, **displacement** may remove a less important entry (7.7.2.4).
- **Aging** removes an entry after enough cycles without the fault (7.7.8).

#### 2. In the Reference Package

The functions with Dem names are in `NeoDSMBas/NeoDSM2AUTOSAR`. They translate each call for the native
fault manager. Its basic unit is the **fault check**, and each AUTOSAR event becomes one fault check. The
low 12 bits of the 16-bit event id are the number of the fault check. The high 4 bits only tell the eight
native debounce methods apart (0 to 7). All other checks have the value 8. The numbers are sorted by
method, so the adapter finds the method from the number range.

| Debounce method of the 1,834 fault checks | Number |
|---|---|
| Native pre-debouncing | 1,199 |
| No pre-debouncing, or handled in other native ways | 467 |
| AUTOSAR time based | 45 |
| AUTOSAR counter | 10 |
| AUTOSAR monitor internal | 113 |

The last three rows add up to the 168 events of the AUTOSAR configuration.

##### Standard and package compared

| Topic | R19-11 | Reference package |
|---|---|---|
| Full initialization | `Dem_Init` after the NvM data is restored | `Dem_Init` is empty. The fault manager has its own start processes. |
| Early reports | A queue holds them until `Dem_Init` (7.8) | A buffer with 30 places, replayed when the fault manager is ready |
| Status processing | Monitor status at once in the call, UDS status later (7.7.1.2) | One report call updates check state, memory entry and inhibition. Freeze-frame data follows in a cyclic task. The UDS byte is computed when someone reads it. |
| Enable conditions | `Dem_SetEnableCondition` | Not compiled in. The native check has its own disable masks. |
| Storage conditions | `Dem_SetStorageCondition` | Present, but always returns `E_NOT_OK` |
| Operation cycles | Set through the Dem API | API not compiled in. The fault manager controls the cycle. |
| Event memory size | Configured | 20 entries. When they are all used, only a more important fault gets a place. |

Follow a report through the code. `neodsm2autosar_dem.c` splits the event id and checks the disable masks.
A failed event without Dem debouncing goes straight to the native report in
`NeoDSMBas/NeoDFC/neodfc_report.c`. This function calculates the new state, updates the event memory and then
updates the function permissions, all in the same call.

##### Return values need care

`Dem_SetEventStatus` can return `E_OK` although the report is lost:

| Case | What happens | Who is told |
|---|---|---|
| Before `Dem_PreInit` | The report is dropped. | Nobody, because Det is not initialized yet |
| Early buffer full | Report 31 and all later ones are dropped. | Det, once |
| Replay of the early buffer | The fault manager can still reject a report. | Nobody. The caller got `E_OK` long ago. |
| Reports of the same check collide | The native report tries again a few times, then gives up. | Only an internal monitor |
| After `Dem_Shutdown` | The report is dropped. | Det, each time |

`E_OK` also does not promise a memory entry, for example when the memory is full of more important
faults.

The caller gets `E_NOT_OK`, without a Det report, in three other cases: the check is disabled, the event
number is invalid, or a *pre-failed* or *pre-passed* report comes for an event without Dem debouncing.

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
