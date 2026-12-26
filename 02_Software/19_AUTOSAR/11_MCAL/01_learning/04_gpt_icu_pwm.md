---
id: ar-mcal-n-04-gpt-icu-pwm
title: GPT ICU PWM
kind: concept
packages: [Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_GPTDriver, section: "1, 7.1, 7.2, 8.4.6" }
    - { release: R19-11, document: SWS_ICUDriver, section: "1, 8.2.10, 8.3.11, 8.3.20, 8.3.23" }
    - { release: R19-11, document: SWS_PWMDriver, section: "4.1, 7.2, 7.7, 8.3.3, 8.3.4" }
  code:
    - { package: Mcal, path: "Mcal/Pwm/Pwm.c" }
    - { package: Mcal, path: "Mcal/Icu/Icu_Irq.c" }
    - { package: Mcal, path: "Mcal/Gpt/Gpt.c" }
    - { package: Mcal, path: "Mcal/neo_IoMcuPwm/neo_IoMcuPwm.c" }
    - { package: Mcal, path: "Mcal/neo_Gtm" }
status: reviewed
---

# Cornell Notes

## Topic: GPT ICU PWM

### Cue Column
- Three drivers use timers. What does each one produce?
- Why does the Pwm API count in ticks and not in microseconds?
- What does the standard Icu driver leave to the timer-module driver?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Timer hardware<br/>counts clock ticks"] --> G["Gpt<br/>Tell me when time is up"]
  T --> P["Pwm<br/>Make a pulse on a pin"]
  S["Signal on a pin"] --> I["Icu<br/>Measure the edges"]
  T --> I
  G --> N["Notification"]
  P --> O["Actuator"]
  I --> V["Period, duty, time stamp"]
  classDef mcal fill:#ffd6d6,color:#512321
  class G,P,I mcal
```
*One kind of hardware, three jobs: wait, generate, measure.*

A timer counts clock pulses. One count is a **tick**. Three standard drivers use that idea:

| Driver | Full name | Question it answers |
|---|---|---|
| **Gpt** | General purpose timer | Has this much time passed? |
| **Pwm** | Pulse width modulation | How long is the pin on in each period? |
| **Icu** | Input capture unit | When did this input change? |

**Gpt** starts a channel with a target value. In one-shot mode it stops at the target.
In continuous mode it starts again, and one period is the target value plus one tick (SWS_GPTDriver 7.1).
Not every timer must belong to Gpt. The operating system or a complex driver may own some (1).

**Pwm** controls the average power of an actuator. **Duty** is the on-time divided by the period.
The API writes 100 % as `0x8000` and 0 % as `0x0000` (SWS_PWMDriver 7.7). So 25 % is `0x2000`.
A shift by 15 bits then replaces a slow division. Periods are given in ticks. Converting
physical time is the job of a layer above (7.2).

**Icu** has four measurement modes (SWS_ICUDriver 8.2.10):

| Mode | Result |
|---|---|
| Signal edge detection | A notification for each edge |
| Signal measurement | High time, low time, period or duty |
| Time stamp | The time of each edge, in a buffer |
| Edge counter | The number of edges |

#### 2. In the Reference Package

The timer module belongs to the vendor driver `neo_Gtm`. The standard drivers are guests on it. The numbers in this
table are the **invented** electric drive of [note 01](01_mcal_overview.md):

| User of the timer module | Channels (invented) |
|---|---|
| Pwm | 14 outputs |
| Icu | 3 inputs |
| Gpt | None. The operating system gives the periodic events. |
| Vendor and complex drivers, for example motor control | 33 channels |
| **Sum** | **50** |

The standard drivers use $17 / 50 = 34$ % of the channels. The rest works without Pwm, Icu or Gpt. So the
configuration of the three standard drivers never shows the whole use of the timers. Look at the table of `neo_Gtm`.

**Pwm.** A channel belongs to a class. The class decides whether the software may change the period or only the duty.
A new duty takes effect at the end of the current period, so no pulse is cut in half.
The layer above works in microseconds. The adapter `neo_IoMcuPwm` converts them to ticks, with a
helper function of the driver, and calls `Pwm_SetPeriodAndDuty`. This is the split that the standard describes.

The clock of a channel is a compromise. A fast clock gives fine steps, but a 16-bit counter then
overflows early. The clocks are invented:

| Clock | Tick | Longest period with 16 bits |
|---|---|---|
| 100 MHz | 10 ns | 0.66 ms |
| 10 MHz | 100 ns | 6.55 ms |
| 2 MHz | 500 ns | 32.77 ms |

**Icu.** A speed sensor uses signal measurement, as expected. An interrupt pin is a surprise.
In the standard, edge detection is the natural mode for it. Here the interrupt code of the driver serves
time-stamp mode. So a pin that should only raise a notification is set to time-stamp mode, with a dummy buffer.
Nobody reads the time stamp. An example is an external power-stage chip that pulls its interrupt line to ask for
attention.

#### 3. Worked Example

A motor channel of the invented drive has a 500 ns clock. Set a period of 1,000 µs and a duty of 15 %.

1. **Period in ticks.** $1{,}000{,}000 / 500 = 2{,}000$ ticks. The conversion function also adds half
   a clock step before it divides, to round to the nearest tick. Here the division is exact.
2. **Duty in API form.** $0.15 \times 32{,}768 = 4{,}915.2$, so the value is 4,915.
3. **Pulse in ticks.** The driver multiplies, adds one half and shifts:
   $(4{,}915 \times 2{,}000 + 16{,}384) \gg 15 = 300$ ticks.
4. **Check.** $300 \times 0.5 = 150$ µs. This is the target.

Without the added half, the exact value 299.99 would become 299 ticks, or 149.5 µs. The example
in the standard has no such rounding. Here the small addition removes an error of a whole tick.

The smallest possible change is one tick of 2,000, or 0.05 % of duty. With a slow clock of 5 µs (invented) the
same 1,000 µs period has only 200 ticks. One tick is then 0.5 %.

#### 4. Elsewhere

Many small ECUs use Gpt for real work: a one-shot timer ends a pulse, or a predefined free-running
timer (SWS_GPTDriver 7.2) measures short times. The invented drive gets its timing
from the operating system and `neo_Gtm` instead. If a pin has no timer channel, Pwm cannot help:
the standard excludes PWM made by software on a digital pin (SWS_PWMDriver 4.1).

**Related**
- [03 · ADC](03_adc.md)
- [05 · SPI handler driver](05_spi_handler_driver.md), what the interrupt pin starts
- [Timers and counters](../../../03_Microcontrollers/03_Timers-Counters/README.md)
- [PWM](../../../03_Microcontrollers/04_PWM/README.md)
- [Interrupts](../../../03_Microcontrollers/06_Interrupts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
