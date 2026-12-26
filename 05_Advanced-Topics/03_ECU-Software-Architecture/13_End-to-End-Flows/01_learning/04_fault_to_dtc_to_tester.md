---
id: ecu-end-to-end-flows-n-04-fault-to-dtc-to-tester
title: Fault to DTC to tester
kind: flow
packages: [NeoDSMBas, NeoDSMApl, NeoComDia, Mem, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3.5, 7.7.1.2, 7.7.3, 7.7.7.1" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_report.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_switch.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_scan_order.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_env.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf/neodemdcmif.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDTC" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_EnvRam.c" }
    - { package: NeoConf, path: "NeoConf/NeoDSMApl" }
    - { package: configuration_output, path: "_neoout/neodfc_auto_conf.c" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
    - { package: configuration_output, path: "_neoout/neodfes_dtc_man_auto_neoparvar.xml" }
    - { package: configuration_output, path: "_neoout/neodsm_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Fault to DTC to tester

### Cue Column
- Which part of the way runs inside the call of the monitor, and which part waits for other tasks?
- Where is the trouble code connected to the fault check?
- Three packages take part before Dcm can answer. Which one knows the standard Dem names?
- The tester shows no code. Which stage do you check first?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  V["Measured value"] --> R["Good or bad"]
  R --> D["Verdict<br/>after debouncing"]
  D --> E["Entry in the<br/>fault memory"]
  E --> F["Stored values<br/>freeze frame"]
  E --> C["Trouble code<br/>and status byte"]
  C --> T["Tester"]
  F --> T
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class V,R app
  class D,E,F,C svc
  class T oth
```
*A voltage becomes a yes or no, then an entry, then a code that a mechanic can read.*

AUTOSAR splits the way of a fault into the
**monitor**, which decides good or bad (SWS DiagnosticEventManager 7.3.5), the **event memory** and the diagnostic service. The trouble code
(DTC) is not known to the monitor. It is added later, from the data of the project.

The parts are explained in [fault management](../../11_Basic-Software/09_Fault-Management/README.md) and
[system diagnosis](../../12_Application-Software/08_System-Diagnosis/README.md).

#### 2. In the Reference Package

##### At build time: from a description to a code

| # | File or stage | What it holds |
|---|---|---|
| 1 | `..._confdata.xml` of the component | Name of the check, debounce method |
| 2 | `NeoConf/NeoDSMApl` | Decisions of the project, list of stored values |
| 3 | Generator of the fault management | Joins all files |
| 4 | `neodfc_auto_conf.c`, `neoddrc_auto_conf.c` | Tables for the C code |
| 5 | `neodfes_dtc_man_auto_neoparvar.xml` | One **parameter** for the code of each check |
| 6 | `neodsm_report.txt` | The final result, readable for people |

Step 5 is the important one. The code is **data**, not C code. Nobody finds it by a search in the C files of the
component.

##### At run time: from a voltage to an answer

```mermaid
sequenceDiagram
  participant M as Monitor task
  participant B as NeoDSMBas
  participant F as Freeze-frame process
  participant O as Order process
  participant G as NeoDemDcmIf
  participant D as Dcm
  participant T as Tester
  M->>B: report bad, once per run
  B->>B: debounce, set verdict
  B->>B: place an order in the fault memory
  F->>B: capture the stored values
  O->>B: work off the order, new entry state
  T->>D: read trouble codes
  D->>G: set the filter
  D->>G: next code?
  G->>B: read states and entries
  G-->>D: code and status, or "pending"
  D-->>T: response
```
*The verdict falls in the task of the monitor. The memory follows in two cyclic processes. Much later, the tester asks.*

| # | Package and component | Where it runs | What the fault looks like here | What starts the next step |
|---|---|---|---|---|
| 1 | Monitor in the component | Its own task | Voltage, then good or bad | The report call |
| 2 | `NeoDSMBas/NeoDDRC` | Same call | Debounce counter or time | Limit reached |
| 3 | `NeoDSMBas/NeoDFC` | Same call | Verdict in the state of the check | Same call |
| 4 | `NeoDSMBas/NeoDFES` | Same call | **Order**: "this check has failed" | Two cyclic processes |
| 5 | `NeoDFES`, data process | A cyclic task | Stored values next to the entry | – |
| 6 | `NeoDFES`, order process | A slower cyclic task | Entry with a state, for example *pending* | – |
| 7 | `Mem/neo_EepAdaptDGS` | After-run and shutdown | Bytes in the emulated EEPROM | Next start |
| 8 | `NeoComDia/DcmDspUDS_RDTC` | Cyclic task of Dcm | Request with a filter | Call of `Dem_SetDTCFilter` |
| 9 | `NeoDSMApl/NeoDemDcmIf`, filter | Behind the call of step 8 | Checks or entries that match the filter | Next question of Dcm |
| 10 | `NeoDSMApl/NeoDemDcmIf`, read functions | Called by step 8 | Code and status byte | Return |
| 11 | Dcm core, PduR, CanTp | Cyclic tasks of Dcm and CanTp | Bytes of the response | [Note 10](10_diagnostic_request_to_response.md) |

##### Hand-over 1: the report call

One call does three jobs: debounce, set the verdict, place the order. When it returns, the monitor knows the verdict and
can switch to a substitute value in the same run. The memory entry is not finished yet.

##### Hand-over 2: the order

The fault memory has much work: find a place, copy values, update the state. The report only leaves an order for this. Two
cyclic processes pick it up later. This keeps the report call short.

##### Hand-over 3: the reading interface

Dcm expects the functions of the AUTOSAR Dem, for example `Dem_SetDTCFilter` and `Dem_GetNextFilteredDTC`. The fault
memory here is not a standard Dem. `NeoDemDcmIf` joins the two: it offers the standard names and reads the states in
`NeoDFC` and the entries in `NeoDFES`.

The search for matching codes can be long. So the standard allows the read functions to answer `DEM_PENDING`. Dcm then asks again in its next round, and
one request can need several rounds.

##### AUTOSAR reporters

A standard module reports with `Dem_SetEventStatus`. The adapter `NeoDSMBas/NeoDSM2AUTOSAR` translates this
call. From the verdict on, both kinds of faults take the same way.

##### Where would I look?

| Symptom | First place |
|---|---|
| Value is bad, but the verdict stays good | Is the report called? Is the debouncing finished? |
| Verdict failed, no entry | Orders and the two processes, steps 4 to 6 |
| Entry exists, tester shows nothing | Filter of the request, then `NeoDemDcmIf` |
| Answer comes very late | How many rounds does the request need? See [note 10](10_diagnostic_request_to_response.md) |
| Wrong code | Code parameter of the check (step 5 of the build), not the C code |
| Wrong stored values | List of stored values in `NeoConf/NeoDSMApl`, and the moment of step 5 |
| Entry gone after a restart | Step 7 and [note 09](09_shutdown_and_after_run.md) |

The rules that decide *whether* a check may run, and what a fault stops, are part of the function. They are left out here.

#### 3. Worked Example

All names and numbers are **invented**. The periods are those of the training project in
[fault management](../../11_Basic-Software/09_Fault-Management/README.md), so the times agree with the notes there:

| Process | Period |
|---|---|
| Monitor of our check | 10 ms |
| Freeze-frame process, step 5 | 20 ms |
| Order process, step 6 | 100 ms, with 5 of the 10 entries per call |

The check `TankT_High` watches the voltage of a temperature sensor in a water tank. The limit is 4.80 V, and the debounce time is 50 ms. The code is
written as `EX-01`, a placeholder for a number with three bytes.

The wire breaks. The voltage rises from 2.40 V to 4.92 V.

| Time | Step | What you can see |
|---|---|---|
| 0 ms | 1, 2 | First bad result. Debouncing starts |
| 10 to 40 ms | 1, 2 | Still bad, no verdict |
| 50 ms | 1 to 4 | Verdict "failed", order placed. The component uses 90 °C as a substitute |
| by 70 ms | 5 | 4.92 V stored with the entry |
| by 250 ms | 6 | Entry is *pending* |
| Next workshop visit | 8 to 11 | Tester shows `EX-01` and 4.92 V |

The two "by" times come from the periods. The freeze-frame process runs every 20 ms, so 50 + 20 = 70 ms is the latest time. The order process
needs 10 ÷ 5 = 2 calls for one round through the memory. This is 2 × 100 = 200 ms, so the latest time is 50 + 200 = 250 ms.

**The status byte.** The tester also gets one byte with eight flags for each code (SWS DiagnosticEventManager 7.7.1.2). The standard
gives these flags a fixed place. After this first failure we expect:

| Bit | Meaning | Value |
|---|---|---|
| 0 | Test failed now | 1 |
| 1 | Failed in this operation cycle | 1 |
| 2 | Pending | 1 |
| 3 | Confirmed | 0 |
| 5 | Failed since the last clear | 1 |

The other bits are 0 in this example. The byte is 1 + 2 + 4 + 32 = 39 = `27` in hex: the fault is present now, but not confirmed
yet. An ECU need not support all bits. The response also tells which ones it supports.

**One value, two answers.** The live temperature shows 90 °C, because the component uses the substitute. The stored value
shows 4.92 V. Only the second one leads to the broken wire.

#### 4. Elsewhere

In a pure AUTOSAR stack the component calls `Dem_SetEventStatus` through the RTE. One module, the Dem, then holds debouncing, memory,
stored values and codes. The way is shorter, and Dcm needs no adapter. The adapters here let old and new code use one memory.

**Related**
- [10 · Diagnostic request to response](10_diagnostic_request_to_response.md)
- [09 · Shutdown and after run](09_shutdown_and_after_run.md)
- [07 · Calibration parameter to A2L and hex](07_calibration_parameter_to_a2l_and_hex.md): the way of the code parameter
- [Diagnostic communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
