---
id: ecu-bsw-complex-drivers-n-05-solenoid-valve-adaptation
title: Solenoid valve adaptation
kind: concept
packages: [NeoESVlv, NeoCDShdG]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "6.2, 7.3.3, 7.4" }
  code:
    - { package: NeoESVlv, path: "NeoESVlv" }
    - { package: NeoCDShdG, path: "NeoCDShdG/NeoCDShdG_GTMLib" }
status: reviewed
---

# Cornell Notes

## Topic: Solenoid valve adaptation

### Cue Column
- Why is there a delay between the electrical pulse and the movement of a valve?
- What is the difference between control and adaptation?
- Which steps does every adaptation need?
- How do a periodic calculation and an irregular interrupt share their data?
- Why does a driver learn in small steps?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  N["Expected delay<br/>from a model or map"] --> SUM(("+"))
  L["Learned offset<br/>from memory"] --> SUM
  SUM --> A["Start of<br/>the pulse"]
  A --> V["Valve moves"]
  V --> M["Measure the<br/>real delay"]
  M -->|"plausible?"| L
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef mem fill:#e6d9ff,color:#302448
  classDef hw fill:#ffd6d6,color:#512321
  class N,SUM,A,M cdd
  class L mem
  class V hw
```
*Each measurement improves the learned offset, and the offset moves the start of the next pulse.*

A **solenoid valve** is a coil that moves a needle or a piston. The driver switches on the voltage, but the valve does not move at
once. The current must rise first, because the coil is an inductance. Only when the magnetic force is larger than the
spring force does the valve move. The time between both moments is the **switching delay**.

The delay is not a constant:

| Influence | Effect |
|---|---|
| Lower supply voltage | The current rises more slowly, so the delay is longer |
| Higher coil temperature | The resistance is higher and the current is smaller, so the delay is longer |
| Production tolerance | Two valves of the same type have different delays |
| Age and wear | The delay changes slowly over the years |

The first two can be calculated from measured values. The last two are not known in advance. **Adaptation** means that the
driver measures the real value and remembers the difference to the expected one.

A **controller** also corrects errors, but it forgets. It reacts to the error of this moment. An adaptation remembers what it
has learned, so the next start is already correct.

#### 2. In the Reference Package

`NeoESVlv` contains such a driver. Its folder names show three groups and a small library:

| Group | Task |
|---|---|
| System | Calculate times and current levels for the next pulse |
| Adaptation | Learn properties of the valve |
| Power stage | Program the timer module, talk to the driver chip, read measurements |
| Library | Conversions that the other groups share |

The division is a good pattern. The adaptation can be tested without hardware, because only the power stage touches the timer.
This note explains the principle. The details of the control are left out on purpose.

##### Two worlds with different clocks

```mermaid
flowchart TB
  subgraph S["Periodic task"]
    R["Read results<br/>of the last pulse"] --> C["Calculate<br/>the next pulse"]
    C --> U["Copy the parameter set<br/>under a lock"]
  end
  subgraph H["Interrupts of the actuator"]
    G["Program the pulse"] --> E["End of the pulse"]
    E --> G
  end
  U -->|"newest complete set"| G
  E -->|"counter, measurement"| R
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef hw fill:#ffd6d6,color:#512321
  class R,C,U cdd
  class G,E hw
```
*The calculation follows the time, the pulses follow the machine. A copied parameter set connects them.*

The calculation runs in a fixed period. The pulses come when the machine needs them. So there can be several calculations between two
pulses, or none. This is no problem if the interrupt always takes the newest **complete** parameter set. A lock ensures
that it never sees half of an old set and half of a new one. The CDD guideline asks for this protection of shared data
(6.2). It also allows a driver to cross core borders for its own internal communication (7.4).

##### The steps of an adaptation

These steps are general. You find them in almost every learning function:

1. **Measure.** Get the real value, for example the switching delay from the current curve
   ([note 04](04_dosing_components.md)).
2. **Check.** Is the value plausible? A disturbed measurement must not be learned.
3. **Compare.** Difference = measured value − expected value.
4. **Decide.** Learn only when the conditions are steady. Otherwise the difference describes the situation and not the valve.
5. **Update.** Move the stored offset a small step towards the difference.
6. **Store.** Keep the offset when the power goes off. The guideline names NvM as the only entry to the standard memory
   stack (7.3.3).

Using and learning are two different things. The driver *uses* the stored offset for every pulse. It *changes* the offset only
when steps 2 and 4 allow it.

##### One number or a map

The offset can be one number for each valve. This is enough when the error is the same everywhere. If the error depends on the
operating point, the offset becomes a **map**: one value for each region. A map is more exact, but each region must be
visited before it has learned something.

When a driver learns more than one property, it should not learn them at the same moment. With two changes at once, nobody can
tell which one had which effect.

#### 3. Worked Example

The example is the **invented** electric drive of [note 04](04_dosing_components.md) with its oil valve. **All numbers are invented.**

- The valve must be open 50.0 ms after the start of each cycle.
- The expected delay is 4.0 ms. This valve really needs 4.8 ms.
- Plausible measurements lie between 2 ms and 7 ms.
- The driver takes over one quarter of the remaining difference in each step.

$$\text{new offset} = \text{old offset} + 0.25 \cdot (\text{measured} - \text{expected} - \text{old offset})$$

| Cycle | Old offset | Pulse starts at | Valve opens at | Measured | New offset |
|---|---|---|---|---|---|
| 1 | 0 ms | 50 − 4.0 = 46.00 ms | 50.80 ms | 4.8 ms | 0.20 ms |
| 2 | 0.20 ms | 45.80 ms | 50.60 ms | 4.8 ms | 0.35 ms |
| 3 | 0.35 ms | 45.65 ms | 50.45 ms | 9.0 ms, disturbed | 0.35 ms |
| 4 | 0.35 ms | 45.65 ms | 50.45 ms | 4.8 ms | 0.4625 ms |

**Cycle 2 in detail.** The difference is 4.8 − 4.0 = 0.8 ms. The offset is 0.20 ms, so 0.60 ms are missing. A quarter of this
is 0.15 ms, and 0.20 + 0.15 = 0.35 ms.

**Cycle 3** shows the plausibility check. The measurement of 9.0 ms is outside the limits, so the offset stays the same. Without
the check, the new offset would be 0.35 + 0.25 · (9.0 − 4.0 − 0.35) = 1.5125 ms. The next pulse would open the valve
0.71 ms too early. One disturbed value would do more harm than all cycles before did good.

**Why not take over the full difference at once?** Then one step would be enough for a perfect measurement. But every
measurement has some noise, and the full step would copy the noise into the memory. A small step averages over several
cycles. The price is time: after four cycles there is still an error of 0.80 − 0.4625 = 0.3375 ms.

#### 4. Elsewhere

| Method | Idea | Cost |
|---|---|---|
| Learned offset or map | Remember the difference | Memory, conditions for learning, plausibility checks |
| Closed-loop control only | A controller corrects every error | No memory, but each change of operating point starts with an error |
| Calibration at the end of the production line | Measure each valve once and store the value | Does not follow ageing |

Real systems often combine them: the adaptation removes the slow error, and the controller handles the rest.

**Related**
- [03 · Injector valve driver](03_injector_valve_driver.md)
- [04 · Dosing components](04_dosing_components.md)
- [06 · Timer module helper library](06_timer_module_helper_library.md)
- [Memory stack](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/README.md)
- [IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
