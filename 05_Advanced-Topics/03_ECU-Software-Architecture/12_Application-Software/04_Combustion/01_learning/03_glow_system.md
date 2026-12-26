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
status: reviewed
---

# Cornell Notes

## Topic: Glow system

### Cue Column
- Why does a cold diesel engine need help to ignite?
- Why can the electrical energy stand for the temperature of a plug?
- Why is the duty cycle the square of a voltage ratio?
- Where is the border between glow control and device driver?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    P["Which phase<br/>of the glowing?"] --> V["How much<br/>heat?"]
    V --> S["On or off,<br/>lamp"]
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
*Phase, heat, output: a simple general chain. The device driver hides which electronics do the switching.*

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

A plug normally has no temperature sensor. A textbook answer is to add up the electrical **energy** that went into it. A certain energy
belongs to a certain temperature, as long as the plug does not lose much heat at the same time.

Whether an engine needs glowing depends above all on its temperature. AUTOSAR collects such shared
values in a component for miscellaneous engine data (`EXP_AIPowertrain` 5.3.3). It says openly that the
use of these interfaces is not standardized.

#### 2. In the Reference Package

`NeoGlwSys` has six C files in two groups. `NeoGlwCtl` is the control part, `NeoGlwPlg` the device part.

| Component | Job |
|---|---|
| `NeoGlwCtl_StM` | The phase of the glowing |
| `NeoGlwCtl_PwrCtl` | How strongly the plug is heated |
| `NeoGlwCtl_ActrCtl` | The request to the output and the lamp |
| `NeoGlwPlg_DD`, `NeoGlwPlg_HwDrvr` | Drive the output |
| `NeoGlwPlg_DD_DigIn` | Read the feedback |

```mermaid
flowchart LR
    CE["NeoCoEng<br/>engine state"] <--> C["NeoGlwCtl<br/>control part"]
    C -->|"request"| D["NeoGlwPlg<br/>device part"]
    D --> E["Glow electronics<br/>and plugs"]
    E -.->|"feedback"| D
    D -->|"faults"| FM["Fault<br/>management"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef drv fill:#d9f2d9,color:#152f43
    classDef phy fill:#e0e0e0,color:#222222
    classDef srv fill:#e6d9ff,color:#152f43
    class CE,C app
    class D drv
    class E phy
    class FM srv
```
*The control part knows the engine. The device part knows the electronics.*

The rest of this part explains the method in general. When and how long the product glows is calibration of a project and is not part of
this note.

##### A state machine for the phases

The phases of part 1 follow each other, and events decide when the next one begins: ignition on, starter turns, engine runs. A **state
machine** fits this well. It is always in exactly one phase, and each change has a clear reason. Other functions can read the phase. The
engine coordination in `NeoCoEng`, for example, must know that an engine start is being prepared.

Slow rasters are enough for such a function. The driver turns the key once, and a plug needs seconds to change its temperature.

##### One request, different electronics

There are several usual ways to switch a glow plug:

| Electronics | What it can do |
|---|---|
| Relay | Only on and off, for all plugs together |
| Power switches in a control unit of their own | PWM, often for each plug alone, and a report about faults |
| Power switches in the ECU | PWM, the ECU must measure and protect them itself |

The control part should not need to know this. It says what it wants, and the device part translates it for the
electronics of the project. This is the idea of device encapsulation, as in the
[fuel devices](../../03_Fuel-and-Injection/README.md). If a project changes the electronics, only the device part changes.

##### Is the plug alive?

A broken plug makes a cold start harder, but nobody sees it. The electrical signs are simple. No current means an open line. Far
too much current means a short circuit. The device part evaluates such signs and reports a fault to the
[fault management](../../../11_Basic-Software/09_Fault-Management/README.md).

With PWM, the moment of a measurement matters. During the on-time the full current flows, during the off-time none. A
measurement at a random time would mix both. The general answer is to start the measurement at a fixed point of the PWM period.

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

So a good driver uses the battery voltage of the moment for the duty cycle.

**The fast heating.** The cold plug shall get 400 J as quickly as possible. For simplicity, its resistance stays 0.9 Ω. With the full 12 V it gets
160 W, so 400 / 160 = **2.5 s** are enough. With 40 W it would take 10 s. The driver would have to wait four times as long.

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
