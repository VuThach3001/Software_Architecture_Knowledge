---
id: automotive-concepts-n-04-ecu-interfaces-and-calibration-access
title: ECU interfaces and calibration access
kind: concept
packages: [NeoComPtc, NeoCalSup]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.1.1, 4.2.9.1.2, 4.2.9.3.2, 4.2.9.3.3, 4.2.9.3.4" }
    - { release: R19-11, document: SWS_XCP, section: "1, 7.1, 7.2, 7.3" }
    - { release: R19-11, document: TR_AIMeasurementCalibrationDiagnostics, section: "6.1, 6.2" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/Xcp" }
    - { package: NeoCalSup, path: "NeoCalSup" }
status: reviewed
---

# Cornell Notes

## Topic: ECU interfaces and calibration access

### Cue Column
- Which groups of connections does an engine ECU have?
- Why is one software used with many data sets?
- How can a constant in flash change while the engine runs?
- What does a development ECU have that a series ECU does not need?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Sensors"] --> E["Engine ECU"]
  E --> A["Actuators"]
  E <--> B["Vehicle buses<br/>other ECUs"]
  E <--> D["Diagnostic tester"]
  E <-->|"measure and calibrate"| C["Calibration tool"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef hw fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class E app
  class S,A hw
  class B,D,C svc
```
*Five groups of connections. The first three make the vehicle drive. The other two are for people with tools.*

##### Three connections for driving

| Group | Typical signals | Typical form |
|---|---|---|
| Sensors | Temperature, pressure, speed, position | Voltage, resistance, pulses, digital sensor protocols such as SENT |
| Actuators | Injectors, valves, flaps, relays | Switched power stages, pulse-width modulation, a bridge for motors |
| Buses | Torque requests, vehicle speed, status | CAN, LIN, FlexRay, Ethernet |

##### Two connections for tools

| | Diagnosis | Measurement and calibration |
|---|---|---|
| User | Workshop, inspection | Development engineer |
| Question | What is broken? | How does the function behave, and which value is best? |
| Data | Fixed list of services and identifiers | Any variable or parameter that is described |
| Protocol | UDS and OBD | XCP, or a probe on the controller |
| Used in | The whole vehicle life | Development |

##### Calibration
The control functions contain thousands of **calibration parameters**: single values, curves and maps. An
example is the map "torque per mg of fuel" of [note 01](01_engine_control_basics.md). The code is the same for many
vehicles. The parameters fit it to one engine, gearbox and country. Finding good values is the work of
**calibration engineers**. They measure on test benches, on cold and hot test drives and in the mountains.

The tool needs a description file, the **A2L file**. It gives each variable a name, an address, a data type and
a conversion to physical units. Without it, the ECU memory is only bytes. In AUTOSAR the component
descriptions say for each data element whether a tool has no access, may only read it, or may also change it
(TR_AIMeasurementCalibrationDiagnostics 6.1).

##### Offline and online
The RTE specification describes two situations (SWS_RTE 4.2.9.1.2):

- **Offline**: measure, switch off, change the parameters, write the flash again, start again.
- **Online**: change a parameter while the engine runs, and see the effect at once.

Online is much faster for the engineer. But parameters live in flash, and flash cannot change a single value
quickly. The solution is **emulation memory**. RAM answers in place of the flash, and the application does
not notice it. The RAM can be a spare part of the controller, or it can sit in extra hardware.

| Term | Meaning |
|---|---|
| Reference page | The original values in flash |
| Working page | The values in RAM that the engineer changes |
| Page switch | Changes between both, so the engineer can compare them |
| Data set | The full collection of parameter values for one variant |

At the end the good values become a new data set, which is written into flash.

##### Measuring
**XCP** is a protocol of the ASAM organisation. The tool is the master and the ECU the slave. AUTOSAR has the
module `Xcp` for CAN, FlexRay and Ethernet. The ECU copies the chosen variables at a fixed
moment, for example at the end of the 10 ms task. So all values of one sample belong together. All XCP features are
optional, and access to them can be restricted (SWS_XCP 1).

##### Development ECU and series ECU

| | Development ECU | Series ECU |
|---|---|---|
| Purpose | Find the right values | Drive for many years |
| Parameters | Changed in RAM | Fixed in flash |
| Extra hardware | Often more RAM, a probe or an extra connector | None, for cost reasons |
| Tool access | Needed every day | Restricted, because it could change a safe and legal vehicle |

Both should run the same code. Otherwise the test drives prove little about the product.

#### 2. In the Reference Package

| Part | Package | General idea |
|---|---|---|
| Protocol | `NeoComPtc`, folder `Xcp` | The XCP slave: commands, lists of measured variables, events |
| Emulation | `NeoCalSup` | RAM in place of flash, copy of flash blocks, page switch |
| Bypass | `NeoCalSup` | Replace one result of the software by a value from outside, to try a new algorithm |

`NeoCalSup` shows how many small parts the idea needs. Its modules are separate for the RAM, the
redirection, the sampling and the bypass. The function developer sees almost nothing of
this. A calibration parameter is read like a constant, whether the bytes come from flash or from RAM.

Read on in two places:
- [Measurement and calibration](../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md) for XCP, parameters and
  the A2L file in AUTOSAR.
- [Calibration and measurement](../../03_ECU-Software-Architecture/11_Basic-Software/15_Calibration-and-Measurement/README.md) for
  the structure in the package.

#### 3. Worked Example

The invented engine is on a test bench at 2,000 rpm. The torque map says 4.0 Nm per mg. The software asks for 160 Nm of
inner torque and injects 160 ÷ 4.0 = 40 mg. The test bench measures 126 Nm at the crankshaft, without auxiliaries. With the
engine losses of 30 Nm this is an inner torque of 156 Nm.

**Correct the map online.**

1. Real conversion: 156 ÷ 40 = 3.9 Nm per mg.
2. The engineer changes the map cell on the working page from 4.0 to 3.9.
3. The next calculation gives 160 ÷ 3.9 = 41.0 mg, and the inner torque is 41.0 × 3.9 = 160 Nm. The bench shows
   130 Nm.
4. A switch back to the reference page gives 40 mg and 126 Nm on the bench again. So the change is the cause.
5. The value 3.9 goes into the new data set.

```mermaid
sequenceDiagram
  participant T as Tool
  participant R as Working page in RAM
  participant S as Torque model
  participant B as Test bench
  S->>R: read map cell
  R-->>S: 4.0 Nm per mg
  S->>B: 40 mg, bench shows 126 Nm
  T->>R: write 3.9
  S->>R: read map cell
  R-->>S: 3.9 Nm per mg
  S->>B: 41 mg, bench shows 130 Nm
```
*The software only reads a constant. It does not know that the constant has changed.*

**Does the measurement fit on the bus?** The engineer records 30 variables of 2 bytes every 10 ms over classic CAN. One
frame carries 8 bytes. One byte identifies the packet, so 7 remain. Three variables fit.

- Frames per sample: 30 ÷ 3 = 10. Frames per second: 10 × 100 = 1,000.
- With about 125 bits per frame: 125,000 bits per second.
- On a bus with 500 kbit/s this is 25 %.

A fourfold number of variables would fill the bus. Then the engineer needs a slower raster, a faster bus or a probe.

#### 4. Elsewhere

| Way | Strength | Limit |
|---|---|---|
| XCP over a bus | Uses an existing connection | Bus load, run time in the ECU |
| Probe on the controller | Very fast, little load on the software | Needs a prepared ECU |
| Debugger | Sees everything | May stop the core, which is no option on a running engine |
| UDS "read data by identifier" | Works in every vehicle | Only data that somebody planned before |

**Related**
- [XCP](../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md) and [UDS and OBD](../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)
- [I/O hardware abstraction and complex drivers](../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
