---
id: automotive-concepts-n-01-engine-control-basics
title: Engine control basics
kind: concept
packages: [NeoEpm, NeoTCE, NeoTME, NeoInjSys, NeoInjSet, NeoInjHyd, NeoInjVlv, NeoFlSply, NeoAirMod, NeoBstCtl, NeoCoEng]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1, 5.3.2, 5.4.1, 5.4.2" }
  code:
    - { package: NeoCoEng, path: "NeoCoEng" }
    - { package: NeoTCE, path: "NeoTCE" }
    - { package: NeoTME, path: "NeoTME/NeoCnvSet_Trq2Q" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCtl_qCo" }
    - { package: NeoInjSet, path: "NeoInjSet" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_CalcET" }
    - { package: NeoInjVlv, path: "NeoInjVlv" }
    - { package: NeoFlSply, path: "NeoFlSply" }
    - { package: NeoEpm, path: "NeoEpm" }
status: reviewed
---

# Cornell Notes

## Topic: Engine control basics

### Cue Column
- What sets the torque of a diesel engine: the air or the fuel?
- Why does the air path need a head start?
- Which tasks follow the clock, and which follow the crankshaft?
- How do you get from 160 Nm to a valve opening time?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Pedal"] --> T["Torque demand"]
  T --> F["Fuel mass"]
  T --> A["Air mass"]
  F --> I["Injection"]
  A --> C["Combustion"]
  I --> C
  C --> K["Torque at the<br/>crankshaft"]
  C --> X["Exhaust gas"]
  X -->|"drives the<br/>turbocharger"| A
  classDef app fill:#cfe8ff,color:#152f43
  classDef phy fill:#e0e0e0,color:#222222
  class P,T,F,A,I app
  class C,K,X phy
```
*Blue boxes are read, calculated or commanded by the ECU. Grey boxes are physics. The turbocharger closes a loop: more exhaust energy gives more air.*

A diesel engine sucks in air, compresses it until it is hot, and injects fuel. The fuel ignites
by itself. One working cycle of a cylinder has four strokes (intake, compression, power, exhaust) and
takes **two turns** of the crankshaft.

The engine ECU has one main job: turn a torque demand into the right **fuel mass** and the right
**air mass**, at the right moment. In a diesel, the fuel mass sets the torque. The air must be
sufficient, and it may be more than needed.

##### Words you need

| Term | Meaning |
|---|---|
| Fuel mass | Fuel for one combustion, in mg per injection cycle of one cylinder. Also called *fuel quantity*. |
| Air mass | Fresh air in one cylinder for one combustion, in mg |
| Lambda (λ) | Real air mass ÷ air mass needed to burn all the fuel. Diesel fuel needs about 14.5 mg of air per mg. |
| Rail pressure | Pressure in the common fuel pipe (the *rail*) that feeds all injectors |
| Energising time | How long the injector is switched on. With the rail pressure it decides the fuel mass. |
| Top dead centre (TDC) | Highest piston position. Injection angles are counted from here. |
| Boost pressure | Air pressure after the turbocharger |
| Exhaust gas recirculation (EGR) | Exhaust led back into the intake. It lowers the flame temperature and so the nitrogen oxides (NOx). |

A λ close to 1 leaves too little oxygen in parts of the flame, and soot forms. So a diesel normally
runs with λ clearly above 1.

##### What the ECU moves

| Path | Actuators | Typical sensors | Speed |
|---|---|---|---|
| Fuel | Injectors, high-pressure pump, pressure valve | Rail pressure | From one combustion to the next |
| Air | Turbocharger actuator, EGR valve, throttle flap | Air mass, boost pressure, temperature | Tenths of a second and more |
| Exhaust | Dosing valve, late injections | Temperature, NOx, pressure difference | Seconds to minutes |

The different speeds explain much of the software. Fuel can be cut at once. Air must be
requested early, because the turbocharger has to spin up.

One injection cycle has several parts. A small **pilot** injection prepares the combustion and
makes it quieter. The **main** injection produces the torque. A late **post** injection
can heat the exhaust ([note 03](03_exhaust_aftertreatment_basics.md)).

##### Two clocks

Software in an engine ECU runs in two kinds of rasters:

- **Time-synchronous**: every 5 ms, 10 ms or 100 ms. Pedal, temperatures and controllers fit here.
- **Crank-synchronous**: once per combustion, at a fixed crank angle. Injection must follow the piston,
  so its tasks come faster when the engine turns faster.

The link between both is the engine position. The ECU finds it from the teeth of a wheel on the crankshaft
and a second wheel on the camshaft. The camshaft tells which of the two turns is running. AUTOSAR
describes this function as *Engine Speed and Position* (EXP_AIPowertrain 5.3.1). Its example architecture also
separates the pedal position, the driver request and the torque management of the engine (5.4.2, 5.4.1, 5.3.2).

##### Operating states

The same demand has a different meaning in each state:

| State | Leading question |
|---|---|
| Start | Which fuel mass brings the engine to its own running? |
| Idle | Which torque keeps the speed constant without the driver? |
| Normal running | Which torque does the driver want? |
| Overrun | Can the fuel be cut, because the vehicle pushes the engine? |
| After-run | What must be stored or finished after ignition off? |

#### 2. In the Reference Package

Read the application packages in the order of the picture above. This table is the entry point.
The details are in the linked topics.

| Step | Package | Topic |
|---|---|---|
| Engine state | `NeoCoEng` | [Engine coordination](../../03_ECU-Software-Architecture/12_Application-Software/06_Engine-Coordination/README.md) |
| Torque demand | `NeoTCE` | same |
| Torque to fuel mass | `NeoTME` | same |
| Total fuel mass, then pilot, main and post | `NeoInjSys`, `NeoInjSet` | [Fuel and injection](../../03_ECU-Software-Architecture/12_Application-Software/03_Fuel-and-Injection/README.md) |
| Fuel mass to energising time | `NeoInjHyd` | same |
| Rail pressure | `NeoFlSply` | same |
| Air path | `NeoAirMod`, `NeoBstCtl` | [Air system](../../03_ECU-Software-Architecture/12_Application-Software/02_Air-System/README.md) |
| Engine position, injector power stage | `NeoEpm`, `NeoInjVlv` | [Package atlas, complex drivers](../../03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/README.md) |

The hand-over points are easy to find in the code. `NeoCnvSet_Trq2Q` in `NeoTME` writes the
total fuel mass. `NeoInjCtl_qCo` in `NeoInjSys` reads it and passes it on to the injection
functions. `NeoInjVlv_CalcET` in `NeoInjHyd` calculates the energising time.

The last step is a complex driver and not a normal component, because the injector needs
exact timing on the crank angle.

#### 3. Worked Example

All numbers of this topic belong to one **invented** engine: 3 cylinders of 0.6 litres each. It turns
at 2,000 rpm. The driver presses the pedal, and the software arrives at an *inner torque* of 160 Nm.
[Note 02](02_torque_structure.md) explains this step.

![Five cards from pedal to exhaust: pedal 40 percent, inner torque 160 newton metres, fuel 40 milligrams, air 870 milligrams, exhaust 45.5 grams per second](assets/01_engine_control_basics-pedal-to-exhaust.svg)
*One demand becomes a fuel mass and an air mass. Both leave the engine as exhaust gas.*

| Quantity | Calculation | Result |
|---|---|---|
| Combustions per second | 2,000 ÷ 60 turns × 3 ÷ 2 | 50, one every 20 ms |
| Torque per mg of fuel | 3 × 42 J/mg × 40 % ÷ 4π | 4.0 Nm per mg |
| Fuel mass | 160 Nm ÷ 4.0 Nm/mg | 40 mg |
| Air mass for λ = 1.5 | 40 mg × 14.5 × 1.5 | 870 mg |
| Air in one cylinder at 1 bar and 320 K | 1.089 mg/cm³ × 600 cm³ × 0.9 | 588 mg |
| Boost pressure (absolute) | 870 ÷ 588 | about 1.5 bar |
| Energising time at 50 mg/ms | 40 mg ÷ 50 mg/ms | 0.8 ms |
| Crank angle during injection | 12° per ms × 0.8 ms | 9.6° |
| Exhaust mass flow | (870 + 40) mg × 50 per second | 45.5 g/s |

The second row uses the heating value of the fuel (42 J per mg) and an assumed efficiency of
40 %. The divisor 4π is the angle of two turns. The factor 0.9 says
that the cylinder fills only to 90 %. The calculation assumes that the air behind the charge-air cooler stays at 320 K, that there
is no EGR, that all fuel comes in one injection, and that the injector opens and closes without delay.

Complete burning of 40 mg needs 40 × 14.5 = 580 mg of air. Without a turbocharger the cylinder holds 588 mg. That is
λ = 588 ÷ 580 = 1.0 with the same fuel. The engine would smoke heavily, so the software would have to inject less.

#### 4. Elsewhere

| | Diesel engine | Classic gasoline engine |
|---|---|---|
| What sets the torque | Fuel mass | Air mass, with the fuel matched to it |
| λ | Above 1 and variable | Close to 1 |
| Ignition | By compression heat | By spark, so the ignition angle is one more control |
| Fast torque reduction | Less fuel | Later ignition |
| Exhaust cleaning | Several devices | Three-way catalyst |

An electric motor needs no air path and no preparation time. Its controller sets the torque through the
current.

**Related**
- [02 · Torque structure](02_torque_structure.md)
- [Sensors](../../../02_Software/12_Sensors-and-Actuators/01_Sensors/README.md) and [actuators](../../../02_Software/12_Sensors-and-Actuators/02_Actuators/README.md)
- [OS and scheduling](../../03_ECU-Software-Architecture/09_OS-and-Scheduling/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
