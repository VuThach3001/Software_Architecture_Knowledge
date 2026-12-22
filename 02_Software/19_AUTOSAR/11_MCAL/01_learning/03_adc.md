---
id: ar-mcal-n-03-adc
title: ADC
kind: concept
packages: [Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_ADCDriver, section: "7.1.1, 7.1.2, 7.1.3.3, 8.3.2, 8.3.6, 8.3.7, 8.3.9, 8.3.11, 8.3.12" }
  code:
    - { package: Mcal, path: "Mcal/Adc/Adc.c" }
    - { package: Mcal, path: "Mcal/neo_IoMcuAdc/neo_IoMcuAdc.c" }
    - { package: configuration_output, path: "_neoout/Adc_Report.txt" }
    - { package: configuration_output, path: "_neoout/Adc_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_IoMcuAdc_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Isr_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_AdcDs_Report.txt" }
    - { package: configuration_output, path: "_neoout/Pwm_Report.txt" }
status: draft
---

# Cornell Notes

## Topic: ADC

### Cue Column
- What starts a conversion: the software or a timer?
- Where does the result wait until somebody reads it?
- How old can a value be when a task uses it?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant U as User of the driver
  participant A as Adc
  participant H as Converter
  U->>A: Adc_SetupResultBuffer(group, buffer)
  U->>A: Adc_EnableHardwareTrigger(group)
  H->>H: Timer starts the group
  H-->>A: Interrupt, all channels converted
  A->>A: Copy results to the buffer
  A-->>U: Group notification
  U->>A: Adc_ReadGroup(group)
  A-->>U: Results
```
*The standard flow of a hardware-triggered group. After set-up, no software call starts a conversion.*

An analogue-to-digital converter (ADC) turns a voltage into a number. With 12 bits and a 5 V
reference, one step is 5 V / 4096, about 1.22 mV.

Four terms carry the driver (SWS_ADCDriver 7.1.1 and 7.1.2):

| Term | Meaning |
|---|---|
| **Hardware unit** | One converter. It converts one input at a time. |
| **Channel** | One analogue input |
| **Channel group** | Channels of one unit that are converted together. The API works on groups. |
| **Result buffer** | RAM that the user provides. The driver puts the results there. |

A group starts in one of two ways. A **software trigger** is a call to
`Adc_StartGroupConversion`. A **hardware trigger** is a timer event. Use hardware when the exact
moment matters, for example in the middle of a PWM pulse. A software start waits for the task,
so its moment moves.

The user asks for the state with `Adc_GetGroupStatus` or gets a notification.
`Adc_ReadGroup` copies the newest results. The driver must keep the results of one group
consistent (7.1.2). That is why the results go through a buffer.

#### 2. In the Reference Package

The configuration has 36 signals in 5 groups. All five use a hardware trigger. No group is
started by software.

| Group | Signals | Trigger | How the value is read |
|---|---|---|---|
| 0, background | 32 | PWM channel, every 1,000 µs | Interrupt copies all 32 to RAM |
| 1 | 1 | Timer channel in step with its actuator | Interrupt copies it to RAM |
| 2, rail pressure | 1 | PWM channel, every 100 µs | Straight from the result register |
| 3 and 4 | 1 each | Timer channels in step with their actuators | DMA moves it to RAM. A DMA interrupt starts the processing. |

Two PWM channels exist only to start conversions. They have no actuator.

![One millisecond of the background scan: a timer trigger, 32 conversions, a copy to RAM and a read by a task.](assets/03_adc-one-millisecond-scan.svg)

*One cycle of group 0. Tasks read the values from RAM, never from the converter.*

The adapter `neo_IoMcuAdc` sits on top of `Adc`. At start-up it hands over the result buffers,
enables the notifications and enables the triggers. Later it serves the I/O services above.

**Know what is consistent.** The interrupt writes the 32 values one after the other. A single
16-bit value is always whole. Two signals that a task reads one after the other can come from two
different scans. A calculation that needs both from the same moment should use one group and one copy.

**Only two groups use an interrupt.** The generated interrupt table has two ADC interrupts: one for the
background unit and one for the unit of group 1. The values of groups 2, 3 and 4 take another way, as the
table shows. So the driver sends no notification for them. When you debug a group, look at the interrupt
table first, and not only at the report.

| Topic | R19-11 | Reference package |
|---|---|---|
| Source of a value | The API does not read the result register directly (7.1.3.3) | `neo_IoMcuAdc` has a direct mode for one signal |
| Group state and stream pointer | `Adc_GetGroupStatus`, `Adc_GetStreamLastPointer` | Both not found |
| Reading a result | `Adc_ReadGroup` copies the group | The adapter reads single values from the result buffer |
| Start by software | `Adc_StartGroupConversion` | Available, but no group is configured for it |

One analogue job goes past `Adc` completely. Combustion pressure needs many samples
with exact time stamps. The vendor driver `neo_AdcDs` uses a different converter kind, the
delta-sigma ADC. It samples at about 31 kHz with a 10 kHz filter, and DMA fills a ring buffer of
256 entries.

#### 3. Worked Example

How old can a background value be? The unit needs 1,530 ns per conversion.

1. The trigger comes at $t = 0$.
2. The first signal is ready at 1.53 µs, the last one at $32 \times 1.53 = 48.96$ µs.
3. The interrupt then copies all 32 values. Ignore its own delay here.
4. The next trigger comes at 1,000 µs, and the next copy at 1,048.96 µs.
5. A task that reads just before that copy still gets the old value.

The oldest possible age of the first signal is
$1{,}048.96 - 1.53 = 1{,}047.43$ µs. For the last signal it is 1,000 µs.

The scan keeps the converter busy for 48.96 of 1,000 µs, about 4.9 %. There is room for more
signals, but each extra one makes the first value 1.53 µs older at the time of the copy.

Compare rail pressure. Its trigger comes every 100 µs and nobody has to copy it. The register is
at most about 101 µs old: one period plus one conversion of 1.08 µs. The price is that a direct
read has no buffer and no notification.

#### 4. Elsewhere

A simple design starts one group by software in a 10 ms task and reads it in the next run. That is
easy to follow, and the value is one task period old. An alternative without an interrupt is DMA
for every group: the hardware moves the results, and the driver only checks the state. Choose it
when many fast groups would cause too many interrupts.

**Related**
- [04 · GPT ICU PWM](04_gpt_icu_pwm.md)
- [02 · MCU port DIO](02_mcu_port_dio.md)
- [ADC and DAC](../../../03_Microcontrollers/02_ADC-DAC/README.md)
- [DMA](../../../03_Microcontrollers/07_DMA/README.md)
- [I/O hardware abstraction](../../12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
