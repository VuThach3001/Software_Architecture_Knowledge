---
id: ecu-bsw-complex-drivers-n-04-dosing-components
title: Dosing components
kind: concept
packages: [NeoDosCpt, NeoCDShdG]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "6.2, 7.3.1" }
  code:
    - { package: NeoDosCpt, path: "NeoDosCpt" }
    - { package: NeoCDShdG, path: "NeoCDShdG/NeoCDShdG_GTMLib" }
status: reviewed
---

# Cornell Notes

## Topic: Dosing components

### Cue Column
- What does a dosing driver have to do?
- Why is this driver a complex driver, although it does not follow the crankshaft?
- What are the layers of the valve driver?
- Why can it help when only one context writes the pulse?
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

`NeoDosCpt` holds the drivers for dosing valves and pumps. There are two ways to the output:

| Way | Fits |
|---|---|
| Event sequence through the [helper library](06_timer_module_helper_library.md) | Single pulses or strokes with a special shape |
| PWM channel | A load that runs all the time and changes only its duty cycle |

The software can serve different hardware. A project chooses in its configuration which actuators it has.

##### The layers of the valve driver

The driver is divided into layers. A periodic task calls them in this order:

1. **Hardware layer:** convert the current samples of the last pulse.
2. **Value layer:** evaluate the current curve and calculate the actuation time.
3. **Device layer:** choose the mode, for example idle or pulsing, and start a new pulse if requested.

The order is not accidental. The driver first uses the result of the last pulse and then starts the next one. Each new
pulse has the newest corrections.

##### From the request to the pulse

```mermaid
sequenceDiagram
  participant D as Device layer (periodic task)
  participant T as Timer module
  participant I as Valve interrupt
  D->>D: copy parameters
  D->>T: event for "now"
  T->>I: interrupt
  I->>T: write the real pulse sequence
  T->>T: switch the outputs at exact times
  T->>I: interrupt for hold phase and end
```
*The task uses the timer to reach another context. The interrupt programs the pulse.*

The step in the middle is unusual. The task does not write the pulse itself. It programs an event whose time is
"now". The only purpose is the interrupt that follows, and this interrupt writes the real sequence.

What is the advantage of such a detour? The same interrupt also acts during the pulse and at its end. So every access to
the output channels happens in one context. The guideline asks a driver to protect its critical resources (6.2), and
fewer contexts make this easier. A lock is still needed where a task and the interrupt share data.

##### Peak and hold

A solenoid needs a high current to move, but only a small one to stay open. A small current also keeps the coil cool and lets
the valve close faster. A common circuit has two switches, one on each side of the coil:

- The **high side** is on for the whole pulse.
- The **low side** is fully on at first (**peak**). Then it switches to a fast PWM (**hold**), which limits the current.

The two outputs are different timer channels. Both start relative to the same moment.

##### Measuring the current

A fast ADC can sample the current, and DMA copies the samples to RAM without the CPU. The expensive evaluation can wait
for a periodic task. When the needle of a valve moves, it induces a voltage in the coil, and the current curve gets a small
kink. Software can search for it. The result is the *real* opening time of the valve, without an extra sensor.

#### 3. Worked Example

The example is an **invented** small electric drive, the same one as in the topic [MCAL](../../10_MCAL/README.md). A valve gives
a little oil to its gear. We program one single pulse. The timer has a tick of 0.5 µs, so 1 ms = 2,000 ticks.

| Request | Value | Ticks |
|---|---|---|
| Fixed delay before the start | 0.05 ms | 100 |
| Peak phase | 1.5 ms | 3,000 |
| Whole pulse | 4.0 ms | 8,000 |
| Hold PWM: period 50 µs, on-time 40 % | 50 µs | 100, of which 40 on |

A periodic task starts the pulse. The interrupt reads the timer: 20,000 ticks.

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
