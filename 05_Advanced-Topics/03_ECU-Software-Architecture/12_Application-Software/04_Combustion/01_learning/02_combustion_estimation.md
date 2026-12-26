---
id: ecu-asw-combustion-n-02-combustion-estimation
title: Combustion estimation
kind: concept
packages: [NeoCmbEst, NeoCmbCtl, NeoInjSys, NeoInjHyd, NeoEpm]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1, 5.3.2" }
  code:
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPMdl_Adpr/neocmbpmdl_adpr.c" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPMdl_InjChartc/neocmbpmdl_injchartc.c" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPMdl_PCalcn/neocmbpmdl_pcalcn.c" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPosn_CalcPosn/neocmbposn_calcposn.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjHyd_BPP/neoinjhyd_bpp.c" }
status: reviewed
---

# Cornell Notes

## Topic: Combustion estimation

### Cue Column
- How can the crankshaft speed tell something about one combustion?
- Why look at a frequency and not at single speed values?
- What does a cylinder pressure model need as input?
- Why does the injection need a predicted pressure and not a measured one?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph B["Backward: from the effect"]
        N["Crankshaft<br/>speed ripple"] --> T["Torque and centre<br/>of the last combustion"]
    end
    subgraph F["Forward: from the cause"]
        Q["Air, fuel,<br/>injection plan"] --> P["Pressure expected<br/>at a crank angle"]
    end
    classDef phy fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class N,Q phy
    class T,P app
