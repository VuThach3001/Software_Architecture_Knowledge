---
id: ecu-asw-system-diagnosis-n-01-system-observer
title: System observer
kind: concept
packages: [NeoSysCo, NeoDSMApl, NeoDiaApl]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3.2, 7.3.5, 7.7.1.2, 7.9.5.5" }
  code:
    - { package: NeoSysCo, path: "NeoSysCo/NeoSysDiag_ObdObsvr/neosysdiag_obdobsvr.c" }
    - { package: NeoSysCo, path: "NeoSysCo/NeoSysDiag_ObdObsvrAdpMod6/neosysdiag_obdobsvradpmod6.c" }
    - { package: NeoSysCo, path: "NeoSysCo/NeoSysDiag_ObdObsvrStc/neosysdiag_obdobsvrstc.c" }
    - { package: NeoSysCo, path: "NeoSysCo/__NeoSysCo/neosysco_neoparvar.xml" }
    - { package: NeoSysCo, path: "NeoSysCo/NeoSysOba_Mem" }
    - { package: NeoSysCo, path: "NeoSysCo/NeoSysOba_TstrIf" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDTRObs/neodtrobs.c" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID/neoecudiagappl_did_manual.c" }
status: draft
---

# Cornell Notes

## Topic: System observer

### Cue Column
- What does a pass or fail verdict not tell you?
- What do the values 0 and 1 mean on the common scale?
- On which two ways does a result reach the observer?
- What does a component deliver, and what does the project decide?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Monitor in a component"] -->|"passed or failed"| F["Fault management"]
  M -->|"how close to the limit?"| O["System observer"]
  F --> T["Tester"]
  O --> T
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef srv fill:#e6d9ff,stroke:#7a5fa5,color:#302448
  class M,O app
  class F srv
