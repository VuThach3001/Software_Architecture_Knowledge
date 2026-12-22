---
id: ecu-asw-fuel-and-injection-n-04-injection-hydraulics
title: Injection hydraulics
kind: flow
packages: [NeoInjHyd, NeoInjSys, NeoInjVlv, NeoFlSply]
sources:
  code:
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_CalcET/neoinjvlv_calcet.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_ProgInj/neoinjvlv_proginj.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjHyd_BPP/neoinjhyd_bpp.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjHyd_CFA/neoinjhyd_cfa.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoQWC_Co/neoqwc_co.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_SOELib/neoinjvlv_soelib.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_QntMin/neoinjvlv_qntmin.c" }
    - { package: NeoInjVlv, path: "NeoInjVlv/NeoInjVlv_Sched/neoinjvlv_sched.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoFlSply_FuDataLib/neoflsply_fudatalib.c" }
status: draft
---

# Cornell Notes

## Topic: Injection hydraulics

### Cue Column
- Which steps lead from milligrams to milliseconds?
- Why does half the pressure not mean double the duration?
- Why is the same duration calculated twice?
- What does a first pulse do to the second one?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Mass<br/>mg"] -->|"density"| V["Volume<br/>mm³"]
  V -->|"rail pressure"| I["Injection<br/>duration"]
  I -->|"opening and<br/>closing delay"| E["Energising<br/>duration"]
  E --> P["Pulse"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef hw fill:#ffd6d6,color:#512321
  class M,V,I,E app
  class P hw
```
*Each arrow is one physical effect. Each effect can be corrected at its own place.*

The set point is a **mass**, because mass decides the energy. The holes of the injector let a **volume** through. So the first step
needs the fuel density, which depends on temperature and pressure.

The second step needs the **flow**, the volume per ms. A higher rail pressure pushes more fuel through the same holes. In the simple model of
a flow through a small hole, the flow grows with the square root of the pressure difference:

$$\text{flow} \sim \sqrt{p}$$

The third step covers the injector itself. The **energising time** is the time with current. The needle opens a little after the
current starts and closes a little after it ends:

$$t_{energise} = t_{injection} + t_{opening\ delay} - t_{closing\ delay}$$

A real injector does not follow these simple formulas exactly. So the software uses measured maps over quantity and pressure. The
formulas still help to check if a result is plausible.

#### 2. In the Reference Package

`NeoInjHyd` has 25 C files. Its core is `NeoInjVlv_CalcET`. It walks through the chain of part 1 in small steps. In addition to the
three steps above it separates the time in which the control valve is open from the time in which the nozzle injects. The
corrections sit at the step where their effect appears:

| Effect | Step | Component |
|---|---|---|
| Difference between cylinders | Mass | `NeoInjVlv_AddBal`, [note 03](03_injection_corrections.md) |
| Tolerance and drift of the injector | Several steps | `NeoIVAdj_Co`, `NeoInjHyd_NCA`, [note 03](03_injection_corrections.md) |
| Pressure in the cylinder works against the fuel | Injection duration, valve-open time, delay | `NeoInjHyd_BPP` |
| Thicker or thinner fuel | Injection duration, valve-open time, delay | `NeoInjHyd_CFA` |
| Pressure wave of an earlier pulse | Injection duration, valve-open time, delay | `NeoQWC_Co` |

The advantage of this structure: a new effect needs new blocks only at the steps where it acts. The other steps stay as they are. The density comes from a data
library for fuel in `NeoFlSply`.

##### One chain, two moments

```mermaid
sequenceDiagram
  participant T as NeoInjSys (task)
  participant H as NeoInjHyd
  participant D as NeoInjVlv (driver)
  T->>H: ask for an estimate
  H->>T: estimated duration, pressure for planning
  T->>H: plan the pulse
  H->>D: start angle, lead time, estimate
  Note over D: wake-up angle is reached
  D->>H: ask for the duration, latest pressure
  H->>D: final duration
  D->>D: program start and end
```
*The task needs a duration for planning. The interrupt needs the right one.*

The chain runs first in the task and later in the interrupt of the driver:

1. **Estimate.** `NeoInjSys` asks for it while it calculates the start of a pulse. Only with a duration can it keep a pause to the next pulse.
   The rail pressure at the moment of the pulse is not known yet. So a filtered or a predicted value is used, depending on the configuration.
2. **Final value.** Shortly before the pulse, the driver calls `NeoInjHyd` with the latest measured pressure. The result goes into the timer.

Both use the same internal function with different inputs. So most corrections are written only once and act on both results. The two values
can still differ: the pressure is newer, and a few steps, such as the share of the balancing, run only in the final calculation. The cost: a
long calculation runs in an interrupt.

##### The start may refer to another pulse

`NeoInjVlv_ProgInj` normally hands over an angle before TDC. It can also refer to the start or the end of an earlier pulse of the same
cylinder. Then the driver keeps the *distance* exact, even if the first pulse moves a little.

##### Pressure waves

When an injector closes, a pressure wave runs through the pipe and back. A second pulse can meet a high or a low point of
this wave and gets more or less fuel. The effect depends on the distance between the pulses and on the pressure. `NeoQWC_Co` describes this
wave with calibrated data and gives a correction. `NeoInjVlv_SOELib` calculates the smallest allowed distance between two
pulses, and `NeoInjVlv_QntMin` the smallest quantity that the injector can dose.

#### 3. Worked Example

The corrected main quantity of note 03 is 37.8 mg. The planned start is 354°. All numbers are **invented**: density
0.8 mg/mm³, nominal flow 62.5 mm³ per ms at 1,000 bar, learned factor 0.945, both delays 0.3 ms.

| Step | Calculation | Result |
|---|---|---|
| Mass to volume | 37.8 ÷ 0.8 | 47.25 mm³ |
| Nominal injection duration | 47.25 ÷ 62.5 | 0.756 ms |
| Learned factor | 0.756 ÷ 0.945 | 0.800 ms |
| Delays | 0.800 + 0.3 − 0.3 | **0.800 ms** |

This is the pulse in the driver note: current on at 354°, off after 0.8 ms at 354° + 0.8 · 12° = 363.6°. The needle moves later,
from 357.6° to 367.2°.

The pilot goes the same way: 4.2 mg are 5.25 mm³. This gives 5.25 ÷ 62.5 ÷ 0.945 = 0.089 ms.

**Now the pressure drops.** The estimate in `NeoTask_SyncS0` used 1,000 bar. When the driver asks, the sensor
shows 810 bar. The delays are kept equal here.

$$\sqrt{\frac{810}{1000}} = 0.9 \qquad \text{flow} = 62.5 \cdot 0.9 = 56.25 \text{ mm³ per ms}$$

| | Old estimate used | Final calculation |
|---|---|---|
| Duration | 0.800 ms | 47.25 ÷ 56.25 ÷ 0.945 = 0.889 ms |
| Delivered mass | 0.800 · 56.25 · 0.945 · 0.8 = 34.0 mg | 37.8 mg |
| Error | −10 % | 0 % |
| End of the pulse | 363.6° | 354° + 0.889 · 12° = 364.7° |

The pressure is 19 % lower, but the duration grows only by 11 %. This is the effect of the square root. The second calculation
has prevented an error of 10 % in the fuel quantity.

**Unequal delays.** With a closing delay of 0.35 ms the energising time would be 0.8 + 0.3 − 0.35 = 0.75 ms. If the delay grew by 0.05 ms and
nobody noticed, a pilot of 0.089 ms would become 0.139 ms, or 56 % longer. Small pulses are the most sensitive ones.

#### 4. Elsewhere

| Method | Good for | Limit |
|---|---|---|
| One map: duration over quantity and pressure | Simple injectors, few pulses | All effects are mixed in one map |
| Chain of physical steps | Many corrections, several injector types | More computing time |
| Model of the pipe with pressure in real time | Research, sensors in the injector | Very high computing load |

Gasoline port injection uses a constant pressure difference. There the duration is nearly a straight line over the quantity,
plus a battery-dependent delay.

**Related**
- [03 · Injection corrections](03_injection_corrections.md)
- [05 · Fuel supply and rail pressure](05_fuel_supply_and_rail_pressure.md)
- [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md) (wake-up and pulse)

### Summary Section
<!-- Written by me, from memory, after practising. -->
