---
id: ar-diagnostic-stack-n-05-default-error-tracer
title: Default error tracer
kind: concept
packages: [NeoDSMBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DefaultErrorTracer, section: "7.1, 7.2, 7.3, 7.6, 8.1.3.2, 8.1.3.3, 8.1.3.4, 8.1.3.5, 8.1.5" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det/Det.c" }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det/Det_ErrorSaver.c" }
    - { package: configuration_output, path: "_neoout/Det_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Det_Externals.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: Default error tracer

### Cue Column
- Which four numbers identify a Det report?
- Which report may stop the ECU, and which ones must return?
- Why can the hook count 50 errors while the buffer shows only two?
- What should a module do after it has reported a development error?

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

Det is a real and small module in `NeoDSMBas/Det/Det.c`. Its init call is the first one in the list of the
startup core, `EcuM_AL_DriverInitOne` in `_neoout/EcuM_Cfg_Startup.c`. The rest comes from three places:

| Place | Content |
|---|---|
| `NeoDSMBas/Det` | Fixed code and the templates for the generator |
| `_neoout/Det_Cfg.h`, `_neoout/Det_Externals.h` | Generated: buffer size, switches, list of the hooks and their declarations |
| `NeoConf/NeoDSMBas/Det/Det_ErrorSaver.c` | The hook, written by the project |

##### Two recorders for development errors

| Recorder | What it keeps |
|---|---|
| Hook `Det_ErrorSaver` | A counter of all reports, and the four numbers of the first and of the last one |
| Error buffer of Det | The first different reports, up to the configured size. A known set of four numbers is not stored again. When the buffer is full, nothing is overwritten. |

The two answer different questions. The counter tells how *often* something was wrong. The buffer tells how many
*kinds* of mistakes there are. `Det_Init` clears the buffer.

The buffer is an extra of this Det. The standard allows such extras after the hooks (7.3).

##### Choices of every project

A Det configuration also has places for callouts and a switch for the log and trace module. This note does
not list the choices of this product. In your own project, ask these questions in a review:

1. Is there a callout for runtime errors and one for transient faults? Without it, the report function has nothing
   of the project to call.
2. Who reads the records: a debugger, a service of the software, or a log on a PC?
3. What happens after `Det_ReportError`? The standard wants a stop (7.3). The project must decide how the ECU
   gets back to a safe state.

##### A rule for the reporting module

Write the check so that it is safe with and without a stop. After the report, leave the function with an error
value and do not use the wrong input:

```c
Std_ReturnType Demo_SetSpeed(uint16 speed)
{
    if (speed > DEMO_SPEED_MAX) {
        (void)Det_ReportError(DEMO_MODULE_ID, 0u, DEMO_SID_SETSPEED, DEMO_E_PARAM);
        return E_NOT_OK;
    }
    Demo_Speed = speed;
    return E_OK;
}
```

##### How often the functions are used

A text search over the C files of the package folders finds `Det_ReportError` in many modules. The other two
functions are rare. Development errors are by far the most common kind, because modules check their parameters. You
can repeat the search in any project: count the name with an opening bracket, and leave out comments and the
definition in Det.

#### 3. Worked Example

All values here are invented, and so is the module `Demo` with the number 200. A test bench is stopped in the
debugger. The error buffer has eight places. The RAM shows:

| Place | Module | Instance | Api | Error |
|---|---|---|---|---|
| Buffer 0 | 200 | 0 | 3 | `10` hex |
| Buffer 1 | 200 | 0 | 5 | `20` hex |
| Hook, first report | 200 | 0 | 3 | `10` hex |
| Hook, last report | 200 | 0 | 5 | `20` hex |
| Hook, counter | 50 | | | |

Read it step by step:

1. Look up the numbers in the header of `Demo`. Api 3 is `Demo_SetSpeed` and Api 5 is `Demo_Stop`. Error `10` hex
   means "wrong parameter" and `20` hex means "not initialized".
2. Entry 0: somebody called `Demo_SetSpeed` with a value outside the range. This was also the first report.
3. Entry 1: somebody called `Demo_Stop` while the module was not initialized.
4. The hook counted 50 reports, but there are only two kinds. The filter stored each kind once. Two of eight
   places are used, so no other kind of report was lost.
5. How often did each kind come? The buffer cannot tell. Correct the wrong speed and repeat the same test. Now the
   counter shows 48. So 50 − 48 = **2** reports came from the wrong speed and 48 from `Demo_Stop`.

The next step is a breakpoint in the hook. The call stack then shows who calls `Demo_Stop` too early or too late.

> [!NOTE]
> The numbers of a report are only as good as the caller makes them. An adapter may report for another module.
> Always translate them with the header of the module that really calls Det.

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
