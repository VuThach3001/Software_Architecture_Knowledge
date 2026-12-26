---
id: ecu-asw-fuel-and-injection-n-04-injection-hydraulics
title: Injection hydraulics
kind: flow
packages: [NeoInjHyd, NeoInjSys, NeoInjCor, NeoInjVlv, NeoFlSply]
sources:
  code:
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_CalcET/neoinjvlv_calcet.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_ProgInj/neoinjvlv_proginj.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjHyd_BPP/neoinjhyd_bpp.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjHyd_CFA/neoinjhyd_cfa.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoQWC_Co/neoqwc_co.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_SOELib/neoinjvlv_soelib.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_QntMin/neoinjvlv_qntmin.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoFlSply_FuDataLib/neoflsply_fudatalib.c" }
status: reviewed
---

# Cornell Notes

## Topic: Injection hydraulics

### Cue Column
- Which steps lead from milligrams to milliseconds?
- Why does half the pressure not mean double the duration?
- What changes when the duration is calculated later?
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

`NeoInjHyd` has 25 C files. It stands between the planning of the pulses and the driver:

```mermaid
flowchart LR
  S["NeoInjSys<br/>quantity, start"] --> H["NeoInjHyd<br/>duration"]
  P["NeoFlSply<br/>pressure,<br/>fuel data"] --> H
  C["NeoInjCor<br/>balancing"] --> H
  H --> D["NeoInjVlv<br/>driver"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class S,P,C,H app
  class D cdd
```
*`NeoInjHyd` is the only package here that must know how an injector behaves.*

The names of the component folders show which effects have a place in the package:

| Component | Job |
|---|---|
| `NeoInjVlv_CalcET` | The conversion from quantity to energising time |
| `NeoInjVlv_AddBal`, `NeoIVAdj_Co`, `NeoInjHyd_NCA` | Corrections for cylinder and injector, [note 03](03_injection_corrections.md) |
| `NeoInjHyd_BPP` | Pressure in the cylinder, which works against the fuel |
| `NeoInjHyd_CFA` | Thicker or thinner fuel |
| `NeoQWC_Co` | Pressure wave of an earlier pulse |
| `NeoInjVlv_SOELib` | Smallest distance between two pulses |
| `NeoInjVlv_QntMin` | Smallest quantity that the injector can dose |
| `NeoInjVlv_ProgInj` | Hand-over of the plan to the driver |

One component for each physical effect has a clear advantage. An effect can be calibrated, tested or removed alone. The fuel
density comes from a data library in `NeoFlSply`, so all users calculate with the same fuel.

##### Early or late?

The duration depends on the rail pressure at the moment of the pulse. But the planning needs a duration too, because it must keep a pause
between two pulses. Every injection system has to solve this conflict:

| Moment of the calculation | Good | Weak |
|---|---|---|
| Early, with the plan | The pause can be checked, no work in an interrupt | The pressure is only expected |
| Late, just before the pulse | The pressure is measured and fresh | A long calculation at a bad time |
| Both: first an expected value, then the final one | Safe plan and right quantity | Twice the computing time, both results must fit together |

For the third way, one common function for both moments is a good idea. Then a correction is written only once. How a product divides the
work is a decision of its designers. Part 3 calculates what a fresh pressure is worth.

##### Pressure waves

When an injector closes, a pressure wave runs through the pipe and back. A second pulse can meet a high or a low point of
this wave and gets more or less fuel. The effect depends on the distance between the pulses and on the pressure. A correction for it needs
measured data of the real pipes, because length and diameter decide the rhythm of the wave.

The same wave explains why the *distance* between two close pulses matters more than their angles. If the first pulse moves a little, the
second one should move with it.

##### Back pressure and fuel properties

The formula of part 1 uses a pressure *difference*. The pressure in the cylinder rises during compression, so a pulse near TDC meets more
resistance than an early pilot. [Combustion estimation](../../04_Combustion/README.md) explains how a model can predict this
pressure. Cold fuel is thicker. It flows more slowly through narrow holes and also slows the needle down.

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

**Now the pressure drops.** The plan was made with 1,000 bar. Shortly before the pulse, the sensor
shows 810 bar. The delays are kept equal here.

$$\sqrt{\frac{810}{1000}} = 0.9 \qquad \text{flow} = 62.5 \cdot 0.9 = 56.25 \text{ mm³ per ms}$$

| | Early duration used | Calculated again with 810 bar |
|---|---|---|
| Duration | 0.800 ms | 47.25 ÷ 56.25 ÷ 0.945 = 0.889 ms |
| Delivered mass | 0.800 · 56.25 · 0.945 · 0.8 = 34.0 mg | 37.8 mg |
| Error | −10 % | 0 % |
| End of the pulse | 363.6° | 354° + 0.889 · 12° = 364.7° |

The pressure is 19 % lower, but the duration grows only by 11 %. This is the effect of the square root. With the old
duration, the fuel quantity would be 10 % too small.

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
