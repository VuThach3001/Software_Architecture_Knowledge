---
id: ecu-asw-system-diagnosis-n-02-diagnostic-application
title: Diagnostic application
kind: concept
packages: [NeoDiaApl, NeoDiaBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.2.15, 7.8, 7.8.1" }
  code:
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_RC" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoBasSvrAppl_RdSg/neobassvrappl_rdsg_neoparvar.xml" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoBasSvrAppl_Sig" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoSignals_Std/neosignals_std_confrules.xml" }
    - { package: NeoConf, path: "NeoConf/NeoComDia/neobassvrappl_signals_confdata.xml" }
    - { package: configuration_output, path: "_neoout/neosignals_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Diagnostic application

### Cue Column
- What does a component deliver so that a tester can read one of its variables?
- Who gives the value its number?
- Which kinds of signals exist, and when does a value need its own function?
- Why can a tester show a normal temperature although the sensor is broken?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  V["Variable in<br/>a component"] --> S["Signal<br/>name and conversion"]
  S --> N["Identifier<br/>given by the project"]
  N --> D["Dcm answers<br/>the request"]
  D --> T["Tester shows<br/>a value with unit"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef srv fill:#e6d9ff,stroke:#7a5fa5,color:#302448
  class V,S,N app
  class D srv
```
*A variable needs a description and a number before a tester can read it.*

The Dcm knows the protocol. It does not know what a heater temperature is. The **diagnostic application** is the
part that connects the protocol with the functions of the vehicle:

- **Read a value** through a data identifier (DID, 2 bytes).
- **Start a test** through a routine identifier (RID, 2 bytes).
- **Read stored faults** with their environment data. This part is in [note 03](03_fault_management_application_side.md).

AUTOSAR offers two forms for DIDs. An individual DID has its own access for each data element. A DID range uses one
common access for many DIDs (SWS Dcm 7.8). The services are explained in the
[Diagnostic stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

[Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md) shows how the Dcm finds an
identifier. This note takes the view of a component developer.

| Package | Content |
|---|---|
| `NeoDiaApl/NeoEcuDiagAppl_DID` | Functions for DIDs, with their Dcm configuration next to the code |
| `NeoDiaApl/NeoEcuDiagAppl_RC` | Functions for routines, built the same way |
| `NeoDiaApl/NeoBasSvrAppl_...` | Older service functions, one folder per subject, and the list of readable signals |
| `NeoDiaBas/NeoSignals_Std` | The signal service: conversion and access by signal number |

##### The easy way: declare a signal

Most values need no new C function. The component describes its variable, and the generator of the signal
service does the rest. The description stands in the configuration file of the component (`..._confdata.xml`):

| The component states | Example (invented) |
|---|---|
| Signal name and description | `HtrT_tLoop`, "water temperature of the heater circuit" |
| Variable and its data type | `HtrT_tLoop`, signed 16 bit |
| Conversion from the internal to the external value | 0.1 °C per step becomes 1 °C per step |
| Range and length for the tester | −40 to 215 °C, 8 bit |

One rule surprises beginners: a pure **measurement point** cannot become a signal. The software only writes such a
variable, and a measurement tool reads it. No C code may read it back. The value must be a normal variable or a message
that other code may read.

##### Three kinds of signals

| Kind | Where does the value come from? |
|---|---|
| Plain | A variable |
| Bit combination | Single bits from several signals |
| Virtual | The return value of a function |

A virtual signal is the right choice when the value must be calculated on request.

##### Who decides what

```mermaid
flowchart TB
  C["Component file<br/>proposes a signal"] --> G["Signal generator"]
  P["Project configuration<br/>has the last word"] --> G
  G --> T["Generated tables"]
  G --> R["Report"]
  L["Calibration list<br/>DID ↔ signal number"] --> A["Read function"]
  T --> A
  A --> D["Dcm"]
  classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
  classDef srv fill:#e6d9ff,stroke:#7a5fa5,color:#302448
  classDef oth fill:#e0e0e0,stroke:#777777,color:#222222
  class C,P,L,A app
  class D srv
  class G,T,R oth
```
*The component delivers the content. The project decides the final form and the number.*

1. **The description.** The signals of a component stand in its own file. The project has files for further signals,
   for example under `NeoConf/NeoComDia`. The project configuration has the last word.
2. **The number.** The component does not choose the DID. A list in the calibration data connects DIDs with signal
   numbers. A new pair needs no new C code, as long as the signal exists. The parameter of an OBD service is different:
   its number is fixed by the standard, so it can stand in the description of the signal.
3. **The proof.** The generator writes `neosignals_report.txt`. It lists the signals with their conversion, and the
   errors. Read it after every change.

##### The other way: a function of its own

Some data do not fit into one signal, for example a record with several parts. Then a developer writes a
function and an **ECUC fragment** (`..._ecucvalues.arxml`). This is a small piece of Dcm configuration in the AUTOSAR
format. It contains the number, the length and the name of the function. The Dcm generator merges all fragments.

| | Signal from the list | Function of its own |
|---|---|---|
| Work in the component | Description only | Description, C function, ECUC fragment |
| Where is the number? | Calibration data | Configuration, fixed at build time |
| Good for | Single values | Records, data with special checks |

##### Routines

A routine is a test or an action that takes time. Its fragment names up to three functions: start, stop and request
results (SWS Dcm 7.5.2.15). A long test should not run inside the start function, because the
tester waits for its answer. The start function leaves a request for the component. The component runs the test in its own task and
publishes a result that the third function reads.

#### 3. Worked Example

The heater component of [note 01](01_system_observer.md) offers two signals. The project gives them two DIDs. All names
and numbers are invented.

| DID | Signal | Internal value | External value |
|---|---|---|---|
| `A210` | `HtrT_tLoop`, temperature | 0.1 °C per step | 1 °C per step, offset 40, 8 bit |
| `A211` | `HtrT_uRaw`, sensor voltage | 1 mV per step | 20 mV per step, 8 bit |

**Healthy sensor.** The internal temperature value is 860, so 86.0 °C.

1. The tester sends `22 A2 10`.
2. The read function finds the signal number that belongs to `A210`.
3. The signal service converts: 860 × 0.1 + 40 = 126 = `7E`.
4. The answer is `62 A2 10 7E`. The tester calculates 126 − 40 = **86 °C**.

**Broken wire.** The voltage rises to 4,920 mV. The component no longer trusts the sensor and uses a **substitute
value** of 90.0 °C, so that other functions can go on.

| Request | Calculation | Answer | Tester shows |
|---|---|---|---|
| `22 A2 10` | 900 × 0.1 + 40 = 130 | `62 A2 10 82` | 90 °C |
| `22 A2 11` | 4,920 ÷ 20 = 246 | `62 A2 11 F6` | 4.92 V |

The temperature looks healthy. Only the voltage shows the problem. A good component therefore offers both: the value that the
functions use and the raw value of the sensor. The mechanic also needs the stored fault, which follows in note 03.

#### 4. Elsewhere

| Approach | Where is the link between value and number? |
|---|---|
| Reference package, signal list | In calibration data |
| Pure AUTOSAR component | In the Dcm configuration, with a port of the component for each data element |
| Measurement protocol such as XCP | No number. The tool reads an address from a description file |

A port gives a checked interface, and the link is visible in the model. A list is more flexible after the build,
but only the report and the calibration data show the complete picture.

**Related**
- [01 · System observer](01_system_observer.md)
- [03 · Fault management application side](03_fault_management_application_side.md)
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
