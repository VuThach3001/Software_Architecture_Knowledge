---
id: ar-mcal-n-07-flash-and-other-drivers
title: Flash and other drivers
kind: concept
packages: [Mcal, Mem, NeoCanStack, NeoLinStack, NeoFrStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FlashDriver, section: "1" }
    - { release: R19-11, document: SWS_EEPROMDriver, section: "1" }
    - { release: R19-11, document: SWS_OCUDriver, section: "1" }
    - { release: R19-11, document: SWS_RAMTest, section: "1" }
    - { release: R19-11, document: SWS_CoreTest, section: "1" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "pages oiu42, 21112" }
  code:
    - { package: Mem, path: "Mem/Fls" }
    - { package: configuration_output, path: "_neoout/Can.c" }
    - { package: NeoLinStack, path: "NeoLinStack/Lin/Lin.c" }
    - { package: NeoFrStack, path: "NeoFrStack/Fr/Fr.c" }
    - { package: Mcal, path: "Mcal/neo_Msc" }
    - { package: Mcal, path: "Mcal/neo_Dma" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: Flash and other drivers

### Cue Column
- Which MCAL drivers do not live in the `Mcal` folder?
- What is the difference between a foreground and a background test?
- Why use a special serial link when SPI already exists?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph UP["Upper module"]
    FEE["Fee"]
    CIF["CanIf, LinIf, FrIf"]
    SAFE["Safety software"]
  end
  FEE --> FLS["Fls<br/>flash"]
  CIF --> BUS["Can, Lin, Fr<br/>vehicle buses"]
  SAFE --> TST["RamTst, CorTst<br/>self-tests"]
  FLS --> HW["Microcontroller"]
  BUS --> HW
  TST --> HW
  classDef mcal fill:#ffd6d6,color:#512321
  class FLS,BUS,TST mcal
```
*The other MCAL drivers usually have one upper module that uses them.*

The I/O drivers of the earlier notes serve many users. The drivers here mostly serve one stack.
That is why their source code often lies beside that stack.

| Driver | Job | Usual user |
|---|---|---|
| **Fls** | Read, write and erase flash | Fee |
| **Eep** | Read, write and erase an EEPROM | Ea |
| **Can, Lin, Fr, Eth** | Send and receive frames on a vehicle bus | CanIf, LinIf, FrIf, EthIf |
| **Ocu** | Act when a counter reaches a threshold | Complex drivers, I/O abstraction |
| **RamTst** | Test the RAM cells | Safety software |
| **CorTst** | Test registers and logic of a core | Safety software |

Two groups need a short explanation.

**Ocu** (output compare unit) compares a running counter with a threshold. On a match it can call a
notification, change a pin, or start an ADC or DMA (SWS_OCUDriver 1). Pwm repeats a
pattern. Ocu reacts to single points in time.

**Test drivers** look for broken hardware, not for software errors. RamTst can run as a
**foreground** test, which finishes in one call, or as a **background** test, which does a small
part in each cycle (SWS_RAMTest 1). CorTst checks parts such as the arithmetic unit
(SWS_CoreTest 1).

A module of the layer is optional. An ECU without Ethernet has no Eth driver. If the standard has
no driver for a peripheral, a complex driver or a vendor extension takes the job.

#### 2. In the Reference Package

**The MCAL layer is larger than the `Mcal` folder.** Four more standard drivers lie elsewhere. The driver list of the
state manager initialises them together with the others:

| Driver | Where the code is | Depth |
|---|---|---|
| Fls | `Mem/Fls` and generated `Fls.c` | [Flash driver](../../09_Memory-Stack/01_learning/05_flash_driver.md) |
| Can | Generated `_neoout/Can.c` | [CAN driver and transceiver](../../08_Communication-Stack/01_learning/05_can_driver_and_transceiver.md) |
| Lin | `NeoLinStack/Lin` | [LIN stack](../../08_Communication-Stack/01_learning/10_lin_stack.md) |
| Fr | `NeoFrStack/Fr` | [FlexRay stack](../../08_Communication-Stack/01_learning/11_flexray_stack.md) |

A search for the init functions and generated files of Ocu, Eth and Eep found no standard driver. One name
misleads: there is an `Eep.h`, and the driver list calls an `Eep` function. Both belong to an adapter that keeps
old EEPROM-style calls alive on top of Fee. The jobs, where they exist, are done elsewhere:

| Standard idea | In the reference package |
|---|---|
| Ocu | The timer module driver `neo_Gtm` |
| Eep | Only the adapter has the name. The data goes to flash through Fee. |

**Test drivers are a topic of the safety software.** Such a test needs more than one driver, and a failure must
reach the error handling. This note explains only the idea in part 1. It makes no statement about the tests of a
particular build. The general rule for a review: look for the *function* and not only for the standard module name,
because a project may place it in another package.

**Two vendor drivers do work that has no standard module at all.**

`neo_Dma` manages the data mover. A user asks for a channel by name in its own configuration file, and the generator
collects all requests. The **invented** electric drive of [note 01](01_mcal_overview.md) uses 10 channels:

| User (invented) | Channels |
|---|---|
| Two SPI units, each with a send and a receive channel | 4 |
| Buffers of a data logger | 4 |
| Motor current from the ADC | 1 |
| Display | 1 |

Without a central owner, two of these drivers could take the same channel.

`neo_Msc` drives the **microsecond channel**, a fast serial link to the power-stage chips. It
sends switching bits and commands on the same line. A switching bit can be the output of a PWM channel. Such a signal
needs no pin of its own. It travels as one bit on this link.

#### 3. Worked Example

Why not send the switching bits by SPI? Compare the time for one update. All numbers here are invented.

1. One frame on the link has 46 bits plus a pause of 4 bits, so 50 bits.
2. The project asks for 25 Mbit/s. The source clock is 80 MHz, and only whole dividers are possible.
   $80 / 25 = 3.2$, so the divider is 4 and the real speed is $80 / 4 = 20$ Mbit/s.
3. Time per frame: $50 / 20 = 2.5$ µs.
4. One 16-bit SPI word at 2 Mbit/s takes 8 µs, and software must request each transfer.

The driver starts the data frames once, during its init. The hardware then repeats them (to verify
in the hardware manual). A bit that changes just after a frame has started waits for the next one. In the worst
case it arrives two frame times later: $2 \times 2.5 = 5$ µs.

Is that good enough? For a PWM with a period of 1,000 µs, 5 µs is 0.5 %. For a pulse of
200 µs it is already 2.5 %. The link suits slow actuators. A signal that needs an exact edge
gets its own pin.

#### 4. Elsewhere

A body or comfort ECU may have no FlexRay and no serial power-stage link, but an Ethernet driver
instead. An external EEPROM is a common alternative to flash emulation: the Eep driver then sits on
top of Spi. Writing is slower, but one value can be changed without the flash bookkeeping of Fee.

**Related**
- [01 · MCAL overview](01_mcal_overview.md)
- [05 · SPI handler driver](05_spi_handler_driver.md)
- [Flash driver](../../09_Memory-Stack/01_learning/05_flash_driver.md)
- [DMA](../../../03_Microcontrollers/07_DMA/README.md)
- [Complex drivers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/12_Complex-Drivers/README.md)
- [Safety software](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
