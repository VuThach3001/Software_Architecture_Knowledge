---
id: ar-bsw-general-n-06-development-and-production-errors
title: Development and production errors
kind: concept
packages: [NeoDSMBas, NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.2, 7.2.1, 7.2.2, 7.2.3, 7.2.4, 7.2.5" }
    - { release: R19-11, document: SWS_DefaultErrorTracer, section: "1, 7.1, 7.2, 7.3, 7.5, 8.1.3" }
    - { release: R19-11, document: SRS_BSWGeneral, section: "5.1.6.1" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "09op0, nji99, g7zre" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det.c, Det.h, Det_ReportError, Det_GetBufferEntry] }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det", symbols: [Det_ErrorSaver.c, Det_ErrorSaver] }
    - { package: configuration_output, path: "_neoout", symbols: [Det_Cfg.h, CanIf_Cfg.h, CANIF_DEV_ERROR_DETECT] }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf", symbols: [CanIf_Prv.h] }
status: reviewed
---

# Cornell Notes

## Topic: Development and production errors

### Cue Column
- Into which six types does AUTOSAR sort the errors a BSW module can detect?
- Which of them go to Det and which to Dem — and which can be switched off?
- What is `<Ma>DevErrorDetect`, and what is its default?
- What four numbers does `Det_ReportError` carry, and what should it do with them?
- What is `<MIP>_E_UNINIT`, and which functions never raise it?
- How does a production error differ from an extended production error?
- Why do runtime errors and transient faults stay in the production build?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    MOD["BSW module detects a problem"] --> Q{"cause?"}
    Q -- "software bug, wrong API use" --> DEV["Development error"]
    Q -- "systematic fault, e.g. wrong PDU id" --> RT["Runtime error"]
    Q -- "hardware glitch that may heal" --> TF["Transient fault"]
    Q -- "hardware defect, regulation, repair" --> PE["Production error"]
    Q -- "extra hardware or environment detail" --> EPE["Extended production error"]
    DEV -- "Det_ReportError (only if DevErrorDetect)" --> DET["Det: Default Error Tracer"]
    RT -- "Det_ReportRuntimeError" --> DET
    TF -- "Det_ReportTransientFault" --> DET
    PE -- "Dem_SetEventStatus" --> DEM["Dem: Diagnostic Event Manager"]
    EPE -- "Dem_SetEventStatus" --> DEM
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef app fill:#cfe8ff,stroke:#4a78a8
    class DET,DEM srv
    class MOD,Q,DEV,RT,TF,PE,EPE app
