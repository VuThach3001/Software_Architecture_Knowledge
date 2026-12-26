---
id: ecu-asw-combustion-n-01-combustion-control
title: Combustion control
kind: concept
packages: [NeoCmbCtl, NeoCmbEst, NeoInjSys]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3, 5.3.1, 5.3.2" }
  code:
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCpp_HeatRels/neocpp_heatrels.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCpp_TqInr/neocpp_tqinr.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoCmbSig_CoorrAg/neocmbsig_coorrag.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoPosnCmb_Mc/neoposncmb_mc.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoPosMCCtl_Gov/neoposmcctl_gov.c" }
status: reviewed
---

# Cornell Notes

## Topic: Combustion control

### Cue Column
- What can an ECU learn from the pressure inside a cylinder?
- What is the centre of combustion, and why is it a good controlled variable?
- Which correction of the injection fits to which feature?
- What does a controller do when its output has reached a limit?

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

| Group | Job |
|---|---|
| `NeoCpp_…` | Cylinder pressure processing |
| `NeoCmbSig_…` | Provide one signal for each feature |
| `NeoPosnCmb_…` | Desired centre of combustion |
| `NeoPSC_Co` | Coordinate the control |
| `NeoPosMCCtl_…` | Control of the centre |
| `NeoTrqInrCtl_…`, `NeoTrqInrAdap_…` | Control of the inner torque, with an adaptation |

The groups follow the loop of part 1: measure, offer a signal, compare, correct. The rest of this part explains each step with textbook
knowledge. The control law of the product is left out on purpose.

##### From voltage to features

Every evaluation of a cylinder pressure needs these steps. In the package, the `NeoCpp_…` folders have this job.

1. **Sample at fixed crank angles.** The volume depends on the angle, so each pressure needs its angle.
2. **Remove the offset.** Many cylinder pressure sensors show only changes well. The absolute level drifts. It can be corrected with a known
   point, for example the intake pressure at the start of the compression.
3. **Calculate the heat** of each step with the formula of part 1, and add up the steps.
4. **Read the features.** The centre is the angle at half of the sum. The work of the gas is the sum of *p* · Δ*V* over the cycle.

The work divided by the displacement is the **mean effective pressure**. It makes engines of different size comparable. For a
four-stroke engine with the total displacement *V*, the inner torque is

$$T = \frac{p_{mean} \cdot V}{4\pi}$$

##### One signal, whatever the source

A pressure sensor in every cylinder is expensive. Torque and centre can also be estimated from the
crankshaft speed ([note 02](02_combustion_estimation.md)). A controller should not care. So it is good practice to put a component between
the sources and the controllers. It offers one centre and one torque per cylinder, and only this component knows the
origin. `NeoCmbSig_…` is the place for it. Which sources exist is the choice of a project.

##### Which correction fits to which feature?

```mermaid
flowchart LR
    PC["NeoPosnCmb<br/>desired centre"] --> PG["NeoPosMCCtl<br/>centre control"]
    SG["NeoCmbSig<br/>actual values"] --> PG
    SG --> TG["NeoTrqInrCtl<br/>torque control"]
    CO["NeoPSC_Co<br/>coordination"] --> TG
    PG --> INJ["NeoInjSys<br/>injection"]
    TG --> INJ
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class PC,SG,PG,CO,TG,INJ app
```
*The packages and groups in the loop. The injection stays the only place that forms the pulses.*

The physics gives a natural pair for each feature. The **start** of the injection moves the centre: earlier fuel burns earlier. The
**quantity** changes the torque: more fuel means more heat. The pairs are not fully independent. A later centre also costs some
torque. So one of the two loops is usually made slower than the other one, and they do not fight each other.

##### What a controller needs here

The usual choice for such a loop is a **PI controller**. The proportional part reacts to the deviation of now. The
integral part remembers the past and removes what remains. Three points are special for a combustion:

- **One result per combustion.** The loop cannot be faster than the engine. It uses the result of one cycle for a later one.
- **Every cylinder is different.** One common correction cannot make the cylinders equal. Each one needs its own memory.
- **Limits.** The injection cannot start at any angle. If the output reaches a limit, the integral part must stop growing. This is called
  **anti-windup**. Without it, the controller would need a long time to return.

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

**Torque.** The engine has three of these cylinders, so *V* = 1.8 l. The inner torque is 160 Nm. The mean effective pressure is
4π × 160 / 0.0018 = 1,117,000 Pa, or **11.2 bar**. The gas does 1,117,000 × 0.0006 = 670 J of work in each cylinder and cycle.
[Note 04](04_misfire_detection.md) uses this value again.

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
