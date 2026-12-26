---
id: ar-mcal-n-02-mcu-port-dio
title: MCU port DIO
kind: concept
packages: [Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_MCUDriver, section: "1, 5.1, 8.3.1, 8.3.3, 8.3.6, 8.3.8" }
    - { release: R19-11, document: SWS_PortDriver, section: "1, 7.1.2, 8.3.1, 8.3.2, 8.3.3, 8.3.5" }
    - { release: R19-11, document: SWS_DIODriver, section: "1, 7.2, 7.5.2, 8.3.1" }
  code:
    - { package: Mcal, path: "Mcal/Mcu/Mcu.c" }
    - { package: Mcal, path: "Mcal/Mcu/Mcu.h" }
    - { package: Mcal, path: "Mcal/Port/Port.h" }
    - { package: Mcal, path: "Mcal/Dio/Dio.c" }
    - { package: Mcal, path: "Mcal/Dio/Dio_WriteChannel.c" }
    - { package: configuration_output, path: "_neoout/Mcu_Report.txt" }
    - { package: configuration_output, path: "_neoout/Port_Report.txt" }
    - { package: configuration_output, path: "_neoout/Dio_Report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: MCU port DIO

### Cue Column
- Which of the three drivers decides what a pin does?
- Why does the order of two register writes matter at start-up?
- Who really sets the clocks in the reference package?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Mcu<br/>clock, reset"] --> P["Port<br/>What is this pin for?"]
  P --> D["Dio<br/>Read or write its level"]
  P --> X["Adc, Pwm, Spi, Can<br/>own the pin's function"]
  classDef mcal fill:#ffd6d6,color:#512321
  class M,P,D,X mcal
```
*Clock first, then pin function, then use. Dio is only one of many users of a pin.*

These three drivers form the ground floor of the MCAL. Almost everything else depends on them.

| Driver | Owns | Typical calls |
|---|---|---|
| **Mcu** | Clocks, PLL, low-power modes, RAM sections, reset | `Mcu_InitClock`, `Mcu_GetResetReason`, `Mcu_PerformReset` |
| **Port** | The function, direction and electrical settings of every pin | `Port_Init`, `Port_SetPinMode` |
| **Dio** | The level of digital pins | `Dio_ReadChannel`, `Dio_WriteChannel` |

A PLL (phase-locked loop) turns the slow crystal clock into the fast core clock. It needs time to
lock. The standard sequence is therefore `Mcu_Init`, `Mcu_InitClock`, wait until the PLL reports
lock, then `Mcu_DistributePllClock`. `Mcu_InitClock` returns before the lock (SWS_MCUDriver 8.3.3).

**Port and Dio are separate on purpose.** One pin can carry a digital level, a PWM output or a
bus signal. Port makes that choice once, for the whole chip. Dio only reads and writes levels.
In R19-11 Dio has no init function: its hardware is initialised by Port (SWS_DIODriver 7.2).

Dio offers three views of the same pins:

| View | Meaning |
|---|---|
| Channel | One pin |
| Port | All pins of one hardware port, read or written together |
| Channel group | Neighbouring pins in one port |

Port must also give unused pins a defined state (SWS_PortDriver 7.1.2). An open input can pick up
noise and waste current.

#### 2. In the Reference Package

**Mcu is thin.** `Mcu_Init` checks the pointer and stores it. It does not touch a clock register.
The boot control has already set the clocks. The report still lists the frequencies of the
cores, the timer module, DMA and SPI, because AUTOSAR makes Mcu responsible for them.

Such a report describes a **clock tree**. An example with invented values: a crystal gives 10 MHz, and the
PLL multiplies it by 30. The cores then run at 300 MHz. A divider of 3 gives 100 MHz for the timers, and a
divider of 6 gives 50 MHz for SPI. Every tick time and every baud rate in the later notes starts at such a branch.

| Service | R19-11 | Reference package |
|---|---|---|
| `Mcu_Init` | Yes | Yes, stores the configuration |
| `Mcu_GetResetReason`, `Mcu_PerformReset` | Yes | Yes, mapped to `neo_Reset_GetResetReason` and `neo_ResetRequest` |
| `Mcu_InitClock`, `Mcu_DistributePllClock` | Yes | Not found |
| `Mcu_SetMode`, `Mcu_InitRamSection` | Yes | Not found |

**Port has the largest table.** It has one entry for each pin signal. A pin can carry two signals, for example a
timer output that is also read back. The table below is a separate **invented** example, a small board with 40 pin signals:

| Pin function | Signals (invented) |
|---|---|
| Analogue inputs | 12 |
| Timer outputs and inputs | 12 |
| Digital outputs and inputs | 8 |
| SPI | 6 |
| CAN | 2 |
| **Sum** | **40** |

Only 8 of the 40 signals, or 20 %, are plain digital. This is typical: most pins of an ECU belong to a peripheral.
So Dio needs few channels, but Port must know every pin.

A pin keeps its function unless the configuration allows a change at run time. `Port_SetPinMode` on any other pin
reports a development error. `Port_SetPinDirection` and `Port_RefreshPortDirection` were not found in the package.

**Dio is small and slightly different from the standard.** It offers `Dio_ReadChannel`, `Dio_WriteChannel` and `Dio_ReadPort`.
Port write and channel groups were not found. It does have a `Dio_Init`, which R19-11 does not
define. The function stores a post-build configuration pointer. Every read and write checks that
pointer first. On an error, a read returns low, as SWS_DIODriver 7.5.2 asks.

#### 3. Worked Example

An output pin enables a power stage. The enable is **active low**: level 0 switches the stage on.
The stage must stay off during start-up, so the configured initial level is 1. Assume the output
data register holds 0 after reset.

| Step | Wrong order | Right order |
|---|---|---|
| Before | Pin is an input, a pull-up holds 1 | Same |
| First write | Direction = output | Data register = 1 |
| Pin now | Drives **0**: the stage is on | Still an input, still 1 |
| Second write | Data register = 1 | Direction = output |
| Pin now | 1 | 1, never went low |

The wrong order gives a short pulse. A scope may miss it, but a fast power stage may not.
The standard demands the right order in `Port_Init` (SWS_PortDriver 8.3.1). The package follows
it: it writes the output data first, and only then the pad settings.

#### 4. Elsewhere

On a small microcontroller, start-up code sets a safe default clock, and `Mcu_InitClock` switches to
the PLL. Without AUTOSAR, vendor libraries often join Port and Dio in one GPIO module. That is
shorter to write. The price is that any module can change a pin's function at any time, and nobody
has the complete pin list.

**Related**
- [01 · MCAL overview](01_mcal_overview.md)
- [03 · ADC](03_adc.md)
- [GPIO](../../../03_Microcontrollers/01_GPIO/README.md)
- [Clock management](../../../03_Microcontrollers/08_Clock-Management/README.md)
- [Reset reasons](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/05_reset_reasons.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
