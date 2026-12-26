---
id: ecu-asw-fuel-and-injection-n-05-fuel-supply-and-rail-pressure
title: Fuel supply and rail pressure
kind: concept
packages: [NeoFlSply, NeoInjHyd]
sources:
  code:
    - { package: NeoFlSply, path: "NeoFlSply/NeoRailP_DDCo/neorailp_ddco.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoRailP_VDCo/neorailp_vdco.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoMeUn_DDCo/neomeun_ddco.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoPCV_DDCo/neopcv_ddco.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoLPSys_PSet/neolpsys_pset.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoLPSys_PCtl/neolpsys_pctl.c" }
    - { package: NeoFlSply, path: "NeoFlSply/NeoFlSys_FlCons/neoflsys_flcons.c" }
status: reviewed
---

# Cornell Notes

## Topic: Fuel supply and rail pressure

### Cue Column
- Why does every injection disturb the rail pressure?
- Which of the two actuators saves energy, and which one is fast in the other direction?
- What does a feed-forward value do that a controller cannot do?
- What must every driver of a coil actuator take care of?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Tank"] --> L["Pre-supply<br/>pump"]
  L --> U["Metering<br/>unit"]
  U --> H["High-pressure<br/>pump"]
  H --> R["Rail"]
  R --> I["Injectors"]
  R --> V["Pressure<br/>control valve"]
  V --> T
  R -.->|"pressure"| C["Controller"]
  C -.-> U
  C -.-> V
  classDef app fill:#cfe8ff,color:#152f43
  classDef hw fill:#ffd6d6,color:#512321
  class C app
  class T,L,U,H,R,I,V hw
