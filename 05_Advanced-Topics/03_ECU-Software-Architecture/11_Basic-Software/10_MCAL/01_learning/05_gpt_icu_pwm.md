---
id: ecu-bsw-mcal-n-05-gpt-icu-pwm
title: GPT ICU PWM
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_PWMDriver, section: "7.2, 7.7, 8.3.3" }
    - { release: R19-11, document: SWS_ICUDriver, section: "8.3.11, 8.3.22, 8.3.23" }
  code:
    - { package: Mcal, path: "Mcal/Pwm" }
    - { package: Mcal, path: "Mcal/Icu" }
    - { package: Mcal, path: "Mcal/Gpt" }
    - { package: NeoConf, path: "NeoConf/NeoIoSrv" }
    - { package: configuration_output, path: "_neoout/Pwm_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/Pwm_Report.txt" }
    - { package: configuration_output, path: "_neoout/Icu_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_Gtm_PBcfg.h" }
status: draft
---

# Cornell Notes

## Topic: GPT ICU PWM

### Cue Column
- Who sets the period of a PWM channel for the first time?
- Why can a new duty never cut a pulse in half?
- Where do most PWM signals of this ECU leave the microcontroller?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  IO["I/O service values<br/>signal, period, timer channel"] --> PG["Pwm generator"]
  PG -->|"forward step"| GG["neo_Gtm generator"]
  PG -->|"generate step"| PT["Pwm table"]
  GG --> GT["Timer channel table"]
  GT --> GI["neo_Gtm_Init<br/>loads the channel"]
  PT --> PI["Pwm_Init<br/>switches it on"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  class PG,GG,PT,GT,GI,PI mcal
  class IO ecu
```
*Pwm owns the signal, `neo_Gtm` owns the channel. The generator connects them.*

The jobs of the three drivers, the duty format and the measuring modes are in the general topic, see
[MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md). The short version: Pwm drives,
Icu measures, Gpt is not configured here. This note shows how thin standard drivers sit on
a large timer module.

#### 2. In the Reference Package

**The generated tables hold the link.** For every PWM signal the Pwm table has two rows: one with
AUTOSAR data (class, polarity, start period, callback) and one with three hardware facts:

| Column | Meaning |
|---|---|
| Timer kind | 16-bit or 24-bit output channel |
| Channel ID | A name from the enum of `neo_Gtm`, not a module number |
| Tick time | Nanoseconds per count, for conversions |

Module and channel number are not in the table. The driver asks `neo_Gtm` each time: "where is
this ID?" The answer comes from the timer table. If the project moves a signal to another channel,
only the timer table changes.

Of the 23 PWM channels, 20 use the 16-bit kind and three the 24-bit kind.

**The init work is divided.** Pwm sends the start values of each channel to the configuration of
`neo_Gtm` in the forward step. So:

1. `neo_Gtm_Init` writes clock, first period and duty of every channel. Only the two channels that trigger
   the ADC start here. All other PWM outputs stay off.
2. `Pwm_Init`, which runs later, enables the output of each channel and then starts the counters.

The second step uses two loops. First all outputs are enabled, then all counters are started, one
shortly after the other. Six half-bridge channels have a **start offset**. For them the timer table
holds a first period of a different length without a pulse. `Pwm_Init` then writes the real start
values to the shadow registers. So these bridges do not all switch at the same moment.

**A new duty waits for the end of the period.** Each channel has two pairs of registers: an
**active** pair, which the counter compares with, and a **shadow** pair, which software writes. At the
end of a period the hardware copies shadow to active. The driver does this:

1. Block the copy for this channel.
2. Write the new period and the new pulse to the shadow registers.
3. Allow the copy again.

Step 1 matters. Without it the hardware could copy the new period together with the old pulse.
The enable bits of eight neighbouring channels share one register. Still, no lock is taken
here, because the register accepts a two-bit command per channel: "enable", "disable" or "leave
as it is". A single write changes one channel and leaves the seven neighbours alone.

**Where the signals go.** The timer report and the port table name the destination of each output:

| Destination | PWM channels |
|---|---|
| Serial link to the power stages (`neo_Msc`) | 14 |
| Pin of the microcontroller | 7 |
| Trigger input of an ADC unit | 2 |

Most PWM signals never reach a pin of their own. The timer channel is wired inside the chip to the
serial link, which samples it and sends the level as one bit of a frame.

**RAM follows the user.** Every channel has a 44-byte state: last period, last pulse, time of the
last change. The generator makes a separate variable for each channel instead of one array. The
linker can then place each of them near its caller. In this image eight lie in the RAM areas of
core 0, nine in those of core 1 and six in those of core 2.

**Icu is the small brother.** It has two channels with 36 bytes each. Its interrupt code does one
thing: it reads the time stamp, stores it under the common lock, and calls the notification after
every n-th edge. For signal measurement there is no interrupt at all. The driver reads period and
pulse from the hardware when the caller asks.

**Gpt is compiled to nothing.** Its three C files give empty objects. The generated `Gpt_Cfg.h` contains only a remark.
Periodic work comes from the operating system instead.

#### 3. Worked Example

**When does a new duty reach the actuator?**

A half-bridge channel has a period of 3,125 ticks of 320 ns, which is 1,000 µs. The software writes a
new duty when the counter stands at 2,000.

1. The shadow registers get the values at once.
2. The current period still needs $3{,}125 - 2{,}000 = 1{,}125$ ticks.
3. $1{,}125 \times 320$ ns $= 360$ µs. Then the copy happens, and the new pulse starts.

In the worst case the write comes just after the copy. The delay is then almost one full period.

| Channel type | Period | Largest delay |
|---|---|---|
| Half-bridge | 1,000 µs at start | 1 ms |
| Many pumps and valves | about 10 ms at start | 10 ms |
| Fan | 20 ms at start, up to 500 ms allowed | 500 ms |

The fan channel also shows the price of a slow clock. Its tick is 81.92 µs, so 20 ms are only 244 ticks.
One tick is then $1 / 244 = 0.41$ % of duty.

A closed loop must know this delay. A 1 ms controller on a 10 ms PWM calculates ten values and only
the last one has an effect.

#### 4. Elsewhere

Many chips have a simple timer per PWM group. The driver then owns the timer alone, and no
separate module like `neo_Gtm` is needed. The driver is easier to read. The price is that
special functions, such as an ADC trigger in the middle of a pulse, are limited to what this one timer can do.

If the duty must change at once, for example to stop a motor, waiting for the end of the period is wrong.
AUTOSAR has `Pwm_SetOutputToIdle` for this. It sets the idle level immediately.

**Related**
- [04 · ADC](04_adc.md), which two PWM channels start
- [08 · Generic timer module driver](08_generic_timer_module_driver.md)
- [Forwarding values between modules](../../../03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)
- [I/O services](../../11_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
