---
id: ecu-asw-combustion-n-01-combustion-control
title: Combustion control
kind: concept
packages: [NeoCmbCtl, NeoCmbEst, NeoInjSys]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3, 5.3.1, 5.3.2" }
  code:
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCpp_DftlHeatRels/neocpp_dftlheatrels.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCpp_HeatRels/neocpp_heatrels.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCpp_TqInr/neocpp_tqinr.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCmbSig_CoorrAg/neocmbsig_coorrag.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoPosnCmb_Mc/neoposncmb_mc.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoPosMCCtl_Gov/neoposmcctl_gov.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoTrqInrAdap_Adap/neotrqinradap_adap.c" }
status: draft
---

# Cornell Notes

## Topic: Combustion control

### Cue Column
- What can an ECU learn from the pressure inside a cylinder?
- What is the centre of combustion, and why is it a good controlled variable?
- Which two control loops does the package close for each cylinder?
- Why does the controller need a learned start value?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    I["Injection<br/>start and quantity"] --> C["Combustion"]
    C --> P["Cylinder<br/>pressure"]
    P --> F["Features<br/>centre, torque"]
    F --> G["Controller<br/>per cylinder"]
    D["Desired<br/>values"] --> G
    G --> I
    classDef phy fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class C,P phy
    class I,F,G,D app
