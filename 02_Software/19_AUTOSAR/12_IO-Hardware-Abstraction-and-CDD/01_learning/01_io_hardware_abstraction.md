---
id: ar-io-hardware-abstraction-and-cdd-n-01-io-hardware-abstraction
title: IO hardware abstraction
kind: concept
packages: [NeoIoSrv, NeoIoExtDev, NeoElDev, Mcal, NeoDSMApl, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "1, 5.1.2, 5.2, 7.1.2, 7.2.1, 7.2.2, 7.3.2.1, 7.3.2.2, 7.4.2, 7.5.2.4, 7.10.2.1" }
  code:
    - { package: Mcal, path: "Mcal/neo_IoMcuAdc" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigAdc" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigIfAdapt" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev" }
    - { package: NeoElDev, path: "NeoElDev" }
    - { package: NeoDSMApl, path: "NeoDSMApl" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
    - { package: configuration_output, path: "_neoout/neo_IoMcuAdc_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_IoSigAdc_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_IoSigAdc_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
status: draft
---

# Cornell Notes

## Topic: IO hardware abstraction

### Cue Column
- What is an ECU signal, and why does it not name a pin or an ADC channel?
- Why does AUTOSAR give no C functions for this layer?
- What does it mean that the signal ports of the reference package have no connector?
- How old can the battery voltage be when the application reads it?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Software component<br/>wants a pressure"] -->|"port"| R["RTE"]
  R --> I["IO hardware abstraction<br/>one port per ECU signal"]
  I --> M["MCAL drivers<br/>ADC, DIO, PWM, ICU, OCU"]
  I --> E["Drivers for external chips"]
  E --> S["SPI driver"]
  M --> P["Pins of the microcontroller"]
  S --> X["Pins of another chip"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef rte fill:#ffe4b3,color:#4a3410
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class A app
  class R rte
  class I,E ecu
  class M,S,P,X mcal
```
*The layering in the standard. The component names a signal. Only the layers below know the chip and the pin.*

The IO hardware abstraction (IoHwAb) belongs to the ECU abstraction layer. It connects the signals
of one ECU to the drivers. A component can then read a value without knowing the driver or its units (1).

An **ECU signal** stands for one electrical signal at the ECU pins (7.2.2). If a new board moves the
signal to another channel, IoHwAb changes and the component stays the same.

IoHwAb is special among the basic software parts:

| Property | Meaning |
|---|---|
| Guideline only | The specification defines no C functions. IoHwAb can be one module or several (1). |
| ECU specific | It is integration code. It depends on the circuit of one ECU (7.1.2). |
| AUTOSAR interfaces | Its ports are not standardized, because they depend on the signal chain (7.2.1). |
| A component type of its own | It is described as `EcuAbstractionSwComponentType` (7.4.2). |

##### Quality of a signal

Two attributes describe what a component can expect:

- **Filtering or debouncing** applies to input signals. It cleans the raw value (7.3.2.1).
- **Age** is a maximum time. For an input it limits how old the value may be. For an output it limits
  the delay until the pin changes (7.3.2.2).

##### What stays outside

IoHwAb may switch off an output when it detects a short circuit. It must not decide how to recover.
That decision belongs to the responsible component (7.1.2).

#### 2. In the Reference Package

There is no module with the name IoHwAb. The package `NeoIoSrv` plays this role. It has 19 modules:
13 for signals (`neo_IoSig…`) and 6 for the diagnosis of outputs (`neo_IoDiag…`). A second layer sits on top.
The device encapsulation, for example `NeoElDev`, turns a pin voltage into a physical value.

```mermaid
flowchart TB
  C["Application"] -->|"reads a global message"| D["Device driver<br/>in NeoElDev"]
  D -->|"C call"| S["Analog signal service<br/>in NeoIoSrv"]
  P["43 ports described in ARXML"] -.-|"same module"| S
  N["No connector uses the ports"] -.- P
  S -->|"function pointer"| M["Result buffer module<br/>in Mcal"]
  S -->|"function pointer"| X["Empty device<br/>for 7 signals not fitted"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  classDef note fill:#e0e0e0,color:#222222
  class C app
  class D,S,X ecu
  class M mcal
  class P,N note
```
*Reading an analog input. The described ports exist, but the calls take another way.*

##### Described as components, used as C functions

Twelve of the modules are described with the component type of the standard and placed in the
top-level composition. The analog module offers 43 ports, one per configured signal. That fits
the advice in 7.10.2.1.

However, no connector in any ARXML file of the package refers to these twelve components. An RTE generator only
considers connected ports (7.4.2), and the generated RTE indeed contains no call to these services. Software calls them directly in C.
A search finds the analog read call in 64 C files: 46 generated files and 18 files in seven packages.
Three more files, in `NeoIoExtDev`, contain the call too, but no device is configured for them.

| Topic | R19-11 | Reference package |
|---|---|---|
| Access from above | Only through ports (7.4.2) | Direct C calls and global messages |
| Component type | ECU abstraction | The same type, but without connectors |
| Pin voltage to physical value | Hidden from the component (1) | In two steps: signal service, then device driver |
| Initialization | Only by the ECU state manager (7.5.2.4) | The same: the analog modules are in its startup list |

##### Two details of the analog service

- The service finds the driver through a table with three entries. Two are variants of the microcontroller
  ADC. The third is an empty device for signals that are not fitted: it always answers 0 V and "OK". The table
  could also hold an external chip, but none is configured for analog signals.
- All 64 files read through a small compatibility layer, `neo_IoSigIfAdapt`. It ignores the error code of
  the service. After an error the caller receives 0, which looks like a real 0 V. Each reader needs
  its own check, such as the range check in part 3.

#### 3. Worked Example

We follow the battery voltage from the pin to the application.

![Four steps of the battery voltage from the ADC result to the application](assets/01_io_hardware_abstraction-battery-voltage.svg)
*The same signal at four stations. The raw value 2048 and the divider factor 5.6 are made up for this example, so the voltages that follow from them are too.*

1. **ADC hardware.** A hardware trigger starts the conversion of a group of 32 signals. The results have 12 bits.
   An interrupt on core 3 copies them to a RAM buffer. We assume the raw value 2048.
2. **Result buffer module, in `Mcal`.** It scales the raw value to a ratio between 0 and 32767, which
   does not depend on the ADC resolution. For 2048 the ratio is 16388.
3. **Signal service, in `NeoIoSrv`.** It multiplies by the reference of 5 V. One digit is 0.2 mV:

$$16388 \cdot 25000 / 32768 = 12503 \text{ digits} = 2.5006\ \text{V at the pin}$$

4. **Device driver, in `NeoElDev`.** It stores one sample in every run of the 1 ms task on core 1.
   Steps 2 and 3 run inside this read call. The 10 ms task on core 2 takes the last ten samples and picks the
   fifth largest. A single spike has little effect. A curve then converts pin voltage to battery voltage.
   Its real values are not used here; we assume a straight line with the factor 5.6:

$$2.5006\ \text{V} \cdot 5.6 = 14.00\ \text{V} = 700 \text{ digits of } 20\ \text{mV}$$

5. **Range check.** The same function checks if the pin voltage is below 0.4 V or above 4.6 V. If so, it
   marks the signal quality as invalid at once and sends the fault to a debouncing step. 2.5 V is fine.
6. **Application, in `NeoDSMApl`.** A 100 ms task on core 0 reads the global message. It checks
   if the voltage is too low or too high for a reliable fault detection. The low limit is 9.02 V, with
   a return at 9.26 V. The high limit is 18.5 V, with a return at 18.0 V. At 14.00 V nothing happens.

##### How old is the value?

Assume that the battery voltage drops suddenly. The fifth largest of ten samples becomes low when
six samples are low. This takes up to 6 ms. The value can then wait 10 ms for the filter task and 100 ms for
the application task:

$$6 + 10 + 100 = 116\ \text{ms}$$

This is an upper bound for the tasks. The ADC trigger period and the run times come on top. The largest
part comes from the reader, so an age attribute for the IO layer alone would not show it. All limits and
filter settings above are initial values in the software. A calibration can change them.

#### 4. Elsewhere

A project that follows the standard closely connects the ports. The component then calls the RTE,
and the RTE calls IoHwAb. This costs a call layer, but every dependency is visible in the model.
In a very small ECU, one hand-written file with a read and a write function per signal can be enough.

**Related**
- [02 · Complex driver rules](02_complex_driver_rules.md), for hardware that this layer cannot serve
- [Component types](../../03_Software-Components-and-VFB/01_learning/02_component_types.md)
- [Compositions and connectors](../../03_Software-Components-and-VFB/01_learning/08_compositions_and_connectors.md)
- [Standardized and abstract interfaces](../../01_Layered-Architecture/01_learning/03_standardized_vs_abstract_interfaces.md)
- [Reference package · IO services](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/11_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
