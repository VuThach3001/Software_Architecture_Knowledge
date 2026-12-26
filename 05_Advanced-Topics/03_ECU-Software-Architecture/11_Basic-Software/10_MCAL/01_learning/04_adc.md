---
id: ecu-bsw-mcal-n-04-adc
title: ADC
kind: concept
packages: [Mcal, configuration_output]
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
status: reviewed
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
  U -->|"interrupt"| C["Copy to RAM<br/>one core"]
  U -->|"DMA channel"| D["Buffer of a<br/>complex driver"]
  U -->|"register read"| M["Processor in the<br/>timer module"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#4a3c00
  class T,U,C mcal
  class D,M cdd
```
*Every conversion starts in the timer module. The result leaves the unit on one of three paths.*

The general topic explains groups, triggers and the background scan of slow signals, see [MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md). Here the
question is: who owns each piece on the way? The ADC driver alone is not enough. A conversion needs a
timer channel, sometimes a DMA channel, and a core that takes the interrupt.

#### 2. In the Reference Package

**The driver is split into a common and a family file.** `Adc.c` checks parameters and keeps the
state of each group. The family file touches the registers. The common part calls it through a
small set of private functions such as "start the group on this unit". Each family has such a file.

**A chip has several converter units, and they do different jobs.** One unit scans many slow signals in the
background. Others convert a single fast signal at an exact moment. The next table is an **invented** ECU
for a small electric drive. The rest of this note uses it:

| Unit | Signals | Started by | Rate |
|---|---|---|---|
| Background | 12 temperatures and voltages | Timer channel | every 2,000 µs |
| Motor current unit | 1 | Timer channel of the motor driver | once per PWM period |
| Pressure unit | 1 | Timer channel | every 200 µs |
| Supply voltage unit | 1 | Timer channel | every 500 µs |

The two kinds of units work differently inside. The background unit has a list of channels
and one result register per channel. The interrupt walks through the list and copies all results.
The other units have hardware **queues**: a list of commands and a list of results. Each unit has
two queues, one for hardware triggers and one for software starts. If a project fills only the hardware
queue, no software start can disturb a timed measurement.

**Three paths for the result.** The report of the adapter `neo_IoMcuAdc` shows which signals get a place in
a RAM buffer. A signal without a place takes another path. In the invented ECU:

| Path | Signals | Who fetches the value |
|---|---|---|
| Interrupt and copy | 13 (background unit and supply voltage) | The ADC interrupt on the core that owns it |
| DMA | 1 (motor current) | A DMA channel, without the CPU |
| Direct register read | 1 (pressure) | A small processor inside the timer module |

Only the first path needs an ADC interrupt in the operating system. The interrupt configuration
decides on which core it runs. The other two paths need none, because nobody waits for the driver. A timer
processor can poll for a new result, filter it and store it with a time stamp. Tasks then read the filtered
value.

**The owner of a fast signal is outside the MCAL.** A complex driver, such as the motor driver of
the example, asks for four resources in its own configuration files:

| Resource | Owner module | How it is requested |
|---|---|---|
| ADC signal | Adc | Signal entry with a "DMA" access mode |
| Timer channels | `neo_Gtm` | Named channel in the driver's own values file |
| DMA channel | `neo_Dma` | Named channel, trigger source is the ADC unit |
| Interrupt on the core of the user | Operating system | Handler of the DMA group |

The generators join these requests. This is why such a driver can be added without
touching a line of `Adc.c`.

**Locking is short in the interrupt.** There the driver takes the common lock only around the state of a
group: "stream completed" and the time stamp. The copy loop itself runs without the lock. This works
because each group has its own buffer and its own unit. `Adc_ReadGroup` is different: it copies the
results of a whole group under the lock. The application reads single 16-bit values, which cannot
be torn. It may still see a mix of an old and a new scan while the copy is running.

#### 3. Worked Example

Follow one value of the motor current in the invented ECU:

| Step | Where | What happens |
|---|---|---|
| 1 | Timer module | An output channel switches the motor. A second channel gives the measuring moment. |
| 2 | ADC unit | The edge starts the only entry in the hardware queue. The result is ready after 1 µs (assumed). |
| 3 | DMA channel | The unit requests a transfer. The value goes into a buffer of the motor driver. |
| 4 | Core of the motor driver | When the block is complete, the interrupt of the DMA group runs the handler of the driver. |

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
