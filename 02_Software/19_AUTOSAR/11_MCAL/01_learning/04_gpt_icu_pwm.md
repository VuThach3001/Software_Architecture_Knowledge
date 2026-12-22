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
    - { package: configuration_output, path: "_neoout/Gpt_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Icu_Report.txt" }
    - { package: configuration_output, path: "_neoout/Pwm_Report.txt" }
status: draft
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

The build uses the three drivers very differently.

| Driver | State | Use |
|---|---|---|
| Gpt | Code present, not configured | None. `Gpt_Cfg.h` contains only a remark that says so. |
| Pwm | 23 channels | 21 actuator or helper signals and 2 ADC triggers |
| Icu | 2 channels | One interrupt pin, one gearbox speed signal |

All timer hardware belongs to the vendor driver `neo_Gtm`. The standard drivers are guests on it.
The timer module has more input channels than the project needs. The configuration uses 17 of them, and only
2 go through `Icu`. The rest, such as engine position inputs, are handled by `neo_Gtm` and its users.

**Pwm.** Of the 23 channels, 20 can change their period and 3 cannot. No channel has a
notification. A new duty takes effect at the end of the current period, so no pulse is cut in half.
The layer above works in microseconds. The adapter `neo_IoMcuPwm` converts them to ticks, with a
helper function of the driver, and calls `Pwm_SetPeriodAndDuty`. This is the split that the standard describes.

The clock of a channel is a compromise. A fast clock gives fine steps, but a 16-bit counter then
overflows early:

| Clock | Longest period with 16 bits |
|---|---|
| 20 ns | 1.31 ms |
| 320 ns | 20.97 ms |
| 5,120 ns | 335.5 ms |

**Icu.** The gearbox signal uses signal measurement, as expected. The other channel is a surprise.
It is set to time-stamp mode, but nobody reads the time stamp. It is started with a dummy
buffer of one entry. Only the notification matters: it tells the software that an external
valve-driver chip has pulled its interrupt line. In the standard, edge detection is the natural mode
for this job. Here the interrupt code of the driver serves time-stamp mode, so the channel uses that mode.

#### 3. Worked Example

A half-bridge channel has a 320 ns clock. Set a period of 1,000 µs and a duty of 15 %.

1. **Period in ticks.** $1{,}000{,}000 / 320 = 3{,}125$ ticks. The conversion function also adds half
   a clock step before it divides, to round to the nearest tick. Here the division is exact.
2. **Duty in API form.** $0.15 \times 32{,}768 = 4{,}915.2$, so the value is 4,915.
3. **Pulse in ticks.** The driver multiplies, adds one half and shifts:
   $(4{,}915 \times 3{,}125 + 16{,}384) \gg 15 = 469$ ticks.
4. **Check.** $469 \times 0.32 = 150.08$ µs. The target was 150 µs.

Without the added half, the exact value 468.73 would become 468 ticks, or 149.76 µs. The example
in the standard has no such rounding. The driver changes the pulse from 0.24 µs too short to
0.08 µs too long.

The smallest possible change is one tick of 3,125, or 0.032 % of duty. On the 5,120 ns clock the
same 1,000 µs period has only about 195 ticks. One tick is then about 0.5 %.

#### 4. Elsewhere

Many small ECUs use Gpt for real work: a one-shot timer ends a pulse, or a predefined free-running
timer (SWS_GPTDriver 7.2) measures short times. The reference package gets its timing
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
