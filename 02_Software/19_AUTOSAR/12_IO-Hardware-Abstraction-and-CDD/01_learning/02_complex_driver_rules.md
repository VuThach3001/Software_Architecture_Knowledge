---
id: ar-io-hardware-abstraction-and-cdd-n-02-complex-driver-rules
title: Complex driver rules
kind: concept
packages: [NeoEpm, NeoInjVlv, NeoDosCpt, NeoESVlv, NeoCDShdG, NeoESC, NeoSftyHw, NeoFieDataMngt, Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.11" }
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5, 6.2, 6.3.1, 6.4, 7.3, 7.3.1, 7.3.2, 7.3.3, 7.3.8, 7.3.9, 7.4" }
  code:
    - { package: NeoEpm, path: "NeoEpm" }
    - { package: NeoInjVlv, path: "NeoInjVlv" }
    - { package: NeoDosCpt, path: "NeoDosCpt" }
    - { package: NeoESVlv, path: "NeoESVlv" }
    - { package: NeoCDShdG, path: "NeoCDShdG" }
    - { package: NeoESC, path: "NeoESC" }
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt" }
    - { package: Mcal, path: "Mcal/neo_Gtm" }
    - { package: NeoConf, path: "NeoConf/NeoConfAr" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Component_SWCD.arxml" }
status: draft
---

# Cornell Notes

## Topic: Complex driver rules

### Cue Column
- Which three reasons justify a complex driver?
- What may a complex driver do that a software component may not?
- How do the complex drivers of the reference package reach the RTE?
- Why is a task that polls every 1 ms too slow for an engine position signal?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  SWC["Software components"] <--> RTE["RTE"]
  RTE <-->|"AUTOSAR ports"| CDD["Complex driver"]
  CDD <-->|"standard functions,<br/>only if offered"| BSW["Standard modules<br/>NvM, EcuM, Dem, Det"]
  CDD -->|"preferred"| MCAL["MCAL drivers"]
  CDD ==>|"allowed for special needs"| HW["Microcontroller hardware"]
  MCAL --> HW
  classDef app fill:#cfe8ff,color:#152f43
  classDef rte fill:#ffe4b3,color:#4a3410
  classDef svc fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef mcal fill:#ffd6d6,color:#512321
  class SWC app
  class RTE rte
  class BSW svc
  class CDD cdd
  class MCAL,HW mcal
```
*A complex driver spans all layers from the RTE to the hardware. The thick arrow is its special right.*

A **complex driver** (CDD, complex device driver) is a module that AUTOSAR does not standardize. It may
use AUTOSAR interfaces and the functions of standard modules. It may also access the hardware directly (5).

There are three good reasons for one (5):

1. **Function and timing.** Complex sensors and actuators need special interrupts or peripherals.
2. **New technology.** A new protocol or service has no standard module yet.
3. **Migration.** Older software moves into the AUTOSAR architecture step by step.

Freedom inside does not mean freedom at the borders. The guideline gives rules for each neighbour:

| Neighbour | Rule | Section |
|---|---|---|
| Hardware | Use the MCAL if it manages the resource and no special need, such as real time, speaks against it | 7.3.1 |
| Standard modules | Call only functions that are offered for it, and respect re-entrancy | 7.3 |
| EcuM and BswM | Only they call the init and de-init functions | 7.3.2 |
| NvM | The only way to the standard memory stack | 7.3.3 |
| Det and Dem | Report errors with their standard functions | 7.3.8 |
| OS | Usually only read counters. Scheduling belongs to the BSW Scheduler and the RTE | 7.3.9 |
| Other cores | Cross a core border only inside the module. Reach other modules on the same core or through ports | 7.4 |

A driver that talks to components needs a component description with the type
`ComplexDeviceDriverSwComponentType` (6.4). The guideline also recommends the file name
`CDD_<Module>.c` (6.3.1).

#### 2. In the Reference Package

Five packages form the complex driver layer: engine position (`NeoEpm`), injector valves
(`NeoInjVlv`), dosing (`NeoDosCpt`), solenoid valves (`NeoESVlv`), and a helper library
(`NeoCDShdG`). `NeoESC` starts the tasks that run in step with the engine.

```mermaid
flowchart LR
  H["Timer module"] -->|"interrupt"| E["NeoEpm<br/>complex driver"]
  E -->|"registers"| H
  E -->|"global messages"| A["Most readers"]
  E -->|"global messages"| L["Adapter component<br/>in NeoConf"]
  L -->|"6 ports, RTE"| C["NeoESC"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef rte fill:#ffe4b3,color:#4a3410
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef mcal fill:#ffd6d6,color:#512321
  class A app
  class L rte
  class E,C cdd
  class H mcal
```
*Engine position data leaves the driver in two ways. Only the lower one uses the RTE.*

| Topic | Guideline | Reference package |
|---|---|---|
| File names | `CDD_<Module>` recommended (6.3.1) | Own names in all six packages |
| Component type | Complex driver type (6.4) | Used by one component of `NeoESC`, but by none in the five driver packages. Their functions run in generated components of the type *application* |
| Way to the RTE | Ports of the driver (6.4) | Small adapter components, also of the type *application*. One copies messages of `NeoEpm` to six ports, another serves `NeoInjVlv` with two |
| Hardware access | MCAL preferred (7.3.1) | A non-standard timer library in `Mcal`, plus direct register access |
| Initialization | Only EcuM and BswM (7.3.2) | Partly: some functions are in the EcuM startup list, others run in initialization tasks of the OS |
| Memory | Only NvM (7.3.3) | `NeoEpm` uses NvM, but see below |
| Fault reports | Standard Dem functions (7.3.8) | Functions of the package's own diagnostic system management |

Outside these packages the complex driver type is common. 21 more component types use it, all in the safety
package `NeoSftyHw` and in `NeoFieDataMngt`, which records field data.

##### Standard timer drivers are not used

A search for standard ICU, PWM, SPI and GPT driver calls finds none in the six packages. All five driver
packages use the timer library or the timer registers directly. In `NeoEpm` these are 14 of the 47 C files, in
`NeoESVlv` one of 15.

##### Main functions before the OS starts

After power-on, the error trace of `NeoEpm` reads two NvM blocks before the OS runs. The data access follows
the guideline, because it uses NvM functions (7.3.3). But no task calls the NvM main function at that time.
The init function therefore calls it in a loop until each job is finished. In the same loop it calls the main
function of the memory interface below NvM.

The CDD guideline does not mention main functions. The general BSW specification does: a module must not
call them, only tasks of the BSW Scheduler may (SWS_BSWGeneral 7.1.11). The reason given there is hidden
timing dependencies between modules. Before the OS starts, there is no such task yet. The loop solves
this, but the driver now depends on a layer below NvM.

#### 3. Worked Example

Why does the engine position need a complex driver? We follow one edge of the camshaft sensor.

```mermaid
sequenceDiagram
  participant T as Timer module
  participant I as Interrupt on core 4
  participant Q as Event buffer
  participant S as Engine-synchronous task
  T->>T: edge arrives, time and angle are stored
  T->>I: interrupt request
  I->>T: read edge type, time and angle
  Note over I,S: next two steps only if the event is enabled
  I->>Q: add event with time and angle
  I->>S: activate through NeoESC
```
*The hardware takes the time stamp. The software may start later without losing accuracy.*

Compare three ways to measure the edge at 6000 rpm. The crankshaft then turns

$$6000 \cdot 360° / 60\,000\ \text{ms} = 36°\ \text{per ms}$$

| Method | Time error | Angle error |
|---|---|---|
| A 1 ms task reads the pin | Up to 1 ms | 36° |
| The interrupt reads the clock, 20 µs late (assumed) | 0.02 ms | 0.72° |
| The timer hardware stores the time, 50 ns steps | 0.00005 ms | 0.0018° |

An injection must be placed with an error far below one degree. The first method is useless, and the second one
gets worse when the core is busy. The third one is what `NeoEpm` does. Its interrupt can start 20 µs
or 50 µs late, and the stored time is still the same.

The time stamp alone is not the special part, because a standard ICU driver can also store edge times.
Here, however, the hardware stores the **angle** together with the time, and one event must start a
task that follows the engine. This combination justifies the complex driver.

#### 4. Elsewhere

First check if the MCAL is enough. A wheel speed or a fan speed often works with the ICU driver and
an IO hardware abstraction. A new project would also give the driver its own ports and the complex
driver type. The adapter of the reference package is a typical migration step. The old driver stays unchanged, and
new components already use ports.

**Related**
- [01 · IO hardware abstraction](01_io_hardware_abstraction.md)
- [Layers and module groups](../../01_Layered-Architecture/01_learning/02_layers_and_module_groups.md)
- [BSW distribution on multicore](../../18_Timing-and-Multicore/01_learning/03_bsw_distribution_on_multicore.md)
- [Engine-synchronous tasks](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md)
- [Reference package · Complex drivers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/12_Complex-Drivers/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