```
*Two ways to know a combustion without measuring it: look back at its effect, or calculate ahead from its cause.*

[Note 01](01_combustion_control.md) used a pressure sensor. A sensor costs money, needs a place in the cylinder
head and must survive there. An **estimation** gets a similar value from signals that exist anyway.

**Backward.** Each combustion pushes the crankshaft. The speed rises after a combustion and falls while
the next cylinder compresses its gas. This **ripple** has the frequency of the combustions. A strong
combustion makes a large ripple. A late combustion shifts it. So the amplitude tells mainly about the
torque, and the phase mainly about the centre of combustion.

A single speed value is disturbed by noise. A **Fourier transform** compares many values with one sine
and one cosine wave and keeps only the part with the wanted frequency. The result has two numbers, a
cosine part (*real*) and a sine part (*imaginary*).

The textbook way from tooth times to torque has four steps:

1. Convert the times between the teeth of the crankshaft wheel to speed.
2. Remove the slow trend, because an accelerating engine also changes its speed.
3. Filter the ripple with the frequency of the combustions.
4. Convert amplitude and phase with maps that were measured on a test bench.

Tooth times must be precise for this. [Note 05](05_torque_correction.md) shows why.

**Forward.** A model starts with the gas in the cylinder, compresses it along the known volume curve and
adds heat according to the planned injections. The result is a pressure for a crank angle, also for one
that is still ahead.

Engine position and speed, the base of both ways, are a component of their own in the AUTOSAR example
architecture (`EXP_AIPowertrain` 5.3.1). Torque determination belongs to 5.3.2.

#### 2. In the Reference Package

`NeoCmbEst` has four C files. Three of them build the forward way, one belongs to the backward way:

| Component | Way | Job |
|---|---|---|
| `NeoCmbPMdl_InjChartc` | Forward | Describes the planned injections for the model |
| `NeoCmbPMdl_PCalcn` | Forward | The pressure model |
| `NeoCmbPMdl_Adpr` | Forward | Interface between the model and its users |
| `NeoCmbPosn_CalcPosn` | Backward | The centre of combustion from the crankshaft speed |

```mermaid
flowchart LR
    EP["NeoEpm<br/>crankshaft speed"] --> BW["NeoCmbEst<br/>backward part"]
    BW -->|"centre"| CC["NeoCmbCtl<br/>combustion control"]
    IS["NeoInjSys<br/>injection plan"] --> FW["NeoCmbEst<br/>forward part"]
    FW -->|"pressure"| IH["NeoInjHyd<br/>injection duration"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef cd fill:#fff3b0,color:#152f43
    class BW,CC,IS,FW,IH app
    class EP cd
```
*Two parts with different users: the control wants to know what happened, the injection wants to know what will happen.*

This note shows the places and the general methods. It does not describe the models of the product.

##### The backward part and its user

The estimated centre goes to `NeoCmbCtl`. There it is one possible source for the combustion control
([note 01](01_combustion_control.md)). The controller behind it reads one signal and does not depend on the source.

An estimated value has another quality than a measured one. It is good to know its weak points before it is used:

| Question | Pressure sensor | Estimation from the speed |
|---|---|---|
| What is seen? | The gas in one cylinder | The sum of all torques at the crankshaft |
| Who disturbs? | Drift and offset of the sensor | Driveline, load changes, errors of the toothed wheel |
| What must be calibrated? | The sensor | Maps for each engine type, because inertia and stiffness decide the ripple |

##### The forward part and its user

`NeoInjHyd_BPP` uses the predicted pressure. The pressure in the cylinder works against the fuel at the nozzle,
and `NeoInjHyd` corrects the injection for this
([Fuel and Injection](../../03_Fuel-and-Injection/README.md)). It needs the pressure *before* the fuel
flows, so no measurement of this combustion can help. That is the strength of the forward way.

A textbook model of this kind has three building blocks:

1. **Start state.** The air mass and temperature in the cylinder when the intake valves close.
2. **Compression.** Without combustion, *p* · *V*ⁿ stays constant. The exponent *n* is about 1.3 to 1.4.
3. **Combustion.** Each planned injection adds heat after a short delay. The formula of note 01 is used the other way round: heat goes in,
   and the pressure comes out.

##### A model with several users

A model costs computing time, and several functions may want a value from it. Two general rules keep the cost low. A user should
ask for the crank angles that it needs and not for a whole curve. And an interface between model and users should collect the wishes, so
that the same angle is not calculated twice.

#### 3. Worked Example

All numbers are invented.

**Backward.** The speed is sampled four times per combustion, at a quarter of the period each. The
cosine wave has the values 1, 0, −1, 0. The sine wave has 0, 1, 0, −1.

| Sample | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| Cylinder A | 1,990 | 2,000 | 2,010 | 2,000 rpm |
| Cylinder B | 1,994 | 2,000 | 2,006 | 2,000 rpm |

- A, cosine part: (1,990 − 2,010) / 4 = −5 rpm. Sine part: (2,000 − 2,000) / 4 = 0.
- The amplitude of the wave is twice the size of this value: 10 rpm.
- B, cosine part: (1,994 − 2,006) / 4 = −3 rpm. The amplitude is 6 rpm.

Assume that the map gives 16 Nm of inner torque per rpm of amplitude at this speed:

- A: 16 × 10 = **160 Nm**
- B: 16 × 6 = **96 Nm**

Both cylinders have the same mean speed of 2,000 rpm. Only the ripple shows the difference.

**Forward, compression.** The cylinder of note 01 has a volume of 0.040 l at TDC. The compression starts at 0.640 l with 1.5 bar. With
*n* = 1.33, the pressure at TDC without combustion is 1.5 × (0.640 / 0.040)^1.33 = 1.5 × 40 = **60 bar**. This is the first value of the table in
note 01.

**Forward, use.** The rail pressure is 1,000 bar. The model predicts 60 bar in the cylinder at one
injection and 100 bar at another. The fuel is driven by the difference: 940 bar and 900 bar. The flow
grows with the square root of the pressure difference, so the second injection has
√(900 / 940) = 0.978 of the first flow. That is about **2.2 % less fuel** in the same time.

#### 4. Elsewhere

A pressure sensor per cylinder replaces the backward way and gives a full curve. A mixed design uses one
sensor for one cylinder and estimates the others from the speed. The measured cylinder can then also
check the estimation.

The estimation from the speed has a natural limit. At high speed the crankshaft stores more energy and
the same combustion changes the speed less. A soft driveline or a rough road adds vibrations with
similar frequencies.

A neural network can replace the maps. It handles more inputs, but it is harder to explain why it gives
a certain value.

**Related**
- [01 · Combustion control](01_combustion_control.md)
- [05 · Torque correction](05_torque_correction.md)
- [Fuel and Injection](../../03_Fuel-and-Injection/README.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
