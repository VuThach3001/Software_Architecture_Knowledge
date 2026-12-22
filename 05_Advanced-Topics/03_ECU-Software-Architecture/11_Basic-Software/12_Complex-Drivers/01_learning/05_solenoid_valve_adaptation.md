---
id: ecu-bsw-complex-drivers-n-05-solenoid-valve-adaptation
title: Solenoid valve adaptation
kind: concept
packages: [NeoESVlv, NeoEpm, NeoCDShdG, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "6.2, 7.3.3, 7.4" }
  code:
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVSys_CtrlSt" }
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVSys_Bas" }
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVAdpn_SwtTiOn" }
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVAdpn_TrncPulnPerd" }
    - { package: NeoESVlv, path: "NeoESVlv/NeoESVPs_Hw" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched", symbols: [NeoTask_C1_Q1_2ms] }
status: draft
---

# Cornell Notes

## Topic: Solenoid valve adaptation

### Cue Column
- What does this valve control, and why does its closing angle matter?
- Why must the driver learn the switching time of each valve?
- What is the difference between control and adaptation?
- Where does a learned value live, and how is it used again?
- Why does the pulse start as a time but end as an angle?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  N["Nominal time<br/>from maps"] --> SUM(("+"))
  L["Learned offset<br/>from memory"] --> SUM
  SUM --> A["Start angle"]
  A --> V["Valve closes"]
  V --> M["Measure the<br/>real switching time"]
  M -->|"plausible?"| L
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef mem fill:#e6d9ff,color:#302448
  classDef hw fill:#ffd6d6,color:#512321
  class N,SUM,A,M cdd
  class L mem
  class V hw
```
*Each measurement improves the learned offset, and the offset moves the next start angle.*

A high-pressure fuel pump has a piston that a cam on a shaft moves. A **solenoid valve** decides how much of each stroke goes into the
high-pressure side. When the valve closes early in the stroke, the pump delivers much. When it closes late, it delivers
little. So the *closing angle* sets the quantity.

The driver cannot set the closing angle directly. It switches on the current, and the valve closes some time later. This
**switch-on time** differs from valve to valve and changes with voltage, temperature and age. **Adaptation** means that the
driver measures the real value and remembers the difference to the expected one.

#### 2. In the Reference Package

`NeoESVlv` has 15 C files. Their folder names show three groups and a small library:

| Group | Task |
|---|---|
| System | Calculate angles, times and current levels for the next pulse |
| Adaptation | Learn properties of the valve |
| Power stage | Program the timer module, talk to the driver chip, read measurements |
| Library | Convert between angle and time |

##### Two worlds with different clocks

```mermaid
flowchart TB
  subgraph S["2 ms task on core 1"]
    R["Read results<br/>of the last pulse"] --> C["Calculate angles"]
    C --> U["Copy the parameter set<br/>under a lock"]
  end
  subgraph H["Interrupts on core 3"]
    G["Lead interrupt<br/>program the pulse"] --> E["End interrupt<br/>plan the next lead"]
    E --> G
  end
  U -->|"newest complete set"| G
  E -->|"counter, measurement"| R
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef hw fill:#ffd6d6,color:#512321
  class R,C,U cdd
  class G,E hw
```
*The calculation follows the time, the pulses follow the crankshaft. A copied parameter set connects them.*

The system part runs every 2 ms in `NeoTask_C1_Q1_2ms`. It does not know when the next pulse comes. The interrupts run on core 3 with
priority 14 and follow the pump. Usually several calculations happen between two pulses, and their number changes with speed. This
is no problem, because the interrupt always takes the newest complete parameter set. The lock ensures that it never sees half of an old set
and half of a new one. The CDD guideline asks for this protection of shared data (6.2). It also allows a driver to cross
core borders for its own internal communication (7.4).

##### Calculating the start angle

Angles are counted backwards from the top dead centre of the pump. A larger number is therefore earlier.

1. The requested fuel quantity gives the closing angle.
2. Maps give the nominal switch-on time for battery voltage and speed, with corrections for temperature and pressure.
3. The learned offset is added.
4. The sum is converted to an angle at the current speed and added to the closing angle. This is the start angle.

##### What is learned

| Function | Learns |
|---|---|
| Switch-on time | Difference between the measured and the nominal time |
| Shortened pull-in phase | How long the high current must really flow |
| Brake pulse | The current level of a short extra pulse in the switch-off phase |

The code does not explain the purpose of the last two. In general, a shorter high-current phase reduces heat, and a brake pulse
slows the moving part, which reduces noise and wear.

A coordinator releases either the shortened pull-in phase or the brake pulse for learning, never both. The switch-on time
has its own release conditions. A plausible explanation: with two changes at once, nobody could tell which one had which effect.

##### Learning the switch-on time

The offset is not one number. It is stored in a map with **three axes**: closing angle, speed and battery voltage. For each
new measurement the function goes through these steps:

1. Read the measured switch-on time.
2. Check that it is plausible, for example inside fixed limits and matching the battery voltage.
3. Calculate measured time − nominal time.
4. If learning is released and the pulse is finished, update the map near the current operating point. Otherwise
   only read the map.

So the driver always *uses* the learned value but only sometimes *changes* it. The map survives the power-off. The package
writes learned values through an adapter for non-volatile data in the memory package. The guideline names NvM as the only entry to the
standard memory stack (7.3.3).

##### Start as time, end as angle

The hardware part works with a **lead interrupt**, similar to the wake-up of the injector driver:

1. The end interrupt of the last pulse calculates the angle of the next lead interrupt and programs it.
2. At this angle, the lead interrupt converts the remaining angle to a time and writes the pulse:
   start = time compare, end = **angle compare**.
3. The end interrupt counts the pulse and asks for the measurement.

Why can the end be an angle? This is an explanation, not a statement in the code: the closing angle sets the quantity, not the
length of the pulse. At the end of the pulse the valve is already closed. It only had to stay closed until a certain position of
the pump.

Between two pulses the speed can change. The 2 ms task can therefore stop the waiting lead interrupt and program it
again with a new angle, but only if it is not too close.

#### 3. Worked Example

**All numbers are invented.** Speed 2,000 rpm = 12° of the crankshaft per ms. Angles are crankshaft angles before the pump's top dead centre.

**Learning.** The nominal time is 1.50 ms, the measured time 1.60 ms.

$$\text{offset} = 1.60 - 1.50 = +0.10\ \text{ms}$$

We assume that the map takes over the full value. The real function changes it in smaller steps.

**Next pulse.** The valve must be closed 40° before the top dead centre.

| Quantity | Without adaptation | With adaptation |
|---|---|---|
| Expected switch-on time | 1.50 ms | 1.50 + 0.10 = 1.60 ms |
| As angle, · 12°/ms | 18.0° | 19.2° |
| Start angle | 40 + 18 = 58.0° | 40 + 19.2 = 59.2° |
| Real closing angle (valve needs 1.60 ms) | 58 − 19.2 = 38.8° | 59.2 − 19.2 = 40.0° |

Without adaptation the valve closes 1.2° too late. At 3,000 rpm (18° per ms) the same 0.10 ms would be 1.8°. The error in time is constant,
but the error in angle grows with speed.

**Programming.** The high-current phase lasts 2.0 ms. It ends at 59.2 − 2.0 · 12 = 35.2°. The lead interrupt comes at 90°.

1. Remaining angle to the end of this phase: 90 − 35.2 = 54.8°.
2. As time: 54.8 / 12 = 4.567 ms.
3. Start of the pulse: now + 4.567 − 2.0 = now + 2.567 ms.
4. Check: 2.567 · 12 = 30.8°, and 90 − 30.8 = 59.2°. This is the start angle from the table.

#### 4. Elsewhere

| Method | Idea | Cost |
|---|---|---|
| Learned map (reference package) | Remember the difference for each operating point | Memory, release conditions, plausibility checks |
| Closed-loop control only | A pressure controller corrects every error | No memory, but each change of operating point starts with an error |
| Calibration at the end of the production line | Measure each valve once and store the value | Does not follow ageing |

Real systems often combine them: the adaptation removes the slow error, and the controller handles the rest.

**Related**
- [03 · Injector valve driver](03_injector_valve_driver.md)
- [06 · Timer module helper library](06_timer_module_helper_library.md)
- [Memory stack](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/README.md)
- [IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
