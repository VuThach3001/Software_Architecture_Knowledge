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
    - { package: Mcal, path: "Mcal/neo_AdcDs" }
status: reviewed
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

The generated report `_neoout/Adc_Report.txt` lists each group with its signals and its trigger. What such a list tells
you is shown here with the **invented** electric drive of [note 01](01_mcal_overview.md). It has 15 signals in 4 groups,
and all groups use a hardware trigger:

| Group (invented) | Signals | Trigger | How the value is read |
|---|---|---|---|
| Background | 12 temperatures and voltages | Timer channel, every 2,000 µs | Interrupt copies all 12 to RAM |
| Supply voltage | 1 | Timer channel, every 500 µs | Interrupt copies it to RAM |
| Pressure | 1 | Timer channel, every 200 µs | Straight from the result register |
| Motor current | 1 | Timer channel of the motor driver, once per PWM period | DMA moves it to RAM. A DMA interrupt starts the processing. |

A PWM channel can also be such a trigger. It then exists only to start conversions and has no actuator.

![One cycle of the invented background scan: a timer trigger, 12 conversions, a copy to RAM and a read by a task.](assets/03_adc-background-scan.svg)

*One cycle of the background group. Tasks read the values from RAM, never from the converter.*

The adapter `neo_IoMcuAdc` sits on top of `Adc`. At start-up it hands over the result buffers,
enables the notifications and enables the triggers. Later it serves the I/O services above.

**Know what is consistent.** The interrupt writes the values of a group one after the other. A single
16-bit value is always whole. Two signals that a task reads one after the other can come from two
different scans. A calculation that needs both from the same moment should use one group and one copy.

**Not every group needs an interrupt.** In the invented drive only two units have an ADC interrupt: the background
unit and the unit of the supply voltage. Pressure and motor current take another way, as the table shows. So the
driver sends no notification for them. When you debug a group, look at the generated interrupt table first, and not
only at the report.

| Topic | R19-11 | Reference package |
|---|---|---|
| Source of a value | The API does not read the result register directly (7.1.3.3) | `neo_IoMcuAdc` offers a direct mode for single signals |
| Group state and stream pointer | `Adc_GetGroupStatus`, `Adc_GetStreamLastPointer` | Both not found |
| Reading a result | `Adc_ReadGroup` copies the group | The adapter reads single values from the result buffer |

Some analogue jobs go past `Adc` completely. A very fast signal needs many samples with exact time stamps. The vendor
driver `neo_AdcDs` uses a different converter kind for this, the delta-sigma ADC. It samples fast, filters in hardware,
and DMA fills a ring buffer in RAM.

#### 3. Worked Example

How old can a background value of the invented drive be? Assume that the unit needs 2 µs per conversion.

1. The trigger comes at $t = 0$.
2. The first signal is ready at 2 µs, the last one at $12 \times 2 = 24$ µs.
3. The interrupt then copies all 12 values. Ignore its own delay here.
4. The next trigger comes at 2,000 µs, and the next copy at 2,024 µs.
5. A task that reads just before that copy still gets the old value.

The oldest possible age of the first signal is $2{,}024 - 2 = 2{,}022$ µs. For the last signal it is
$2{,}024 - 24 = 2{,}000$ µs.

The scan keeps the converter busy for 24 of 2,000 µs, which is 1.2 %. There is room for more
signals, but each extra one makes the first value 2 µs older at the time of the copy.

Compare the pressure. Its trigger comes every 200 µs and nobody has to copy it. With a conversion time of 1 µs
(assumed), the register is at most 201 µs old: one period plus one conversion. The price is that a direct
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
