---
id: atlas-mcal-n-01-mcal
title: "Mcal — the microcontroller driver package"
kind: package
packages: [Mcal, NeoConf, NeoESM, NeoIoSrv, NeoWdgS, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.1, 5.1.2, 5.1.6" }
  code:
    - { package: Mcal, path: "Mcal" }
    - { package: Mcal, path: "Mcal/neo_Gtm" }
    - { package: Mcal, path: "Mcal/neo_IoMcuAdc" }
    - { package: Mcal, path: "Mcal/neo_IoMcuPwm" }
    - { package: Mcal, path: "Mcal/neo_McalSrv" }
    - { package: NeoConf, path: "NeoConf/Mcal" }
    - { package: NeoConf, path: "NeoConf/NeoIoSrv" }
    - { package: configuration_output, path: "_neoout/Mcu_Cfg_Machine.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: Mcal — the microcontroller driver package

### Cue Column
- Which folders of `Mcal` implement an AUTOSAR driver, and which are additions?
- Where do you look first: the driver folder, `NeoConf/Mcal` or `_neoout`?
- Which on-chip drivers are not in this package?
- Who starts the drivers, and who calls them later?
- Where is the PWM channel of an I/O signal configured?

### Notes Section

#### 1. Essence
The microcontroller abstraction layer is the lowest software layer. Its drivers access the on-chip
peripherals and offer a standard API to the layers above. AUTOSAR fixes the API in one specification
per driver, and the naming of the files in SWS_BSWGeneral 5.1. It has no driver for some hardware, such as a DMA controller, so
suppliers add their own. General topic:
[MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md).

#### 2. In the Reference Package

##### Purpose
`Mcal` holds the drivers of the microcontroller: nine AUTOSAR drivers and a larger group of extra
drivers for hardware that the standard does not cover. It also holds thin adapters that connect the
drivers to the I/O services. One source tree supports two microcontroller families.

##### Position
Cluster *MCAL*, layer: mcal. Only the hardware is below it. The I/O services reach the drivers
through the adapters. Complex drivers may use the timer module and the DMA directly.

```mermaid
flowchart TB
    STARTUP["NeoESM: startup lists"] -->|"init"| STD
    IOS["NeoIoSrv: I/O signals"] --> ADP["neo_IoMcu*: adapters"]
    ADP --> STD["Standard drivers<br/>Adc, Dio, Icu, Pwm, Port, Spi, Mcu"]
    WIF["NeoWdgS: watchdog interface"] --> WDG["Wdg"]
    CDD["Complex drivers"] --> SHR["Shared hardware<br/>neo_Gtm, neo_Dma"]
    STD --> SHR
    STD --> HW["Peripherals"]
    SHR --> HW
    WDG --> HW
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef mcal fill:#ffd6d6,color:#512321
    classDef cdd fill:#fff3b0,color:#4a3d00
    class STARTUP,WIF svc
    class IOS ecu
    class ADP,STD,SHR,WDG mcal
    class CDD cdd
```
*Follow the arrows into the shared hardware: standard drivers and complex drivers meet at the timer module and the DMA.*

##### Folder tree
| Group | Module folders | What it is |
|---|---|---|
| Microcontroller and time | `Mcu`, `Gpt` | AUTOSAR drivers for clock data, the system timer and timer channels |
| Pins and signals | `Port`, `Dio`, `Adc`, `Icu`, `Pwm` | AUTOSAR drivers for pin set-up, levels, analog input, signal measurement and pulse output |
| On-board bus | `Spi` | AUTOSAR driver for serial transfers to other chips on the board |
| Supervision | `Wdg` | AUTOSAR watchdog driver: shared code plus generated instance files |
| Shared hardware | `neo_Gtm`, `neo_Dma` | Extra drivers. They hand out timer and DMA channels to other modules |
| Protection and errors | `neo_Mpu`, `neo_Emm` | Extra drivers for the memory protection unit and the error management module of the chip |
| Extra peripherals | `neo_AdcDs`, `neo_Msc`, `neo_C2c`, `neo_I2C` | Extra drivers: delta-sigma converter, serial link to the power stages, chip-to-chip link, I2C bus |
| Calculation units | `neo_Amu`, `neo_Dfa`, `neo_Acp` | Extra drivers for hardware that calculates beside the CPU: model evaluation, signal transforms, auxiliary processors |
| Adapters | `neo_IoMcuAdc`, `neo_IoMcuDio`, `neo_IoMcuIcu`, `neo_IoMcuPwm`, `neo_IoMcuSpi` | Extra layer. It creates driver channels for the signals of the I/O services and, for most drivers, passes the calls on |
| Helpers | `neo_Reg`, `neo_McalSrv`, `neo_McalAdapt` | Register headers, generator classes shared by the drivers, short names for time conversions |
| Metadata | `__Mcal` | Description of the package, no code |

The package holds what a project *can* use. The configuration decides which drivers and channels
an ECU really gets.

##### Files by role
A driver `X` repeats the same pattern:

| File | Role |
|---|---|
| `X.c`, `X.h`, `X_Types.h` | API and types for all devices |
| `X_Prv*.h` | Private data, not for other modules |
| Files with the name of a family (`<Device>`) | Register access for that family. A macro empties the files of the other one |
| `X_Vecu.c` | Stand-in when the ECU is simulated on a PC |
| `X_EcucParamDef_confrules.arxml`, `X_BSWMD.arxml`, `X_NEOBAM.arxml` | Parameter definition, module description, build actions |
| Java classes and `templates/*.ftl` | The generator of this driver |

Not every folder has every file. `neo_IoMcuSpi`, for example, only defines parameters.

##### Configuration and generated output
- **Values:** `NeoConf/Mcal/<Module>/`, mostly one values file per driver.
- **Locks:** `X_Cfg_SchM.h` in the same folder. The project writes these lock functions by hand.
- **Channels of I/O signals:** these are usually not entered in the values file of the driver. The signal is
  described in `NeoConf/NeoIoSrv`. If it is connected to the microcontroller, the forward step of the
  signal service hands it to the adapter. The adapter's own forward step then creates the Adc, Dio, Icu or
  Pwm channel. For Dio, Icu and Pwm it also creates the Port pin.
- **Channels for other modules:** a user of a timer or DMA channel asks for it in a values file of
  its own, usually outside `NeoConf/Mcal`. The generators of `neo_Gtm` and `neo_Dma` collect the requests.
- **Output:** `_neoout`. Expect `X_Cfg.h` with the switches, `X_PBcfg.c` with the tables and
  `X_Report.txt` with a readable summary.
- **Device selection:** one parameter of `Mcu` names the chip. The result is
  `_neoout/Mcu_Cfg_Machine.h`, and the generators of the other drivers use the same choice.

To find out where a signal is connected, start with the report and not with the C code.

##### Interfaces in and out
- **In:** init calls from the generated lists of the ECU state manager. After that, calls from the
  adapters, from the watchdog interface in `NeoWdgS` and from complex drivers.
- **Out:** notifications to the user when a conversion, transfer or edge is done, and register
  accesses.
- **Elsewhere:** the drivers for CAN, LIN and FlexRay lie in `NeoCanStack`, `NeoLinStack` and
  `NeoFrStack`. The flash driver lies in `Mem`. A search in `Mcal` alone misses them.

##### Scheduling
Most driver code runs in an interrupt or inside the call of its user. Some drivers also have entries in
the process schedule, for example the switch of `Spi` from polling to interrupts at start-up.
Which core handles a DMA interrupt follows from the channel number.

##### AUTOSAR mapping
| AUTOSAR module | In the package |
|---|---|
| Adc, Dio, Gpt, Icu, Mcu, Port, Pwm, Spi, Wdg | Folder of the same name |
| Can, Lin, Fr, Fls | In the package of their stack. The folder of the CAN driver is `NeoCanStack/neo_Can` |
| None | All `neo_` folders |

##### Related topics
- [MCAL in detail](../../../11_Basic-Software/10_MCAL/README.md): file pattern, each driver, timer module, DMA
- [I/O services](../../../11_Basic-Software/11_IO-Services/README.md): the layer above the adapters
- [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): the other users of timer and DMA
- [Startup and shutdown](../../../08_Startup-and-Shutdown/README.md): when the init functions run
- [Configuration process](../../../03_Configuration-Process/README.md): how values become tables

#### 4. Elsewhere
Zephyr has a similar layer without AUTOSAR. Each driver type, such as UART or SPI, has a generic API that
does not depend on the chip, and the devicetree supplies hardware data such as register addresses
([Zephyr device driver model](https://docs.zephyrproject.org/latest/kernel/drivers/index.html)). Some chip
makers sell or supply an AUTOSAR MCAL for their own devices.

### Summary Section
<!-- Written by me, from memory, after practising. -->
