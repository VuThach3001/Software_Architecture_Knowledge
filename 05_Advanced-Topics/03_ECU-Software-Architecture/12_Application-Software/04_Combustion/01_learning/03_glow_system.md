---
id: ecu-asw-combustion-n-03-glow-system
title: Glow system
kind: concept
packages: [NeoGlwSys, NeoCoEng]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.3" }
  code:
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_StM/neoglwctl_stm.c" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_PwrCtl/neoglwctl_pwrctl.c" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwCtl_ActrCtl/neoglwctl_actrctl.c" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwPlg_DD/neoglwplg_dd.c" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwPlg_DD_DigIn/neoglwplg_dd_digin.c" }
    - { package: NeoGlwSys, path: "NeoGlwSys/NeoGlwPlg_HwDrvr/neoglwplg_hwdrvr.c" }
status: draft
---

# Cornell Notes

## Topic: Glow system

### Cue Column
- Why does a cold diesel engine need help to ignite?
- Which three questions does the glow software answer, one after the other?
- Why is the duty cycle the square of a voltage ratio?
- How does the ECU know that a glow plug works?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    P["Which phase<br/>of the glowing?"] --> V["How much<br/>voltage?"]
    V --> S["On or off,<br/>lamp, output"]
    S --> D["Device driver"]
    D --> H["Glow plug"]
    H -.->|"feedback"| D
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef drv fill:#d9f2d9,color:#152f43
    classDef phy fill:#e0e0e0,color:#222222
    class P,V,S app
    class D drv
    class H phy
```
*Phase, voltage, output: three simple questions in a fixed order. The device driver hides which electronics do the switching.*

A diesel engine has no spark. The air becomes hot by compression, and the fuel ignites in the hot air. In
a cold engine the cylinder walls take the heat away, and the fuel may burn badly or not at all.

A **glow plug** is a small electric heater that reaches into the combustion chamber. It makes a hot spot
where the fuel can ignite. Textbooks name these phases:

| Phase | Purpose |
|---|---|
| Pre-glow | Heat the plug before the starter turns |
| Ready | Keep the plug hot until the driver starts |
| Start glow | Support the first combustions |
| Post-glow | Make the running cold engine smoother and quieter |
| Intermediate glow | Support the combustion again later |

A **metal** or **ceramic** plug of modern design is made for less voltage than the battery supplies. A
short high voltage heats it quickly. Then the ECU must reduce the average voltage by switching rapidly,
which is called **pulse-width modulation** (PWM). The share of the on-time is the **duty cycle**.

The glow software uses engine temperature, air pressure and battery voltage. AUTOSAR collects such shared
values in a component for miscellaneous engine data (`EXP_AIPowertrain` 5.3.3). It says openly that the
use of these interfaces is not standardized.

#### 2. In the Reference Package

`NeoGlwSys` has six C files in two groups. `NeoGlwCtl` is the control part, `NeoGlwPlg` the device part.

| Component | Job | Task period |
|---|---|---|
| `NeoGlwCtl_StM` | Decides the phase with a state machine | 100 ms, a small part 10 ms |
| `NeoGlwCtl_PwrCtl` | Calculates the voltage for the plug | 100 ms |
| `NeoGlwCtl_ActrCtl` | Releases the output, controls the lamp, counts the glow cycles | 100 ms |
| `NeoGlwPlg_DD` | Drives the output | 50 ms |
| `NeoGlwPlg_DD_DigIn` | Reads the feedback of the glow electronics | 10 ms and 50 ms |
| `NeoGlwPlg_HwDrvr` | Sets timer and measuring points of the PWM | called by others |

The periods fit the physics. A plug needs far longer than 100 ms to change its temperature. The
feedback line carries short pulses, so it is read faster.

##### The state machine

The states of `NeoGlwCtl_StM` follow the textbook phases. There are additional states for "wait for the
temperature", for a stop-start pause and for the time after the engine was switched off. When and how long
a state is active is calibration of the project and is not part of this note.

The state machine has readers outside the package too. The remaining pre-glow time goes to the engine state
coordination in `NeoCoEng`, so other functions know that the engine start is being prepared.

##### Voltage, not power

`NeoGlwCtl_PwrCtl` works with the voltage that the plug shall see. It takes the value for the phase from
maps. During the fast heating it also adds up the energy that went into the plug. The plug has no
temperature sensor, so the energy serves as a picture of its temperature.

`NeoGlwCtl_ActrCtl` writes one message with this voltage. The value zero means off.

##### One message, several kinds of electronics

```mermaid
flowchart TB
    U["Voltage request"] --> DD["NeoGlwPlg_DD"]
    DD -->|"standard voltage"| R["Relay:<br/>on or off"]
    DD -->|"low voltage"| G["Glow control unit:<br/>duty cycle"]
    DD -->|"per plug"| B["Smart unit:<br/>one duty cycle<br/>for each plug"]
    R --> FB["NeoGlwPlg_DD_DigIn<br/>diagnosis"]
    G --> FB
    B --> FB
    classDef drv fill:#d9f2d9,color:#152f43
    classDef phy fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class U app
    class DD,FB drv
    class R,G,B phy
```
*The control part stays the same. The device driver translates the request for the electronics that the project chose.*

This is the main design idea of the package. The switch between the variants is partly a compile-time and
partly a calibration decision. The control part sees none of it.

A **glow control unit** is a small electronic box with one power switch per plug. The ECU sends it a duty
cycle on one wire. The box answers on a second wire with a pattern of bits: which plug has an open line,
which has a short circuit. `NeoGlwPlg_DD_DigIn` decodes this pattern and reports faults to the
fault management. It is by far the largest C file of the package.

##### Measuring at the right moment

If the ECU itself makes the PWM, `NeoGlwPlg_HwDrvr` uses two timer channels. One switches the output. The
other one starts the voltage measurement, once while the output is on and once while it is off. A
measurement at a random time would mix both values.

#### 3. Worked Example

All numbers are invented. The plug has 0.9 Ω when it is hot. It shall be heated as if it were connected to
a constant 6 V. The battery has 12 V.

**Power wanted.** P = U² / R = 6² / 0.9 = **40 W**.

**Duty cycle.** While the output is on, the full battery voltage heats the plug with 12² / 0.9 = 160 W.
So it may be on for 40 / 160 = 25 % of the time. The resistance cancels out:

`duty cycle = (wanted voltage / battery voltage)²` = (6 / 12)² = **0.25**

A simple ratio of 6 / 12 = 0.5 would be wrong. It would give 80 W, twice the wanted power.

**The starter pulls the battery down to 10 V.**

- New duty cycle: (6 / 10)² = **0.36**. The plug still gets 40 W.
- With the old 0.25 it would get only 0.25 × 10² / 0.9 = **27.8 W**, just when the engine needs the heat.

That is why the device driver can include the battery voltage of the moment in the duty cycle.

#### 4. Elsewhere

A petrol engine has no glow plugs, because the spark ignites the mixture. Large diesel engines often heat
the intake air instead, with a grid heater or a flame starter in the intake pipe. One heater then serves all
cylinders, but it warms the whole air flow and not only the place of the ignition.

A glow plug with a built-in pressure sensor combines this topic with [note 01](01_combustion_control.md): one hole in
the cylinder head, two functions.

**Related**
- [01 · Combustion control](01_combustion_control.md)
- [Engine Coordination](../../06_Engine-Coordination/README.md)
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
