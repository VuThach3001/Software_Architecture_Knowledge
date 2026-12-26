---
id: ecu-asw-application-architecture-n-03-device-encapsulation-layer
title: Device encapsulation layer
kind: concept
packages: [NeoDELib, NeoDASrvLib, NeoDALibEnhd, NeoDEDia, NeoSigQly]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.2, 3.3, 3.4" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "10.2, 10.3, 10.4" }
  code:
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensDd/neodelib_stdsensdd.ct" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensVdLib/neodelib_stdsensvdlib.c" }
    - { package: NeoDELib, path: "NeoDELib/__NeoDASwComps_StdSnsr/neodaswcomps_stdsnsr_swcd.arxml" }
    - { package: NeoDEDia, path: "NeoDEDia/NeoDevLib_TransStage/neodevlib_transstage_r32.c" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_GlbDefn" }
    - { package: NeoConf, path: "NeoConf/NeoDELib/NeoDELib_StdSens" }
status: reviewed
---

# Cornell Notes

## Topic: Device encapsulation layer

### Cue Column
- Which three layers lie between a pin and a value that the application can use?
- What is the difference between a raw, a measured, an estimated and a consolidated value?
- What does the software do when a sensor value cannot be trusted?
- Why is most sensor code generated and not written by hand?
- How does this layer relate to the sensor-actuator component of AUTOSAR?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Pin"] --> IO["IO hardware<br/>abstraction"]
  IO -->|"raw value, e.g. volt"| E["Electrical driver<br/>read, basic filter"]
  E --> D["Device driver<br/>convert to a<br/>physical value"]
  D -->|"measured"| V["Virtual device<br/>decide what<br/>others may use"]
  M["Model"] -->|"estimated"| V
  V -->|"consolidated,<br/>with quality"| F["Functions of<br/>the domains"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class E,D,V,M,F app
  class IO ecu
  class P mcal
```
*A sensor value on its way up. Each layer hides one kind of detail from the layer above.*

**Device encapsulation** hides a sensor or an actuator behind a physical value. A control function wants the
coolant temperature. It should not care if the sensor is analogue or digital, who built it, or
whether it is broken at the moment.

The AUTOSAR design pattern for sensors and actuators uses three layers for this (TR_AIDesignPatternsCatalogue 3.4):

| Layer | Knows | Hides |
|---|---|---|
| Electrical driver | Volt, duty cycle, digital value | The electrical connection |
| Device driver | The characteristic curve of this sensor | The sensor type |
| Virtual device | Model, plausibility, substitute value | Whether the sensor works now |

The pattern has clear names for the values. The **raw value** is electrical. The **measured value** is physical.
The **estimated value** comes from a model. The **consolidated value** is the result that all other functions
use. They can rely on its existence.

An actuator uses the same layers in the other direction: from a wanted position to an electrical output.

#### 2. In the Reference Package

##### Three ways to build a device

| Way | Where | How it is made |
|---|---|---|
| Template framework | `NeoDELib` and its configuration folder | A project lists its devices and the features of each one. A generator writes C code and descriptions |
| AUTOSAR components | `__NeoDASwComps_*` in `NeoDELib` | Compositions in ARXML with optional ports |
| Hand-written components | `_DD` and `_VD` folders in packages such as `NeoTDev` or `NeoAirSnsr` | Normal application components for special devices |

##### The template framework for sensors
The framework cuts the work into stages. Each stage has its own template folder:

| Stage | Task |
|---|---|
| `NeoDELib_StdSensDdRead` | Fetch the raw value, also from a callback of the IO service |
| `NeoDELib_StdSensDd` | Convert it with a curve and run the electrical diagnosis |
| `NeoDELib_StdSensVdMon` | Ask whether the value is plausible |
| `NeoDELib_StdSensVd` | Form the value for the application |

The library function behind the last stage does these steps in a fixed order:

1. Take the measured value, and a model value if one is available.
2. Limit how fast the value may change, if this is wanted.
3. Decide between the measured and a substitute value.
4. Smooth the result with a first-order filter and limit it to a range.
5. Replace it by a test value while a diagnostic tester has control.
6. Write the value and its **signal quality**.

Two kinds of switches choose the features. A **feature constant** removes code at build time with `#if`. A **calibration bit**
switches the remaining code on or off without a new build. [Note 06](06_system_variability_switches.md) compares both kinds.

##### Substitute value and signal quality
A **substitute value** is used when the measured value cannot be trusted. The library
`NeoDevLib_TransStage` in `NeoDEDia` controls the change between the two, and a project configures it for each sensor. A designer
of such a layer has three questions to answer:

| Question | Common answers |
|---|---|
| What replaces the measured value? | A fixed value, a model value or the last valid value |
| How does the output get there, and back? | In one step, or with a ramp |
| What happens before the fault is certain? | This depends on the function. A short disturbance should not cause a jump, but a wrong value should not be used for long |

The receiver sees the reason in the signal quality. The package `NeoSigQly` defines the values, for example `OK`, `FROZEN`,
`MODEL`, `REPLACEMENT` and `INVALID`. So a function can still work with a model value, but skip a learning step that needs
a real measurement.

##### Actuators
`NeoDELib` has two families: one for standard actuators and one for electrically positioned actuators with a position controller. Both have
a coordination stage above the virtual device. It is needed because several functions, and also a tester,
may want to move the same actuator.

Two more packages support the layer. `NeoDASrvLib` has 22 folders with service functions such as noise diagnosis
or offset detection. `NeoDALibEnhd` generates code for functions that exist several times.

##### The design rule for the domains
A function of a domain should get its inputs as messages from device encapsulation. It should not call an IO service or a
driver itself. Then a project can exchange a sensor without touching the function. If a function must be close to a
device, keep the access in one small component.

##### Relation to the AUTOSAR component
AUTOSAR has a special component type for this work: `SensorActuatorSwComponentType`. It has a port to the ECU abstraction and a
port to the application. In general it should be on the same ECU as the hardware abstraction (TPS_SoftwareComponentTemplate 10.3).
Each hardware sensor is coupled to one such component (10.4). Above the RTE only this type may access the ECU abstraction
(TR_AIDesignPatternsCatalogue 3.3).

| Question | AUTOSAR | Reference package |
|---|---|---|
| Layers | Three | The same three, called driver (`Dd`) and virtual device (`Vd`), with a separate read stage |
| Component type | Sensor-actuator component | The ARXML files of `NeoDELib` define 43 application component types and no sensor-actuator type |
| Access to IO | Client-server call through the RTE | Calls from generated code to the IO services, or a callback from them |
| Optional parts | Variation points | Feature constants, and variation points in the newer ARXML parts |

So the structure follows the standard, while the formal type does not. The general side is in
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 3. Worked Example
An invented temperature sensor gives a voltage. Its curve has two points: 1.0 V is 90 °C and 2.0 V is 60 °C. The valid
electrical range is 0.2 V to 4.8 V. The model says 78 °C. The invented design keeps the last
valid value until the fault is confirmed. Then it moves to the model value with a ramp of 2 °C per second.

| Time | Raw | Check | Output | Quality |
|---|---|---|---|---|
| 0 s | 1.5 V | In range | 90 − 0.5 × 30 = **75 °C** | `OK` |
| 1 s | 4.95 V | Above 4.8 V, not yet confirmed | 75 °C, last valid value | `FROZEN` |
| 2 s | 4.95 V | Fault confirmed, ramp starts | 75 °C | `MODEL` |
| 3 s | 4.95 V | Fault present | 77 °C | `MODEL` |
| 3.5 s | 4.95 V | Fault present | **78 °C**, model reached | `MODEL` |

Without the range check, the curve would extrapolate 4.95 V to 90 − 3.95 × 30 = −28.5 °C. A function would believe in a very
cold engine. The ramp needs (78 − 75) / 2 = 1.5 s, so no controller sees a step.

#### 4. Elsewhere

| | Reference package | Linux | Robot Operating System |
|---|---|---|---|
| Layer near the pin | IO services | Bus drivers for I2C and SPI | Driver node |
| Physical value | Device driver stage | `hwmon` or `iio` subsystem | Message with SI units |
| Substitute value | Part of the virtual device | Left to the application | Often a separate fusion node |
| Quality | Separate quality value | Error code on read | Covariance in the message |

Linux reports an error and lets the user decide. An engine cannot stop at every sensor fault, so here
the layer itself always delivers a usable value.

**Related**
- General: [IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md) · [Component types](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/02_component_types.md)
- Specific: [IO Services](../../../11_Basic-Software/11_IO-Services/README.md) · [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md) · [Device encapsulation packages](../../../18_Package-Atlas/08_Device-Encapsulation/README.md)
- This topic: [Domain structure](01_domain_structure.md) · [System variability switches](06_system_variability_switches.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
