---
id: ecu-asw-system-diagnosis-n-03-fault-management-application-side
title: Fault management application side
kind: flow
packages: [NeoDSMApl, NeoDSMBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3.5, 7.4, 7.7.3" }
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.2.1.5, 7.2.2.4" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/__NeoDSMBas/neodsmbas_confrules.xml" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_pub.h" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDSM_NeoConf" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDSMEnv/neodsmenv.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDFESCnt/neodfescnt.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDiagSt/neodiagst.c" }
    - { package: NeoConf, path: "NeoConf/NeoDSMApl" }
    - { package: configuration_output, path: "_neoout/neodsm_report.txt" }
    - { package: configuration_output, path: "_neoout/neodfes_dtc_man_auto_neoparvar.xml" }
status: reviewed
---

# Cornell Notes

## Topic: Fault management application side

### Cue Column
- Which two things does a component deliver for a new fault check?
- Why does a new check have no trouble code at first?
- Who has the last word on what a fault stops?
- How can a check and a function block each other?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  C["Component<br/>proposes"] --> G["Generator<br/>builds"]
  P["Project<br/>decides"] --> G
  G --> E["Fault management<br/>executes"]
  E --> T["Tester<br/>shows"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef srv fill:#e6d9ff,stroke:#7a5fa5,color:#302448
  classDef oth fill:#e0e0e0,stroke:#777777,color:#222222
  class C,P app
  class E srv
  class G,T oth
```
*The component knows its sensor. The project knows the vehicle. The generator brings both together.*

Only the component knows when its sensor is broken. It does not know which trouble code the vehicle maker
wants, or which functions of other teams depend on the sensor. So the work is divided:

| Question | Answered by |
|---|---|
| Is the sensor faulty? | Component |
| What must stop in my component if something else is faulty? | Component, as a proposal |
| Which trouble code and which fault class? | Project |
| Which faults stop a function in this vehicle? | Project |
| When is a fault stored, and when does it disappear? | Fault management |

[Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md) explains the last line: debouncing, event
memory, freeze frames and inhibition. This note stays on the side of the application.

#### 2. In the Reference Package

##### What the component delivers

**1. Calls in the code.** A monitor and a function need only a few calls:

| Need | What the call does |
|---|---|
| Report a raw result | Takes good or bad. A time method also needs the time since the last call. The fault management debounces |
| Report a finished verdict | For a monitor that debounces itself |
| Ask for permission | Returns whether a function may run |
| Report a signal quality | Tells the users of a signal how far they can trust it |
| Report a test result | Stores the value and its limits, also for the adapter in [note 01](01_system_observer.md) |

**2. A description.** The names in these calls do not exist in a header that somebody writes by hand. The
component declares them in its configuration file (`..._confdata.xml`):

| Item | Main content |
|---|---|
| **Fault check** | Name, description, debounce method, base name of its debounce parameters, optional start values for them |
| **Function identifier** | Name, the checks and qualities that shall stop it, the checks that it delivers |
| **Signal quality** | Name and description |
| **Test result** | Name, scaling, the checks that belong to its limits |

A rules file in `NeoDSMBas` says which items are allowed. If the description is missing, the name is
unknown, and the compiler stops.

##### What the generator builds

```mermaid
flowchart TB
  A["Component files"] --> G["Generator of<br/>the fault management"]
  B["Project files<br/>NeoConf/NeoDSMApl"] --> G
  G --> H["Header<br/>names for the compiler"]
  G --> C["C tables<br/>checks and links"]
  G --> K["Calibration parameters<br/>limits, code, class, links"]
  G --> R["Report<br/>neodsm_report.txt"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef oth fill:#e0e0e0,stroke:#777777,color:#222222
  class A,B app
  class G,H,C,K,R oth
```
*One generator reads all component files and all project files in the same run.*

The third output is the surprising one. The generator creates **calibration parameters**. This is the border:

| Part of a check | Where does it come from? |
|---|---|
| Name, description, debounce method | Component file, fixed at build time |
| Debounce limits | Generated parameter. The component gives the base name and maybe a start value |
| Trouble code, fault class | Generated parameter. The component file does not contain them |

The project fills in the values later, together with the other calibration data. The same component can have different
codes in two vehicles.

##### The project has the last word

The list "what stops my function" in a component file is a proposal. The author wrote it without knowing the complete
vehicle. The project configuration has the last word. For example, it can add a source from a component that the
author did not know.

An **alias name** helps both sides. It stands for a group of checks. A component can write "supply voltage faulty", and
the project says which checks this means.

So never read the component file alone. The report shows the final list of sources for each function identifier.

##### Circles between checks and functions

The function identifier also names the checks that the function **delivers**. If the function does not run, these checks
give no new result. This information helps to find circles:

- Check A stops function F, but only function F can produce a new result for A.
- After one failure, F does not run any more, so A cannot become good by itself. Only a reset from outside helps.

A longer circle can pass through several components. No single developer sees it. With both lists, "is stopped by" and
"delivers", a review of the complete software can find it.

##### Building blocks in `NeoDSMApl`

`NeoDSMBas` holds the general machine. `NeoDSMApl` holds what a project adds around it:

| Folder | Task |
|---|---|
| `NeoDSM_NeoConf` | Central settings, fault classes, callbacks |
| `NeoDSMEnv` | Which values are stored with a fault |
| `NeoDemDcmIf` | Reading interface between fault memory and Dcm |
| `NeoDFESCnt` | Makes summary checks from the state of the memory |
| `NeoDiagSt` | Sends a message on the bus when a fault state has changed |
| `NeoDTRObs` | Reads stored test results |

#### 3. Worked Example

![Four steps: the component sees 4.92 volts, the verdict becomes failed after 300 milliseconds, the pump test loses its permission, the tester reads code and voltage](assets/03_fault_management_application_side-from-check-to-tester.svg)
*Component, fault management, inhibited function and tester use the same check name in different forms.*

The heater component gets the check `HtrT_High`. All names and numbers are invented.

**Design.** The developer adds three things:

1. A fault check `HtrT_High`: "voltage too high", debounced by time, with 300 ms as the start value.
2. A function identifier `HtrPump_Test`: stopped by `HtrT_High`, because the pump test needs the temperature.
3. The calls:

```c
void HtrT_Monitor(void)            /* every 100 ms */
{
    bool bad = (HtrT_uRaw > HtrT_uMax);
    state = report_debounced(HtrT_High, bad, 100);
    if (is_failed(state)) { HtrT_tLoop = HtrT_tSubst; }
}
void HtrPump_TestStep(void)
{
    if (may_run(HtrPump_Test)) { run_test(); }
    else                       { stop_test(); }
}
```

**Project.** The project assigns a trouble code. We write `EX-01` as a placeholder, because a real code is a number. The
project keeps the 300 ms, confirms the link to the pump test and adds `HtrT_uRaw` to the values that are stored with the
fault.

**In the vehicle.** The wire breaks:

| Time | What happens |
|---|---|
| 0 ms | First bad result with 4.92 V. The limit is 4.80 V. Debouncing starts |
| 100, 200 ms | Still bad. There is no verdict yet |
| 300 ms | Verdict "failed". The component uses its substitute value of 90 °C |
| 300 ms | `HtrPump_Test` loses its permission. The next step stops the test |
| Shortly after | The fault memory stores the check with 4.92 V |

**In the workshop.** The tester reads the fault memory: code `EX-01`, "heater temperature sensor, voltage too high", 4.92 V.
The live value `A210` of [note 02](02_diagnostic_application.md) still shows 90 °C, but `A211` shows 4.92 V. The mechanic
measures the wire and repairs it.

After enough good results the verdict becomes "passed", and the pump test gets its permission back. This works because the monitor does
not depend on the pump test. If the monitor could only run inside the pump test, the circle from part 2 would be
closed.

#### 4. Elsewhere

| Step | Reference package, native way | Pure AUTOSAR |
|---|---|---|
| Declare a check | Item in the component file | Dem event in the ECU configuration, service need in the component |
| Trouble code | Generated calibration parameter | Reference from the event to a DTC in the configuration (SWS Dem 7.4) |
| Stop a function | Lists of the component and the project | Conditions in the FiM. The standard also allows changes by calibration (SWS FiM 7.2.2.4) |
| Access from the code | Direct function calls | Calls through the RTE |

The package accepts AUTOSAR events as well. An adapter generator creates a native check for each of them. So a
basic-software module can report through the Dem interface, and its fault still lands in the same memory.

**Related**
- [01 · System observer](01_system_observer.md)
- [02 · Diagnostic application](02_diagnostic_application.md)
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md)
- [Configuration process](../../../03_Configuration-Process/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
