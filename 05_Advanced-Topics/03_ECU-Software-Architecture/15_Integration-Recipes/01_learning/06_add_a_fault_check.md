---
id: ecu-integration-recipes-n-06-add-a-fault-check
title: Add a fault check
kind: recipe
packages: [NeoElDev, NeoDSMBas, NeoDSMApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3.5, 7.7.3" }
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.2.1.5" }
  code:
    - { package: NeoElDev, path: "NeoElDev/NeoBattU_DD" }
    - { package: NeoDSMBas, path: "NeoDSMBas/__NeoDSMBas" }
    - { package: configuration_output, path: "_neoout/neodsm_report.txt" }
    - { package: configuration_output, path: "_neoout/neodfc_auto_conf.c" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: Add a fault check

### Cue Column
- Which part of a fault check belongs to the component, and which part to the project?
- Why do I not write a header with the name of the check?
- Which four calls does the C code need?
- What does the report show for one check?
- Why must the reported time step fit the raster of the process?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Monitor in the component<br/>good or bad?"] --> D["Debouncing<br/>long enough?"]
  D --> V["Verdict<br/>passed or failed"]
  V --> S["Fault memory"]
  V --> F["Permission of functions"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  class M app
  class D,V,S,F svc
```
*The component delivers only the first box. The rest follows from the description.*

A **fault check** answers one question about one possible fault. AUTOSAR calls it a diagnostic event, and the code that
answers it a monitor (SWS_DiagnosticEventManager 7.3.5). A **function identifier** is the name of a
function that may lose its permission because of a fault (SWS_FunctionInhibitionManager 7.2.1.5).

General topic: [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

The recipe follows the device driver `NeoElDev/NeoBattU_DD`. It declares its checks, one signal quality and
one function identifier in one description file. The mechanism behind it is in
[Fault Management](../../11_Basic-Software/09_Fault-Management/README.md) and
[System Diagnosis](../../12_Application-Software/08_System-Diagnosis/README.md).

##### What you need first

- The physical condition: what is bad, and how is it measured?
- The debounce idea: count time or samples? In a row, or up and down?
- The functions that must not run when the check has failed.
- The raster of the monitor process.

##### The steps

| # | File | Change | Check |
|---|---|---|---|
| 1 | `fandemo_neospecdata.xml` | Declare the check: name, description, debounce method, base name of the debounce parameters, start values | The check has a section in `neodsm_report.txt` |
| 2 | Same file | Optional: declare a signal quality and a function identifier with the checks that stop it | The report lists the sources of the identifier |
| 3 | `fandemo_neospecdoc.xml` | Describe the check for people: cause, condition, reaction | Reviewed text |
| 4 | `fandemo_neoparvar.xml` | Add the limit of the monitor as a parameter ([note 08](08_add_a_calibration_parameter.md)) | The name is in `fandemo_dat.h` |
| 5 | `fandemo_inf.h`, `fandemo.c` | Include the header of the fault management and add the calls | The compiler finds the check name |
| 6 | Project files in `NeoConf/NeoDSMApl` | Add what only the project knows, for example more sources for an identifier | The final list in the report |
| 7 | Calibration data | Fill the generated parameters: debounce limits, trouble code, fault class | Values in the calibration tool |
| 8 | – | Build and test with a simulated fault | The verdict arrives after the expected time |

Some components keep the same items in `_confdata.xml` and not in a separate file. Look at a neighbour in
your package and do it in the same way.

**Step 1 replaces a header.** Nobody writes `#define FanDemo_SpdLow 1234`. The generator
collects all descriptions, numbers the checks and writes a constant for each name. The number can change with each build, so
never write it into code or a test.

**Steps 1 and 7 are different kinds of data.** The method is fixed at build time. The limits, the trouble code and the class are
calibration parameters which the generator creates from the base name. Start values in the
description are only a proposal.

##### The four calls in the C code

The pattern of the example, in the order of the code:

1. Ask for the **permission** of the monitor. Without it, skip the check and reset the debouncing, so that the next check
   starts from zero.
2. Compare the raw value with the limit. This gives "good" or "bad" for this moment.
3. **Report** this result together with the time since the last call. The fault management does the debouncing. The
   example does not write the time as a number. It uses the common name for the time step of the running raster.
4. Set the **signal quality**, so that users of the value know how far they can trust it.

##### What is generated

| Output in `_neoout` | Content |
|---|---|
| `neodfc_auto_pub.h` | Declaration of one constant per check |
| `neodfc_auto_conf.c` | The constants, each with number and debounce method |
| `neoddrc_auto_conf.c` | Debounce set of the check |
| Generated `_neoparvar.xml` files | The new calibration parameters |
| `neodsm_report.txt` | One section per check and one per function identifier |

##### Verify from the end

- **Report.** The section of the check shows its number, its debounce method, the base name of its parameters and
  its description. The section of the function identifier shows the *final* list of sources, after the
  project files of step 6.
- **Tool.** In the calibration tool, the debounce parameters appear under the base name.
- **Target.** Simulate the fault and measure the time to the verdict. Compare it with the debounce limit.

##### What to check

| Check | Why | Where |
|---|---|---|
| Name in the description = name in the code | The constant is generated from the description | Compile log of the component |
| Reported time step = raster of the process | The debounce time is the sum of the reported steps | Time measurement on the target |
| No check stops the only function that can test it again | Otherwise the check cannot become good again | The two lists of the function identifier in the report |

The third point is a circle: the check blocks the function, and only the function could heal the check. Draw the
arrows on paper before you write step 2.

#### 3. Worked Example

`FanDemo` checks if the fan turns. All names and numbers are invented.

| Item | Value |
|---|---|
| Check | `FanDemo_SpdLow`, "fan speed too low" |
| Bad when | Duty above 50 % and speed below 400 turns per minute |
| Method | Time, in a row |
| Limit to defect | 2,000 ms |
| Raster | 100 ms |
| Function identifier | `FanDemo_FullSpd`, stopped by `FanDemo_SpdLow` |

```c
void FanDemo_Monitor(void)       /* invented names, every 100 ms */
{
    if (may_run(FanDemo_SpdMon)) {
        bool bad = (FanDemo_rDuty > 50u) && (FanDemo_nFan < FanDemo_nMin_C);
        report_debounced(FanDemo_SpdLow, bad, 100u);
    }
}
```

**Normal case.** The first bad report starts the count. After 2,000 ms, which is 2,000 / 100 = 20 steps later,
the verdict is "failed".

**After a change.** A colleague moves the process to the 50 ms task and forgets the last argument. Each call still
says "100 ms have passed", but only 50 ms have passed. The verdict comes after 20 steps × 50 ms =
**1,000 ms**, half of the intended time. A short disturbance of 1.2 s, which was harmless before,
now makes an entry in the fault memory. The time measurement of step 8 shows the difference.

The better solution is the one of the real example: take the time step from the raster and not from a literal.

#### 4. Elsewhere

| Question | Reference package | AUTOSAR Dem and FiM |
|---|---|---|
| Who declares the check? | The component, in its own description file | The component states its needs, the integrator configures the event |
| Name in the code | Generated constant | Port of the component, or symbolic event id |
| Report | Result with elapsed time | `Dem_SetEventStatus` with passed, failed, pre-passed or pre-failed |
| Time debouncing | In the call of the monitor | In the main function of the Dem |

With AUTOSAR time debouncing (SWS_DiagnosticEventManager 7.7.3) the monitor does not report a time at all. The Dem counts by
itself after a pre-failed or pre-passed report.

**Related**
- [Component config data and labels](../../04_Description-Formats/01_learning/03_component_config_data_and_labels.md)
- Before: [Add an application component](01_add_an_application_component.md)
- Next: [Add a diagnostic service](07_add_a_diagnostic_service.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