```
*Solid lines are fuel, dotted lines are signals. One actuator works before the rail, the other one after it.*

The **rail** is a thick pipe that stores fuel under high pressure for all injectors. The pressure
stays constant only if as much fuel comes in as goes out:

- **In**: the high-pressure pump.
- **Out**: the injections, small leaks, and the pressure control valve if it is open.

Fuel can hardly be compressed. A small missing volume $\Delta V$ therefore changes the pressure a lot:

$$\Delta p = \frac{K}{V_{rail}} \cdot \Delta V$$

$K$ is the stiffness of the fuel (bulk modulus).

##### Two usual actuators

| | Metering unit | Pressure control valve |
|---|---|---|
| Position | Before the high-pressure pump | At the rail, back to the tank |
| Effect | The pump gets only the fuel it needs | Lets fuel out of the rail |
| Good at | Saving energy | Lowering the pressure quickly |
| Weak at | Lowering the pressure | Efficiency, because the released fuel was compressed for nothing and becomes hot |

A system can have one of them or both. Then the software decides which one leads.

##### The loop

A textbook loop has two parts. The **feed-forward** part calculates the fuel that is needed anyway, from the injected
quantity and the expected leaks. The **controller** compares the measured pressure with the set point and
corrects the remaining error.

#### 2. In the Reference Package

`NeoFlSply` has 34 C files. The prefixes of the folders show the main groups:

| Prefix | Group |
|---|---|
| `NeoRailP_...` | Rail pressure sensor |
| `NeoRail_...` | Rail functions: selection of inputs, monitoring, service tests |
| `NeoMeUn_...`, `NeoPCV_...` | Drivers for actuators of the rail pressure |
| `NeoLPSys_...`, `NeoPSP...` | The low-pressure side: pressure and pump |
| `NeoFuelP_...`, `NeoFuelT_...` | Values of the low fuel pressure and of the fuel temperature |
| `NeoFlSys_...` | Fuel demand and consumption |

##### Measure and drive

```mermaid
flowchart LR
  S["NeoRailP<br/>measured pressure"] --> C["Controller<br/>compares with<br/>the set point"]
  C -->|"demand"| M["NeoMeUn_DDCo"]
  C -->|"demand"| P["NeoPCV_DDCo"]
  M --> Y["Rail"]
  P --> Y
  Y --> S
  S --> I["NeoInjHyd<br/>duration"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef hw fill:#ffd6d6,color:#512321
  class S,C,M,P,I app
  class Y hw
```
*The general loop with the places of the package. A project uses only the parts that its hardware has.*

The sensor and actuator components of `NeoFlSply` know the hardware. The pressure is their output, and the demands are their
inputs. They do not need to know how a demand was calculated. The interface consists of few values, so one side can change without
the other.

##### From a demand to a current

`NeoMeUn_DDCo` and `NeoPCV_DDCo` are the drivers of the two actuators. Metering units and pressure control valves are usually coils. Any driver
of a coil has to deal with the same physics:

| Problem | Usual answer |
|---|---|
| The force depends on the current, but the ECU switches a voltage | Pulse width modulation (PWM): the share of the on-time sets the average current |
| Battery voltage and coil temperature change the current | Correct the duty cycle, or measure the current and control it |
| Demand and flow are not proportional | A curve that makes the actuator linear |
| A coil reacts slowly | Allow for the delay in the controller |

This list is general. It is not a description of the two components.

##### The pressure signal

`NeoRailP_DDCo` turns the sensor signal into a pressure. `NeoRailP_VDCo` offers the value to the rest of the software.

The pressure is never quite calm. It pulses with the pump strokes and the injections. If a slow task takes one sample now and then, it sees
random points of this pulsation. The general answer is to sample much faster than the pulsation, or always at the same crank angle, and to
form an average. A controller likes the calm average. The calculation of a duration needs the value of this moment.

##### The low-pressure side

The high-pressure pump can only compress the fuel that arrives. The folders `NeoLPSys_...` have the job to keep the pressure before the pump
right. The idea is the same as for the rail: `NeoLPSys_PSet` stands for the set point and `NeoLPSys_PCtl` for the control. Too little pressure
lets bubbles form in the fuel. Too much costs electrical energy.

##### Monitoring

Fuel under high pressure is dangerous if a pipe leaks. Several components therefore watch the rail pressure. Their purpose is to notice a
pressure that does not fit the set point and to start a reaction. This note does not describe their rules.

#### 3. Worked Example

All numbers are **invented**. The rail holds 20 cm³ = 20,000 mm³, and $K$ = 20,000 bar. So 1 mm³ changes the pressure by 1 bar.

**Fuel balance.** On average a combustion needs 40 mg, or 40 ÷ 0.8 = 50 mm³. The leaks take 20 mm³ in the same time. Without the pump the
pressure would fall by 70 bar with each combustion. The feed-forward value is therefore 70 mm³ for each combustion. With 50 combustions
per second this is 3,500 mm³ per second, or 12.6 litres per hour.

**Set point rises from 1,000 to 1,050 bar.** The controller adds 0.4 mm³ for each bar of error, once per combustion:

| Combustion | Error before | Extra fuel | Error after |
|---|---|---|---|
| 1 | 50 bar | 20 mm³ | 30 bar |
| 2 | 30 bar | 12 mm³ | 18 bar |
| 3 | 18 bar | 7.2 mm³ | 10.8 bar |
| 4 | 10.8 bar | 4.32 mm³ | 6.48 bar |

**The leaks are really 24 mm³.** The feed-forward is now 4 mm³ too small. The controller must add these 4 mm³ all the time. For this it needs a
permanent error of 4 ÷ 0.4 = 10 bar. An **integral part** solves the problem: it adds up the error until it delivers the 4 mm³ alone.
Then the error can go to zero.

**Set point falls from 1,050 to 950 bar, without injection.** The metering unit can only stop the supply. The leaks of 20 mm³ lower the
pressure by 20 bar for each combustion distance of 20 ms. This takes 5 steps or 100 ms. If the pressure control valve lets out another
30 mm³ in each step, it takes 100 ÷ 50 = 2 steps or 40 ms. This is why many systems have both.

What happens to an injection during this time? Its duration must follow the real pressure and not the set point.
[Note 04](04_injection_hydraulics.md) calculates the error of an old pressure value.

#### 4. Elsewhere

| System | How the pressure is made |
|---|---|
| Common rail with metering unit only | Efficient and simple, slow pressure reduction |
| Common rail with control valve only | Fast, but the pump always works at full delivery |
| Unit injector | No rail. A cam makes the pressure in each injector, so pressure depends on speed |
| Direct gasoline injection | Also a rail, at a much lower pressure. Usually a solenoid valve at the pump |

**Related**
- [04 · Injection hydraulics](04_injection_hydraulics.md)
- [06 · Fuel devices](06_fuel_devices.md)
- [Actuators](../../../../../02_Software/12_Sensors-and-Actuators/02_Actuators/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
