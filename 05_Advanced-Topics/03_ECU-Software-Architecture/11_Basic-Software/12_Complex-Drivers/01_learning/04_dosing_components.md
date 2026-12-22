---
id: ecu-bsw-complex-drivers-n-04-dosing-components
title: Dosing components
kind: concept
packages: [NeoDosCpt, NeoCDShdG, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "6.2, 7.3.1" }
  code:
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUDosVlv_DD" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUDosVlv_HD" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUDosVlv_VD" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUrSolnPmp_Hd" }
    - { package: NeoDosCpt, path: "NeoDosCpt/NeoUreaBFP_Hd" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched", symbols: [NeoTask_C2_Q1_10ms, NeoTask_C1_Q1_1ms, NeoTask_C1_Q1_2ms] }
status: draft
---

# Cornell Notes

## Topic: Dosing components

### Cue Column
- Which actuators belong to the dosing package?
- Why is this driver a complex driver, although it does not follow the crankshaft?
- What are the layers of the valve driver?
- How does a request on core 2 become an output pulse that core 0 programs?
- What does peak and hold mean?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Application<br/>how much?"] --> V["Value layer<br/>how long must the valve open?"]
  V --> D["Device layer<br/>which mode, when to start?"]
  D --> H["Hardware layer<br/>timer events, current measurement"]
  H --> X["Valve or pump"]
  X -->|"current"| H
  H --> V
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef hw fill:#ffd6d6,color:#512321
  class A app
  class V,D,H cdd
  class X hw
```
*A request goes down through the layers. The measured current comes back up.*

A dosing system brings a small amount of liquid to the right place. It needs a **pump** for pressure and a **valve** that opens
for a calculated time. Neither depends on a single crank angle, so the work is planned in **time**.

A simple valve could use a standard PWM driver. The guideline recommends the MCAL if it manages the resource and no special need exists (7.3.1).
Here the need is different: the driver must combine two outputs, change them during one pulse and measure the
coil current at exact moments.

This note describes the structure only. It gives no quantities and does not cover diagnosis or emission functions.

#### 2. In the Reference Package

`NeoDosCpt` has 23 C files in three component families:

| Family | C files | Actuator | Output |
|---|---|---|---|
| Dosing valve | 7 | Solenoid valve | Event sequence through the helper library, plus a PWM channel |
| Solution pump | 12 | Solenoid pump, makes single strokes | Event sequence through the helper library |
| Return pump | 4 | Pump that moves liquid back, also with a heating mode | PWM channel, written directly |

The software can serve different hardware. In each cycle, the valve driver checks for each valve if it is fitted, and skips it if
not. So one program version works for several systems.

##### The layers of the valve driver

The folder names show the layers. The 10 ms task on core 2 (`NeoTask_C2_Q1_10ms`) calls them in this order:

1. **Hardware layer:** convert the current samples of the last pulse.
2. **Value layer:** find the opening and closing moment in the current curve, and calculate the actuation time.
3. **Device layer:** choose the mode (idle, single pulse or cyclic pulses) and start a new pulse if requested.

The task contains one more step between 1 and 2, which this note does not cover.

The order is not accidental. The driver first uses the result of the last pulse and then starts the next one. Each new
pulse has the newest corrections.

The pumps need faster steps. Their processes run mainly in the 1 ms and 2 ms tasks on core 1, and some in the 10 ms task.

##### From the request to the pulse

```mermaid
sequenceDiagram
  participant D as Device layer, 10 ms task (core 2)
  participant T as Timer module
  participant I as Valve interrupt (core 0)
  D->>D: copy parameters
  D->>T: event for "now"
  T->>I: interrupt
  I->>T: write the real pulse sequence
  T->>T: switch the outputs at exact times
  T->>I: interrupt for hold phase and end
```
*The task uses the timer to reach another context. The interrupt programs the pulse.*

The step in the middle is unusual. The task does not write the pulse itself. It programs an event whose time is
"now". The only purpose is the interrupt that follows. This interrupt runs on core 0 with priority 21 and calculates the real sequence.

The code does not state the reason. What it shows is that the same interrupt acts again for the hold phase and the end, and that in
cyclic mode it also programs each following pulse. An explanation that fits: every pulse is written in one context on one core.
The guideline asks a driver to protect its critical resources (6.2), and fewer contexts make this easier. The driver still
uses a lock where a task and the interrupt share data.

##### Peak and hold

A solenoid needs a high current to move, but only a small one to stay open. The driver uses two switches:

- The **high side** is on for the whole pulse. It follows an event sequence: active edge, an interrupt for the hold phase, end.
- The **low side** is fully on at first (**peak**). Then it switches to a fast PWM (**hold**), which limits the current.

The two outputs are different timer channels. Both start relative to the same moment, with a small fixed distance.

##### Measuring the current

A fast ADC samples the current, and DMA copies the samples to RAM without the CPU. An interrupt on core 0 notes which samples belong to
which part of the pulse. The expensive evaluation waits for the 10 ms task. When the needle of the valve moves, it induces a
voltage in the coil, and the current curve gets a small kink. The value layer searches for it. The result is the *real* opening time
of the valve, without an extra sensor.

#### 3. Worked Example

One single pulse with **invented** numbers. The timer has a tick of 0.5 µs, so 1 ms = 2,000 ticks.

| Request | Value | Ticks |
|---|---|---|
| Fixed delay before the start | 0.05 ms | 100 |
| Peak phase | 1.5 ms | 3,000 |
| Whole pulse | 4.0 ms | 8,000 |
| Hold PWM: period 50 µs, on-time 40 % | 50 µs | 100, of which 40 on |

The 10 ms task on core 2 starts the pulse. The interrupt on core 0 reads the timer: 20,000 ticks.

1. Start: 20,000 + 100 = **20,100**.
2. Hold phase begins: 20,100 + 3,000 = **23,100**.
3. End: 20,100 + 8,000 = **28,100**.
4. The hold phase lasts 28,100 − 23,100 = 5,000 ticks = 2.5 ms. This is 5,000 / 100 = 50 PWM periods.

The low side is on for 1.5 ms in the peak phase and for 50 · 20 µs = 1.0 ms in the hold phase. So the coil is driven for 2.5 ms of
a 4 ms pulse.

Suppose the task was delayed by 2 ms. Then the pulse starts 2 ms later, but its length is still exactly 4 ms. For dosing, only the length
matters. For an injector this would be a serious error, see [note 03](03_injector_valve_driver.md).

#### 4. Elsewhere

| Need | Solution |
|---|---|
| Valve with constant drive | Standard PWM driver and IO hardware abstraction |
| Peak and hold with less software | A driver chip with built-in current control, set up through SPI |
| Pump with an electric motor | Often a separate controller on LIN or CAN |

**Related**
- [03 · Injector valve driver](03_injector_valve_driver.md)
- [06 · Timer module helper library](06_timer_module_helper_library.md)
- [IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