```
*A closed loop around the combustion: the result of one combustion corrects a later injection of the same cylinder.*

Without feedback, the ECU injects and trusts that the combustion follows. Injectors age, fuels differ
and no two cylinders are equal. **Combustion control** looks at the result and corrects the injection.

The best witness is the pressure in the cylinder. Two features matter most:

- The **centre of combustion** is the crank angle at which half of the heat has been released. If it is
  too early, pressure and noise rise. If it is too late, energy leaves with the exhaust gas.
- The **inner torque** is the work of the gas on the piston, expressed as a torque.

The heat follows from the first law of thermodynamics. Between two samples, pressure *p* and volume *V*
change by small steps:

$$\Delta Q = \frac{\kappa}{\kappa-1}\,p\,\Delta V + \frac{1}{\kappa-1}\,V\,\Delta p$$

κ (kappa) is a property of the gas, about 1.3 to 1.4. The volume is known from the crank angle, so a
pressure sensor and the engine position are enough. The basic terms, such as top dead centre (TDC) and
main injection, are explained in [Automotive Concepts](../../../../02_Automotive_Concepts/README.md).

AUTOSAR places such functions in the composition for the combustion engine (`EXP_AIPowertrain` 5.3).
Engine position (5.3.1) and torque realization (5.3.2) have their own components. Cylinder pressure is
not a separate component there, so its design is left to the supplier.

#### 2. In the Reference Package

`NeoCmbCtl` has 34 C files. The first part of a folder name shows the job:

| Group | Job | Result |
|---|---|---|
| `NeoCpp_…` | Cylinder pressure processing | Heat, centre of combustion, inner torque |
| `NeoCmbSig_…` | Choose the source of a feature | One centre and one torque per cylinder |
| `NeoPosnCmb_…` | Form the desired centre | Desired angle per cylinder |
| `NeoPSC_Co` | Coordinate the control | Active cylinder, desired torque, states |
| `NeoPosMCCtl_…` | Control the centre | Correction for the injection start |
| `NeoTrqInrCtl_…` | Control the inner torque | Correction for the main quantity |
| `NeoTrqInrAdap_…` | Learn controller values | Start values for the torque controller |

##### From voltage to heat

Sampling, sensor correction and offset removal come first. Then the features share one buffer. The same
memory holds the sensor voltage, then pressure, then the heat of each step, and finally the summed heat. Each step
overwrites the one before, which saves RAM. It also fixes the order: a component that needs pressure must
run before the heat calculation.

1. `NeoCpp_PFeat` converts the voltage to pressure and reads features such as the maximum and the mean
   effective pressure.
2. `NeoCpp_TqInr` turns the mean effective pressure into inner torque.
3. `NeoCpp_DftlHeatRels` calculates the heat of each step from two neighbouring pressures. The volume
   terms are prepared in two tables over the crank angle, so no volume is computed at run time.
4. `NeoCpp_HeatRels` adds up the steps and searches the angle at which the wanted share is reached.

##### Two sources for one signal

A pressure sensor in every cylinder is expensive. Torque and centre can also be estimated from the
crankshaft speed ([note 02](02_combustion_estimation.md)). `NeoCmbSig_CoorrTq` and `NeoCmbSig_CoorrAg` choose
between both sources. The controllers read only the chosen signal. They do not need to know where it
came from. Which sensors exist is the choice of a project.

##### Two loops per cylinder

```mermaid
flowchart LR
    PC["NeoPosnCmb<br/>desired centre"] --> PG["NeoPosMCCtl_Gov"]
    SA["NeoCmbSig_CoorrAg<br/>actual centre"] --> PG
    PG -->|"start"| INJ["NeoInjSys<br/>main injection"]
    CO["NeoPSC_Co<br/>desired torque"] --> TG["NeoTrqInrCtl_Gov"]
    ST["NeoCmbSig_CoorrTq<br/>actual torque"] --> TG
    TG -->|"quantity"| INJ
    TG --> AD["NeoTrqInrAdap<br/>learned values"]
    AD -->|"start value"| TG
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class PC,SA,PG,INJ,CO,ST,TG,AD app
```
*One loop moves the injection start, the other one changes the quantity. The learned value shortens the way for the torque loop.*

Both controllers are **PI controllers**. The proportional part reacts to the deviation of now. The
integral part remembers the past and removes what remains. Each cylinder has its own integrator.

The injection functions supply the allowed range of the correction. When the output reaches its bound,
the controller sets the integrator back to a matching value. This is called **anti-windup**. Without it,
the integrator would continue to grow and would need a long time to return.

The gains are calculated by separate `…_Par` components, and start values by `…_Calc` components. So the
control law stays short, and the calibration data sit in one place.

##### Schedule

The control runs in `NeoTask_SyncS0`, which is tied to the crankshaft and not to time. A part of the
pressure processing runs in `NeoTask_SyncS1`. One pass serves one active cylinder.

#### 3. Worked Example

![Four steps: pressure is measured, heat is summed, the centre at half of the heat is found at 8.8 degrees, and the controller moves the injection 0.4 degrees earlier](assets/01_combustion_control-pressure-to-correction.svg)
*From a pressure trace to a corrected injection start. The numbers are the ones calculated below.*

All numbers are invented. The cylinder has 0.6 l displacement, κ is 1.4. The factors are then 3.5 and 2.5.
One bar times one litre is 100 J.

| Angle after TDC | Volume | Pressure | Heat of the step | Sum |
|---|---|---|---|---|
| 0° | 0.0400 l | 60 bar | – | 0 J |
| 4° | 0.0410 l | 75 bar | 175 J | 175 J |
| 8° | 0.0438 l | 100 bar | 351 J | 526 J |
| 12° | 0.0485 l | 115 bar | 350 J | 876 J |
| 16° | 0.0550 l | 110 bar | 191 J | 1,067 J |
| 20° | 0.0634 l | 95 bar | 79 J | 1,147 J |
| 24° | 0.0734 l | 80 bar | 50 J | 1,197 J |

**First step, checked.** Use mean values between 0° and 4°:
3.5 × 67.5 × 0.0010 + 2.5 × 0.0405 × 15 = 0.236 + 1.519 = 1.755 bar·l, which is 175 J.

**Centre.** Half of 1,197 J is 598 J. The sum is 526 J at 8° and 876 J at 12°. Interpolate:
8° + 4° × (598 − 526) / 350 = **8.8° after TDC**.

**Control.** The desired centre is 8.0°. To keep it short, use only an integrator that adds half of the
deviation, and assume that the centre moves exactly like the injection start.

| Combustion | Centre | Deviation | New correction |
|---|---|---|---|
| 1 | 8.8° | −0.8° | −0.4° |
| 2 | 8.4° | −0.4° | −0.6° |
| 3 | 8.2° | −0.2° | −0.7° |
| 4 | 8.1° | −0.1° | −0.75° |

A negative correction means an earlier injection. The deviation halves each time.

#### 4. Elsewhere

Many engines have no combustion feedback. They use maps for the injection start and trust narrow
tolerances. This is cheaper, but the calibration must leave a margin for the worst injector.

Another choice is the feature itself. Some systems control the angle of the pressure maximum. It needs
no heat calculation, but it is less clear when the compression alone already creates a high peak.

**Related**
- [02 · Combustion estimation](02_combustion_estimation.md)
- [Fuel and Injection](../../03_Fuel-and-Injection/README.md)
- [Engine Coordination](../../06_Engine-Coordination/README.md)
- [Combustion system packages](../../../18_Package-Atlas/03_Combustion-System/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
