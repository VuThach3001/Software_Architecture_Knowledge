---
id: ecu-bsw-mcal-n-04-adc
title: ADC
kind: concept
packages: [Mcal, configuration_output, NeoDosCpt]
sources:
  spec:
    - { release: R19-11, document: SWS_ADCDriver, section: "7.1.2, 8.3.2, 8.3.7, 8.3.9" }
  code:
    - { package: Mcal, path: "Mcal/Adc" }
    - { package: Mcal, path: "Mcal/neo_IoMcuAdc" }
    - { package: configuration_output, path: "_neoout/Adc_Report.txt" }
    - { package: configuration_output, path: "_neoout/Adc_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_IoMcuAdc_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_Dma_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
status: draft
---

# Cornell Notes

## Topic: ADC

### Cue Column
- Which three ways lead from an ADC result to its user?
- What does each unit get from the timer module?
- On which core does an ADC result arrive, and who decided that?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Timer channel"] -->|"trigger"| U["ADC unit"]
  U -->|"interrupt"| C["Copy to RAM<br/>core 3"]
  U -->|"DMA channel"| D["Buffer of a<br/>complex driver"]
  U -->|"register read"| M["Processor in the<br/>timer module"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#4a3c00
  class T,U,C mcal
  class D,M cdd
```
*Every conversion starts in the timer module. The result leaves the unit on one of three paths.*

The general topic explains groups, triggers and the background scan of 32 signals in one
millisecond, see [MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md). Here the
question is: who owns each piece on the way? The ADC driver alone is not enough. A conversion needs a
timer channel, sometimes a DMA channel, and a core that takes the interrupt.

#### 2. In the Reference Package

**The driver is split into a common and a family file.** `Adc.c` checks parameters and keeps the
state of each group. The family file touches the registers. The common part calls it through a
small set of private functions such as "start the group on this unit". The same split exists for
the second family, where that file is even longer.

**Five converter units are used.** Four of them convert a single signal. The fifth,
the background unit, converts 32.

| Unit | Signals | Started by | Conversion time |
|---|---|---|---|
| Background | 32 | Timer channel, every 1,000 µs | 1,530 ns each |
| Rail pressure unit | 1 (rail pressure sensor) | Timer channel, every 100 µs | 1,080 ns |
| Two pump units | 1 each (pump currents) | Timer channel of the pump driver | 1,080 ns |
| Glow plug unit | 1 (glow plug voltage) | Timer channel of the glow control | 1,080 ns |

The two kinds of units work differently inside. The background unit has a list of channels
and one result register per channel. The interrupt walks through the list and copies all results.
The other units have hardware **queues**: a list of commands and a list of results. Each unit has
two queues, one for hardware triggers and one for software starts. In this build only the hardware
queue is filled, so no software start can disturb a timed measurement.

**Three paths for the result.** The report of the adapter `neo_IoMcuAdc` shows the difference.
It gives 33 of the 36 signals a place in a RAM buffer. For three it says "not used":

| Path | Signals | Who fetches the value |
|---|---|---|
| Interrupt and copy | 33 (background unit and glow plug unit) | ADC interrupt on core 3 |
| DMA | 2 (pump currents) | A DMA channel, without the CPU |
| Direct register read | 1 (rail pressure) | A small processor inside the timer module |

All five groups have an entry for a notification function. But only two ADC interrupts are
installed in the operating system: for the background unit and for the glow plug unit. Both run on core 3. The other three
units need none, because nobody waits for the driver. The timer processor of the rail pressure polls
for a new result, filters it and stores it with a time stamp. Tasks then read the filtered value.

**The owner of a fast signal is outside the MCAL.** The complex driver of each pump asks for four
resources in its own configuration files:

| Resource | Owner module | How it is requested |
|---|---|---|
| ADC signal | Adc | Signal entry with a "DMA" access mode |
| Timer channels | `neo_Gtm` | Named channel in the driver's own values file |
| DMA channel | `neo_Dma` | Named channel, trigger source is the ADC unit |
| Interrupt on core 2 or 3 | Operating system | Handler of the DMA group |

The generators join these requests. This is why a pump driver can be added without
touching a line of `Adc.c`.

**Locking is short in the interrupt.** There the driver takes the common lock only around the state of a
group: "stream completed" and the time stamp. The copy loop itself runs without the lock. This works
because each group has its own buffer and its own unit. `Adc_ReadGroup` is different: it copies the
results of a whole group under the lock. The application reads single 16-bit values, which cannot
be torn. It may still see a mix of an old and a new scan while the copy is running.

#### 3. Worked Example

Follow one current value of a pump that has an ADC unit of its own:

| Step | Where | What happens |
|---|---|---|
| 1 | Timer module | An output channel switches the pump. A second channel in another module gives the measuring moment. |
| 2 | ADC unit | The edge starts the only entry in the hardware queue. The result is ready after 1,080 ns. |
| 3 | DMA channel | The unit requests a transfer. The value goes into a buffer of the pump driver. |
| 4 | Core 2 | When the block is complete, the interrupt of the DMA group runs the handler of the pump driver. |

No MCAL function is called in these four steps. The MCAL did its work at init: queue, trigger and
request line are set. During operation the hardware blocks talk to each other.

Now compare the load. With one interrupt per sample and 10 samples per block, the CPU would be
interrupted 10 times. With DMA it is interrupted once. If one interrupt costs 2 µs (assumed), this
saves 18 µs per block.

#### 4. Elsewhere

On a small microcontroller with one ADC, a driver scans all channels with one sequence and a
circular DMA buffer. There is one owner, and all signals share one rate. It is simple, but a
current that must be sampled at one point of a PWM period does not fit into a common scan. The
usual answer is a second, **injected** sequence with a higher priority.

R19-11 also offers streaming access: a group collects several samples per channel before it
notifies (SWS_ADCDriver 7.1.2). The reference package does this outside the driver, with DMA,
because the consumer needs its own buffer layout.

**Related**
- [05 · GPT ICU PWM](05_gpt_icu_pwm.md)
- [08 · Generic timer module driver](08_generic_timer_module_driver.md)
- [09 · DMA, MPU and extra drivers](09_dma_mpu_and_extra_drivers.md)
- [ADC and DAC](../../../../../02_Software/03_Microcontrollers/02_ADC-DAC/README.md)
- [Complex drivers](../../12_Complex-Drivers/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