```
*One monitor feeds two paths. The upper path decides, the lower path only observes.*

A **monitor** is a function that tests one sensor, actuator or system. In AUTOSAR it reports a verdict for a
diagnostic event, and the Dem does the rest (SWS Dem 7.3.5 and 7.7.1.2). The verdict is short: passed or failed.
It does not say whether the result was far from the limit or just below it.

Engineers want to know this distance. A part that comes closer to its limit in every drive will probably fail
soon. A monitor that always ends just below its limit may have a badly chosen limit. A **system observer**
collects the distance of many monitors in one place and in one unit.

The observer is not a second fault memory. It sets no fault, stores no trouble code and switches on no lamp.

For the legal background of on-board diagnostics see
[Automotive Concepts](../../../../02_Automotive_Concepts/README.md). For fault checks and the event memory see
[Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md).

#### 2. In the Reference Package

The name `NeoSysCo` sounds like a coordinator of the engine. It is not one. The package holds observation functions
for on-board diagnosis. The engine is coordinated elsewhere, in
[Engine Coordination](../../06_Engine-Coordination/README.md).

| Component | Task |
|---|---|
| `NeoSysDiag_ObdObsvr` | The observer. Offers the report function, keeps the maximum values and the snapshots |
| `NeoSysDiag_ObdObsvrAdpMod6` | Adapter for monitors that do not report by themselves |
| `NeoSysDiag_ObdObsvrStc` | Statistics: filtered value, spread, histogram |
| `NeoSysOba_...` (six folders) | Evaluation over many drives and an interface for the tester |
| `NeoSysDiag_MCSP` | A small helper beside the observer. Packs status bits of several functions into one word for OBD service `01` (current values) |

The C files of these components are generated from graphical models. The package contains only the result: the C code,
the configuration and the description of the variables. A developer changes the model, not the C file.

##### One scale for all monitors

A voltage and a leak size cannot be compared. So each result is first **normalised**:

`normalised value = (result − reference) ÷ (limit − reference)`

| Normalised value | Meaning |
|---|---|
| 0 | The result is at the reference point |
| Between 0 and 1 | The result moves towards the limit |
| 1 | The result is exactly at the limit |
| Above 1 | The result is behind the limit |

The project sets the reference point for the adapter below with calibration data. The formula works for upper and for
lower limits. If a monitor has both, the sign shows which side is closer: plus for the upper limit, minus for the lower
one. The observer then compares the absolute values.

##### Two ways in

```mermaid
flowchart LR
  A["Monitor with own call"] -->|"normalised value"| R["Report function"]
  B["Other monitor"] --> D["Stored test result"]
  D --> AD["Adapter<br/>normalises"]
  AD --> R
  R --> C["Channel of the observer"]
  C --> X["Maximum, snapshot"]
  C --> ST["Statistics"]
  C --> L["Evaluation<br/>over many drives"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef srv fill:#e6d9ff,stroke:#7a5fa5,color:#302448
  class A,B,AD,R,C,X,ST,L app
  class D srv
```
*Both ways end in the same report function, so everything behind it works in the same manner.*

1. **Direct.** The component normalises its result and calls the report function. It passes three things: an
   identifier, the normalised value and the type of the limit (upper, lower or both).
2. **Adapter.** Many monitors already store a test result with its limits for the tester. OBD service `06` shows
   these results. The adapter reads them through `NeoDSMApl/NeoDTRObs`, normalises them and calls the same report
   function. Such a monitor needs no change.

##### Channels are project data

The observer has a fixed number of **channels**. Calibration data connects identifiers with channels. So the
component only offers its result, and the project decides how the channels are used.

##### What a channel keeps

- The latest value and a mark that it is new.
- The maximum of the present driving cycle, and the maximum over several cycles.
- A **snapshot** for a noticeable value: selected signals and the mileage. The snapshot reads its signals through the
  same signal service as the tester ([note 02](02_diagnostic_application.md)).
- If the project selects it: a filtered value, the standard deviation and a histogram.

The `NeoSysOba_...` group takes selected channels one step further. It condenses the results of a drive into one
value and keeps the values of several drives in a ring buffer. From them it calculates mean values over a short and a
long period. A ring buffer overwrites its oldest entry when it is full.

##### Consistent data for the tester

The tester reads the channels with UDS service `22` through a function in `NeoDiaApl/NeoEcuDiagAppl_DID`. A channel
consists of several values that belong together, and one answer can need several calls of this function. So the
observer and the reader coordinate their access with flags, and a short lock protects the change of a flag. If the data
are not complete yet, the function returns "pending", and the Dcm calls it again.

#### 3. Worked Example

This topic follows one invented component. It reads a temperature sensor in the water circuit of a heater. The sensor
gives a voltage. An open wire pulls this voltage up, so the component gets a new check, `HtrT_High`: "voltage too
high". All names and numbers are invented.

- Limit: 4.80 V. Reference: 2.40 V. Distance: 2.40 V.

| Drive | Voltage | Calculation | Normalised | Maximum of the drive | Maximum of all |
|---|---|---|---|---|---|
| 1 | 3.00 V | 0.60 ÷ 2.40 | 0.25 | 0.25 | 0.25 |
| 1 | 3.60 V | 1.20 ÷ 2.40 | 0.50 | 0.50 | 0.50 |
| 2 | 3.12 V | 0.72 ÷ 2.40 | 0.30 | 0.30 | 0.50 |
| 3 | 4.92 V | 2.52 ÷ 2.40 | 1.05 | 1.05 | 1.05 |

In drives 1 and 2 the fault memory shows nothing, but the observer already has data. In drive 3 the voltage passes
the limit. The observer only notes 1.05. The fault itself comes from the check in the component. How it gets
there is the subject of [note 03](03_fault_management_application_side.md).

#### 4. Elsewhere

| Way | Strength | Weakness |
|---|---|---|
| Observer in the ECU | Sees every drive, also at the customer | Needs memory and project data |
| Test results of an OBD service | Standard, every OBD tester reads them | Only the stored results, no history |
| Measurement tool or data logger | All signals in full detail | Only for vehicles with a logger |
| Evaluation on a server | Compares many vehicles | Needs a data connection and rules for private data |

Classic AUTOSAR leaves this evaluation to the application. The occurrence counter of the Dem (SWS Dem 7.3.2)
counts how often a fault appears and does not show a distance. With the interface for OBD test results, a monitor can
also hand over a value and its limits (SWS Dem 7.9.5.5). That is close to the input of the adapter above, but not a
statistic over many drives.

**Related**
- [02 · Diagnostic application](02_diagnostic_application.md)
- [03 · Fault management application side](03_fault_management_application_side.md)
- [Diagnostic stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
