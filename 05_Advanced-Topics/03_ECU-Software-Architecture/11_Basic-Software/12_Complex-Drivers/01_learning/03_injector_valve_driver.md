---
id: ecu-bsw-complex-drivers-n-03-injector-valve-driver
title: Injector valve driver
kind: flow
packages: [NeoInjVlv, NeoEpm, NeoCDShdG, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5, 7.3.1" }
  code:
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoInjVlv_ProgmEner" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoIVH_ProgSOIInt" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoIVH_WupInt" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoInjVlv_Sched" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoIVH_SetupInjInt" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoIVH_EoEInt" }
    - { package: configuration_output, path: "_neoout/NeoInjVlv_PBCfg.c" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched", symbols: [NeoTask_SyncS0, NeoTask_SyncS1] }
status: draft
---

# Cornell Notes

## Topic: Injector valve driver

### Cue Column
- Why is an injection planned as an angle but executed as times?
- What is the wake-up event, and why does it come before the pulse?
- Which steps run in a task, which in interrupts, and which in hardware?
- When is the duration of the pulse decided?
- How does the driver learn what the hardware really did?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Plan<br/>desired angle"] --> W["Wake-up<br/>at an angle"]
  W --> C["Fix start and end<br/>as times"]
  C --> O["Output pulse<br/>by the timer"]
  O --> R["Read back<br/>the real edges"]
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef hw fill:#ffd6d6,color:#512321
  class P,C,R cdd
  class W,O hw
```
*The plan is an angle. Shortly before the pulse, the driver switches from angle to time.*

An injector is a valve that opens for a very short time. Its start belongs to a crank **angle**. Its length must be a
**time**, because the fuel flow depends on opening time and pressure, not on engine speed. The electrical pulse must also
start a little before the fuel flows. This lead is a time as well.

Such a driver needs special interrupts and timer hardware, which is a typical reason for a complex driver (5). The guideline
prefers MCAL drivers, but allows direct access for real-time needs (7.3.1).

This note explains the structure of the driver. It contains no real engine data.

#### 2. In the Reference Package

`NeoInjVlv` has 41 C files. One part plans injections and calculates corrections. The other part handles the interrupts and the
timer module, which it uses through the [helper library](06_timer_module_helper_library.md).

##### Two banks

The interrupts are divided into two **banks**. The interrupts of bank 0 run on core 4, and those of bank 1 on
core 5. Each bank has its own data in its own RAM section (`_neoout/NeoInjVlv_PBCfg.c`). The code is the same for both and gets
the bank number as an argument. So the two cores work in parallel and rarely wait for each other.

##### The injection place

The central data structure is the **injection place**, a record for one planned pulse. It travels through all steps:

| Step | Added to the injection place |
|---|---|
| Plan | Cylinder, type of injection, desired start angle, time offset with lead time |
| Wake-up | Captured time of the wake-up |
| Scheduling | Start time, duration |
| Setup | End time |
| End | Measured duration. Then the place is free again |

A small ring buffer for each bank keeps the order of the active places. Every interrupt type has its own index in this buffer.

##### The six steps

```mermaid
sequenceDiagram
  participant S as NeoTask_SyncS0 (core 0)
  participant N as Next-injection interrupt
  participant W as Wake-up interrupt
  participant D as Scheduling interrupt
  participant T as Timer channels
  participant E as End interrupt
  S->>N: plan stored, please program
  N->>T: compare with wake-up angle
  T->>W: angle reached, time captured
  W->>N: program the next injection
  W->>D: start scheduling
  D->>T: start and end as times
  T->>E: pulse is finished
  E->>T: read captured edges
```
*Between the plan and the pulse there are several short interrupts. All run on the core of the bank.*

1. **Plan.** `NeoTask_SyncS1` stores the pilot injections, `NeoTask_SyncS0` the main injection and later ones. A task writes only the desired angle and
   the time offset. Then it raises a software interrupt for the bank.
2. **Next injection** (priority 17). The interrupt converts the time offset into an angle at the current speed. It
   subtracts this from the desired angle and gets the **wake-up angle**. It searches all places for the nearest future
   injection and programs only this one into the wake-up channel.
3. **Wake-up** (priority 17). The channel compares with the angle clock. At the match it captures the time.
   The interrupt reads this time, asks for the latest fuel pressure and raises the next interrupt. It
   also requests step 2 for the following injection.
4. **Scheduling** (priority 13). Start time = wake-up time + lead time. The duration is also
   calculated here, with the latest pressure, if the plan has not already set it.
5. **Setup** (same interrupt). The driver writes start and end as absolute times into the output channels.
6. **End** (priority 29). An input channel watches the start line. The interrupt reads its captured edges and calculates the
   real duration.

##### Three good ideas in this design

| Idea | Effect |
|---|---|
| The angle is converted to a time as late as possible | A speed change after the plan has little effect |
| The duration is calculated after the wake-up | The pressure value is very fresh |
| Compare values are absolute times | Interrupt delays do not move the pulse, if the interrupt is ready before the start |

At low speed the engine turns unevenly within one turn. Below a speed limit, an extra interrupt at fixed angle steps repeats
step 2 with the newest speed.

##### Other reference points

Not every injection starts from an angle. A place can also refer to the start or the end of a previous injection of the same
cylinder, or to "now". Such an injection is programmed as a time, because the distance between the two pulses is what matters.

#### 3. Worked Example

The end of our example from notes 01 and 02. All numbers are **invented**: 2,000 rpm = 12° per ms, TDC at 360°, start of the pulse 6°
before TDC, lead time 1.5 ms, duration 0.8 ms. The real driver also adds small corrections for the output stage and can shift a start
to keep a pause after the previous pulse. The example leaves this out.

$$\text{desired start} = 360° - 6° = 354° \qquad \text{lead angle} = 1.5 \cdot 12° = 18°$$
$$\text{wake-up angle} = 354° - 18° = 336°$$

![Timeline from the crank edge at 276 degrees to the output pulse at 354 degrees](assets/03_injector_valve_driver-edge-to-pulse.svg)
*From the edge to the pulse. The four highlights repeat in order.*

| t (ms) | Angle | Where | What |
|---|---|---|---|
| 0.000 | 276.0° | Timer module, then core 4 | Edge is captured and reported, notes 01 and 02 |
| 1.000 | 288.0° | `NeoTask_SyncS0`, core 0, priority 11 | Stores 354° and 1.5 ms |
| 1.020 | 288.2° | Software interrupt, core 4, priority 17 | Programs the wake-up at 336° |
| 5.000 | 336.0° | Wake-up channel | Angle match, captures the time |
| 5.010 | 336.1° | Interrupt, core 4, priority 17 | Reads 5.000 ms, not 5.010 ms |
| 5.030 | 336.4° | Interrupt, core 4, priority 13 | Start = 5.000 + 1.500 = 6.500 ms, end = 6.500 + 0.800 = 7.300 ms |
| 6.500 | 354.0° | Output channel | Pulse on |
| 7.300 | 363.6° | Output channel | Pulse off |
| 7.310 | 363.7° | Interrupt, core 4, priority 29 | Reads the edges, for example 0.801 ms |

Check of the wake-up: (336 − 276) / 12 = 5 ms. The scheduling interrupt is ready long before the start: at 5.03 ms there are still
1.47 ms left. The lead time also covers the software delay.

**What if the speed changes?** Suppose the engine turns at 2,040 rpm, or 12.24° per ms, from t = 1 ms on.

| Method | Calculation | Start | Error |
|---|---|---|---|
| Time fixed at 1 ms, 5.5 ms left | 288 + 5.5 · 12.24 | 355.32° | 1.32° |
| Wake-up at 336°, then 1.5 ms | 336 + 1.5 · 12.24 | 354.36° | 0.36° |

The angle compare removes the error of the first 48°. Only the short time part still has an error.

#### 4. Elsewhere

| Design | Good | Weak |
|---|---|---|
| Angle wake-up, then time pulse (reference package) | Fresh data, exact length | Several interrupts per pulse |
| Start and end as angles | One step, no lead interrupt | Length changes with speed. Good for ignition coils or pumps, not for injectors |
| Separate driver chip that gets commands by SPI | Little load on the microcontroller | Less control over each pulse |

**Related**
- [02 · Engine synchronous control](02_engine_synchronous_control.md)
- [05 · Solenoid valve adaptation](05_solenoid_valve_adaptation.md), where the end of the pulse is an angle
- [IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
