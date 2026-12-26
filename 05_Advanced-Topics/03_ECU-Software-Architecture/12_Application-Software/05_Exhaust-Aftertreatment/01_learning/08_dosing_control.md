---
id: ecu-asw-exhaust-aftertreatment-n-08-dosing-control
title: Dosing control
kind: concept
packages: [NeoDnoxCtl, NeoSCRDev, NeoDosCpt]
sources:
  code:
    - { package: NeoDnoxCtl, path: "NeoDnoxCtl" }
    - { package: NeoSCRDev, path: "NeoSCRDev" }
    - { package: NeoDosCpt, path: "NeoDosCpt" }
status: reviewed
---

# Cornell Notes

## Topic: Dosing control

### Cue Column
- How does urea solution become ammonia?
- Which steps lead from a NOx flow to an opening time?
- Why does the pressure belong in the calculation?
- How do three packages share the work?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  N["NOx flow"] --> A["Ammonia<br/>flow"]
  A --> U["Urea solution<br/>mass flow"]
  U --> T["Opening time<br/>of the valve"]
  T --> V["Dosing valve"]
  P["Pressure"] --> T
  K["Tank, pump,<br/>line"] --> P
  K --> V
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  classDef phy fill:#e0e0e0,color:#222222
  class N,A,U,T app
  class V,K phy
  class P cdd
```
*The upper path calculates how much is needed. The lower path keeps liquid and pressure ready.*

[Note 07](07_scr_catalyst_and_control.md) explains how much ammonia the catalyst needs. **Dosing control** brings this amount into the exhaust pipe.

##### From solution to ammonia
Nobody wants to carry pure ammonia in a car. So the tank contains a solution of 32.5 % urea in water (standard ISO 22241). In the hot gas three things happen:

1. The water evaporates.
2. The urea breaks up (*thermolysis*): $(NH_2)_2CO \rightarrow NH_3 + HNCO$
3. The isocyanic acid reacts with water (*hydrolysis*): $HNCO + H_2O \rightarrow NH_3 + CO_2$

So **one urea molecule gives two ammonia molecules**. The steps need heat, time and a good mixture with the gas. If the spray meets a wall that is too cold,
solid deposits can form.

##### From mass to opening time
The valve is either open or closed. In a fixed period it opens once, and the opening time sets the mass. The flow through the open
valve follows the square root of the pressure difference:

$$t_{open} = \frac{m_{period}}{\dot m_0 \cdot \sqrt{\Delta p / \Delta p_0}}$$

$\dot m_0$ is the flow at the reference pressure $\Delta p_0$. A real valve also needs a short time to open and to close, so very small quantities are less accurate.

##### The liquid side

| Part | Task |
|---|---|
| Tank with sensor | Stores the solution, reports level, temperature and concentration |
| Heaters | The solution freezes at about −11 °C, and only liquid can be dosed |
| Pump | Builds up and keeps the pressure |
| Pressure sensor | Gives the measured value for the pressure control and for the formula above |
| Valve | Brings the liquid into the gas as a fine spray |

Water grows by about 9 % when it freezes. The design of tank and lines must allow for it.

#### 2. In the Reference Package

| Package | Share of the work |
|---|---|
| `NeoDnoxCtl` | Control of the dosing system |
| `NeoSCRDev` | Devices of the SCR system |
| `NeoDosCpt` | Complex driver of the dosing system |

The division follows a general pattern: a **control** package decides, a **device** package wraps the electrical parts, and a **complex driver**
produces signals with exact timing. Diagnosis belongs to the packages.

The layers of the driver are part of the topic [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md).
This note does not describe how the packages work inside. Scheduling, calibration and fault management work as in [note 01](01_exhaust_model.md).

#### 3. Worked Example

All flows, pressures and times are invented. The molar masses are real. The gas carries 1.0 mmol/s of NOx, half NO and half NO₂. The invented catalyst removes 95 % of it, with one NH₃ per NOx. (The small part of the NO₂ that the filter used in [note 05](05_particulate_filter.md) is ignored here.)

| Step | Calculation | Result |
|---|---|---|
| 1. Ammonia | 1.0 × 0.95 × 1 | 0.95 mmol/s |
| 2. Urea | 0.95 ÷ 2 = 0.475 mmol/s, times 60.06 mg/mmol | 28.5 mg/s |
| 3. Solution | 28.5 ÷ 0.325 | **87.8 mg/s** |
| 4. Volume | 87.8 mg/s ÷ 1.09 mg/µl | 80.5 µl/s, or 0.29 litres per hour |

**Opening time.** The period is 1 s. The open valve lets 1.0 g/s pass at 500 kPa.

1. At 500 kPa: 87.8 mg ÷ 1000 mg/s = **88 ms**.
2. The pressure falls to 405 kPa. The factor is √(405 ÷ 500) = 0.9, so the valve gives only 900 mg/s.
3. New time: 87.8 ÷ 900 = **98 ms**.

**What if the software ignored the pressure?** The valve would stay open for 88 ms, and only 0.9 × 87.8 = 79 mg would flow. The ammonia
falls to 0.855 mmol/s. If all of it reacts, 0.145 mmol/s of NOx are left instead of 0.05. A small error of 10 % in the quantity gives nearly **three times** more NOx
behind the catalyst. The store of [note 07](07_scr_catalyst_and_control.md) hides this error only for a while.

#### 4. Elsewhere

| Alternative | Difference |
|---|---|
| Dosing with compressed air | Air carries the solution and makes the spray. Known from older trucks. |
| Solid ammonia store | A salt binds the ammonia and releases it as a gas when heated. No water has to evaporate. |
| Fuel injector | The same principle of time and pressure, with much higher pressure and synchronous to the crankshaft |

**Related**
- [07 · SCR catalyst and control](07_scr_catalyst_and_control.md)
- [03 · Exhaust devices](03_exhaust_devices.md)
- [Fuel and Injection](../../03_Fuel-and-Injection/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
