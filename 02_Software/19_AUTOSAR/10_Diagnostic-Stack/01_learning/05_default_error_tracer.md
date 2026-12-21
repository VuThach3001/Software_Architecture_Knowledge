---
id: ar-diagnostic-stack-n-05-default-error-tracer
title: Default error tracer
kind: concept
packages: [NeoDSMBas, NeoESM, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DefaultErrorTracer, section: "7.1, 7.2, 7.3, 7.6, 8.1.3.2, 8.1.3.3, 8.1.3.4, 8.1.3.5, 8.1.5" }
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "8.3.3.27" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det/Det.c" }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det/Det_ErrorSaver.c" }
    - { package: configuration_output, path: "_neoout/Det_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Det_Externals.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Startup.c" }
    - { package: NeoConf, path: "NeoConf/NeoESM/EcuM/EcuM_Callout_Stubs.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_dem.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_dem_types.h" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/dem.h" }
status: draft
---

# Cornell Notes

## Topic: Default error tracer

### Cue Column
- Which four numbers identify a Det report?
- Which report may stop the ECU, and which ones must return?
- Why can the hook count 50 errors while the buffer shows only two?
- Which reports leave no trace at all in the reference package?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  M["BSW module or component"] -->|"development error"| E["Det_ReportError"]
  M -->|"runtime error"| R["Det_ReportRuntimeError"]
  M -->|"transient fault"| T["Det_ReportTransientFault"]
  E --> H["Error hooks"]
  R --> C1["Runtime error callouts"]
  T --> C2["Transient fault callouts"]
  H --> O["Own extras, such as a buffer"]
  O --> S["Stop execution"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class M app
  class E,R,T,H,C1,C2,O,S svc
```
*Three doors into Det as the standard describes them. Only the first one ends in a stop.*

The **Default Error Tracer** (Det) is the common address for reports about wrong use of the basic
software. It does not find errors. Each module checks its own inputs and calls Det when something is
wrong. The note on [development and production errors](../../05_BSW-General/01_learning/06_development_and_production_errors.md)
explains which error type belongs where. This note explains how to read what Det has recorded.

##### Four numbers

All three functions take the same four parameters:

| Parameter | Question | Example |
|---|---|---|
| `ModuleId` | Which module complains? | 54 is Dem |
| `InstanceId` | Which copy of the module? | 0 for a module with one instance |
| `ApiId` | Which of its functions was running? | The service id from the specification of the module |
| `ErrorId` (`FaultId` for transient faults) | What was wrong? | The error code of the module |

There is no text, no time and no address of the caller. You need the specification or the header of the
reporting module to translate the numbers.

##### Three reactions

| Function | Return | Called code |
|---|---|---|
| `Det_ReportError` | Shall not return, execution stops (7.3, 8.1.3.2) | Error hooks |
| `Det_ReportRuntimeError` | Always `E_OK` (8.1.3.4) | Runtime error callouts |
| `Det_ReportTransientFault` | The result of the callouts, or `E_OK` without a callout (8.1.3.5) | Transient fault callouts |

A **hook** or **callout** is a function of the project that Det calls with the same four numbers (7.2,
8.1.5). Before `Det_Init`, all report functions must return without any action (7.3). A report that comes
too early is therefore lost. This is why Det should be initialized very early.

#### 2. In the Reference Package

Det is a real and small module in `NeoDSMBas/Det/Det.c`. `Det_Init` is the first initialization call of
the startup core in `EcuM_AL_DriverInitOne`. One Dem function still runs earlier: `Dem_PreInit` is called
while EcuM selects its configuration. The Det configuration has these effects:

| Setting | Value | Effect |
|---|---|---|
| Error hooks | 1, `Det_ErrorSaver` | Counts all reports and keeps the first and the last one |
| Runtime error callouts | 0 | A runtime error calls nothing |
| Transient fault callouts | 0 | The function always returns `E_OK` |
| Error buffer | 10 entries | Keeps the first ten different reports. When it is full, a new kind is not stored and nothing is overwritten. |
| Function to read the buffer | off | The software cannot read its own entries. You need a debugger. |
| Filter for duplicates | on | A known set of four numbers is not stored again |
| Forwarding to the log and trace module | off | No message leaves the ECU |

##### The code does not stop

`Det_ReportError` returns `E_OK` after the hook and the buffer. The standard wants a stop at this point.
So the calling module continues with its own error path, and a wrong call can stay unnoticed until
somebody looks at the buffer.

##### Two of the three doors lead nowhere

The buffer is filled only in `Det_ReportError`. The other two functions only call their callouts, and
there are none. With forwarding off, a runtime error or a transient fault leaves **no trace** in this
configuration.

The effect is small so far, because the software rarely uses these functions. A text search over the C
files of the package folders, without comments, finds `Det_ReportError` with a bracket 1,451 times in 238
files. `Det_ReportRuntimeError` has 6 matches and `Det_ReportTransientFault` has 2, and each number
includes the definition in Det. Generated files in `_neoout` add 10 matches for runtime errors.

##### Small details that matter in a debug session

- `Det_Init` clears the buffer, but not the counter and the first and last report in the hook.
- `Det_Start` sets the buffer index back to 0. No C file of the packages or of the generated code calls it.
- The search for duplicates runs outside the protected section. An interrupt with the same error at the
  wrong moment can still create a second entry.
- For event reports, the Dem adapter passes 0 as `ApiId`. In its header, 0 is the id of the version
  query. The specification gives `Dem_SetEventStatus` the id `04` (SWS Dem 8.3.3.27). So the third number
  can mislead you.

#### 3. Worked Example

A test bench is stopped in the debugger near the end of a shutdown. The RAM shows training values:

| Place | Module | Instance | Api | Error |
|---|---|---|---|---|
| Buffer 0 | 54 | 0 | 0 | `10` hex |
| Buffer 1 | 54 | 0 | 0 | `20` hex |
| Hook, counter | 50 | | | |

Read it step by step:

1. Module 54 is Dem. Look up the error codes in its header: `10` hex is `DEM_E_PARAM_CONFIG` and `20`
   hex is `DEM_E_UNINIT`.
2. `ApiId` 0 comes from the adapter, so it does not name the called function. Search for the error codes
   in `neodsm2autosar_dem.c`.
3. Entry 0: the buffer for early event reports overflowed during startup. The adapter reports this only
   once per start, at report number 31.
4. Entry 1: `Dem_SetEventStatus` was called before `Dem_PreInit` or after `Dem_Shutdown`. The first case
   cannot appear here, because Det was not initialized yet and dropped such reports. So the calls came
   after `Dem_Shutdown`.
5. The hook counted 50 reports. One of them was the overflow, so 50 − 1 = **49** calls came too late.
   The filter stored this kind only once. The buffer is not full, so no other kind of report was lost.

The next step is a breakpoint in `Det_ErrorSaver`. The call stack then shows who still calls after the shutdown.

#### 4. Elsewhere

The C macro `assert()` also checks for programming mistakes. It prints the file and line and then aborts
the program. Linux has `WARN_ON_ONCE()`, which prints a call stack only the first time and lets the
kernel continue. That is close to the duplicate filter here, but the call stack makes the cause much
easier to find.

**Related**
- [01 · Diagnostic stack overview](01_diagnostic_stack_overview.md)
- [03 · DEM](03_dem.md)
- [Development and production errors](../../05_BSW-General/01_learning/06_development_and_production_errors.md)
- [Startup and shutdown sequence](../../07_Mode-Management/01_learning/04_startup_and_shutdown_sequence.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