```
*Five of the six error types and where each is reported; the sixth, security events, belongs to the security stack. Only development errors can be compiled out.*

**Six types.** The general BSW specification classifies everything a module may detect
into development errors, runtime errors, transient faults, production errors, extended
production errors and security events (SWS_BSW_00144, SWS_BSWGeneral 7.2.1). The intro to 7.2
still speaks of "five" types — the security event was added to the list without updating
the sentence. The type decides the reporting path, whether the check survives into the
production build, and what may happen afterwards:

| Type | Typical cause | Reported to | In production build? | Effect |
|---|---|---|---|---|
| Development | Bug: null pointer, wrong id, call before init | `Det_ReportError` | Only if switched on | Like an assertion: halt or reset |
| Runtime | Systematic: wrong post-build data, wrong PDU id | `Det_ReportRuntimeError` | Yes, cannot be switched off | Continue; optional callout |
| Transient | Bit flip from noise or radiation; may heal | `Det_ReportTransientFault` | Yes | Continue; callout may decide |
| Production | Hardware defect relevant for emissions, limp home or repair | `Dem_SetEventStatus` | Yes | Event memory entry |
| Extended production | More detail on the same root cause, or below the criteria | `Dem_SetEventStatus` | Yes | No direct primary memory entry |

**Development errors** (7.2.2) are values of type `uint8` (SWS_BSW_00201). One pre-processor
switch per module, `<Ma>DevErrorDetect`, turns detection and reporting of all of them on or off
(SWS_BSW_00202, 00042), including API parameter checks (SWS_BSW_00203); its default is off
(SWS_BSW_00235). A detected error goes to `Det_ReportError` (SWS_BSW_00045). One error every
module has: calling anything but `<Mip>_GetVersionInfo`, `<Mip>_Init` or a main function
before init raises `<MIP>_E_UNINIT` (SWS_BSW_00243). The typical use is a development build
with checks on and a deployment build with checks off — the EEPROM example of SWS_BSW_00042.

<details><summary>What the Default Error Tracer does with a report</summary>

`Det_ReportError(uint16 ModuleId, uint8 InstanceId, uint8 ApiId, uint8 ErrorId)` identifies
the module, the instance, the API service and the error (SWS_DefaultErrorTracer 1, 8.1.3).
The tracer:
- returns at once if it was not initialised yet — no hooks, no recording (SWS_Det_00024);
- calls all configured error hooks in configuration order (SWS_Det_00014, 00018), then its own
  optional functions (SWS_Det_00015);
- forwards the report to the log and trace module if one is configured (SWS_Det_00034);
- is reentrant (SWS_Det_00039);
- and for a development error *stops execution* (SWS_Det_00026), avoiding recursion through
  hooks.
Runtime errors and transient faults call their optional callouts instead and continue.

</details>

> [!NOTE]
> Development errors are meant to behave like assertions (SRS_BSW_00337): halting or resetting
> the ECU ends the normal control flow, so the bug is noticed in the lab. The switch keeps these
> checks out of the deployment build (example to SWS_BSW_00042).

**Production errors** (7.2.5) concern hardware: ageing, failure, bad assembly. A problem
qualifies when it raises emissions, limits another on-board diagnostic monitor, needs a
limp-home reaction, or must point the workshop to a part. *Extended* production errors add
detail on the same root cause or fall below these criteria; they may not create a primary
event-memory entry by themselves. Both are reported with `Dem_SetEventStatus` and a status
of `FAILED`, `PASSED`, `PREFAILED` or `PREPASSED` (SWS_BSW_00046, 00066), using event ids that
the Dem configuration assigns and exports as symbolic names (SWS_BSW_00143). Their detection
cannot be switched off unless the module specification says so (SWS_BSW_00205).

#### 2. In the Reference Package
- Det lives in `NeoDSMBas/Det` (`Det.c`, `Det.h`, `Det_Prv.h`, `Det_Types.h`); `_neoout/Det_Cfg.h`
  enables a 10-entry RAM error buffer with duplicate filtering, API consistency checks, no
  version-info API, no buffer read API and no forwarding to the log and trace module.
- `Det_ReportError` returns if Det is uninitialised, calls the configured hooks, stores the
  first ten distinct reports and returns `E_OK` — it does **not** halt. The only hook
  (`_neoout/Det_Externals.h`: one hook, no runtime-error or transient-fault callouts) is
  `Det_ErrorSaver` in `NeoConf/NeoDSMBas/Det/Det_ErrorSaver.c`, which only counts the reports and
  keeps the first and the last one. So this configuration deviates from SWS_Det_00026: a
  development error is recorded, not stopped. The buffer read services `Det_GetLastBufferIndex`
  and `Det_GetBufferEntry` exist in `Det.c` but are compiled out here
  (`DET_CFG_ERRORBUFFERAPI_SUPPORTED` is `FALSE`); the buffer is read with a debugger.
- 112 generated headers in `_neoout` mention a development-error switch. Of the 89 definitions,
  10 are off (`STD_OFF` or `FALSE`) and the rest on or tied to another switch
  (`CANIF_DEV_ERROR_DETECT` is `STD_ON` in `_neoout/CanIf_Cfg.h`).
- Details: planned notes [Default error tracer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management/01_learning/08_default_error_tracer.md)
  and [NeoDSMBas package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/01_learning/06_NeoDSMBas.md).

#### 3. Worked Example
A self-written API with the standard development checks:

```c
Std_ReturnType MyMod_Write(uint8 channel, const uint8* data)
{
#if (MYMOD_DEV_ERROR_DETECT == STD_ON)
    if (MyMod_State != MYMOD_INIT) {
        (void)Det_ReportError(MYMOD_MODULE_ID, 0u, MYMOD_SID_WRITE, MYMOD_E_UNINIT);
        return E_NOT_OK;
    }
    if (data == NULL_PTR) {
        (void)Det_ReportError(MYMOD_MODULE_ID, 0u, MYMOD_SID_WRITE, MYMOD_E_PARAM_POINTER);
        return E_NOT_OK;
    }
#endif
    return MyMod_WriteInternal(channel, data);
}
```

The switch is compared with `STD_ON`, never tested with `#ifdef` (SWS_BSW_00123; note 08).

#### 4. Elsewhere

| | AUTOSAR Classic | Zephyr | Linux kernel |
|---|---|---|---|
| Bug check, compiled out | Det development error | `__ASSERT()` with `CONFIG_ASSERT` | `BUG_ON()`, `WARN_ON()` (stay in) |
| Runtime anomaly, continue | Det runtime error | `LOG_ERR()` | `pr_err()`, `dev_err()` |
| Hardware fault for service | Dem event | — (application) | `edac`, RAS reporting |
| Central sink | Det, Dem | Logging subsystem | Kernel log, tracepoints |

Adaptive AUTOSAR keeps the split: a Diagnostic Manager stores events, while programming errors
are handled as violations that terminate the process (to verify).

**Related**
- [05 Main functions and init](05_main_functions_and_init.md) ·
  [07 Version checks](07_version_checks.md) ·
  [08 Configuration classes](08_config_classes_precompile_link_postbuild.md)
- Topic: [Diagnostic stack](../../10_Diagnostic-Stack/README.md)
- Layered view of error handling: [Layers and module groups](../../01_Layered-Architecture/01_learning/02_layers_and_module_groups.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
