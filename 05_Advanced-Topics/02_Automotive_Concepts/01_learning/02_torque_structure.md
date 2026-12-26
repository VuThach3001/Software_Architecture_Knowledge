---
id: automotive-concepts-n-02-torque-structure
title: Torque structure
kind: concept
packages: [NeoTCE, NeoTME, NeoEngDem]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 3.3, 3.4, 3.5, 5.1, 5.2, 5.3.2, 5.4.1, 6.3.5" }
  code:
    - { package: NeoTCE, path: "NeoTCE/NeoCoETS_TrqCalc" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthSet_TrqCalc" }
    - { package: NeoTCE, path: "NeoTCE/NeoPthLead_TrqCalc" }
    - { package: NeoTME, path: "NeoTME/NeoCnvSet_Trq2Q" }
    - { package: NeoTME, path: "NeoTME/NeoCnvLead_Trq2Q" }
    - { package: NeoTME, path: "NeoTME/NeoActMod_Q2Trq" }
    - { package: NeoTME, path: "NeoTME/NeoActMod_TrqCalc" }
    - { package: NeoEngDem, path: "NeoEngDem" }
status: reviewed
---

# Cornell Notes

## Topic: Torque structure

### Cue Column
- Why do all functions speak in newton metres and not in milligrams of fuel?
- What is the difference between torque at the wheels, at the clutch, at the crankshaft and inside the engine?
- When does a coordinator use a minimum, and when a maximum?
- Why are there two torque paths for one demand?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  D["Driver demand"] --> W["Wheel torque"]
  S["Stability control"] --> W
  W -->|"÷ gear ratio"| C["Clutch torque"]
  G["Gearbox request"] --> C
  C -->|"+ auxiliaries"| K["Crankshaft torque"]
  K -->|"+ engine losses"| I["Inner torque"]
  L["Limits: smoke, engine protection"] --> I
  I --> Q["Fuel mass"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef lim fill:#fff3b0,color:#3d3510
  class D,W,C,K,I,Q app
  class S,G,L lim
```
*The demand moves from the wheels into the engine. At each level other functions can change it (yellow).*

Many functions want something from the engine: the driver, the cruise control, the gearbox, the stability
control, the idle controller. If each of them changed the fuel mass directly, they would have to know the
engine. So they all use one common quantity, the **torque**. Only the last step knows
how this engine makes torque from fuel. If the engine changes, the other functions stay.

##### Four places, four values

| Name | Where | Differs from the row above by |
|---|---|---|
| Wheel torque | At the driven wheels | |
| Clutch torque | Engine output to the drivetrain | Gear ratio and gearbox losses |
| Crankshaft torque | Engine output before the auxiliaries | Alternator, air conditioning, steering pump |
| Inner torque | Produced by the combustion, also called indicated torque | Engine losses, also called *drag loss*: friction and pumping work of the engine |

AUTOSAR uses the same places for its powertrain interfaces. A positive clutch torque means that the engine
drives the vehicle. A negative one means that the wheels turn the engine. The torque that accelerates the
engine's own mass is left out of these signals (EXP_AIPowertrain 3.2).

Watch the **sign of the losses**. This note writes losses as positive numbers and adds them on the way into the engine.
Software can also store them as a negative torque: the smallest possible crankshaft torque, which the engine has
without fuel. AUTOSAR draws this value below zero (3.5). With a stored value of −30 Nm, a crankshaft torque of 130 Nm needs
130 − (−30) = 160 Nm of inner torque.

##### Who wins?

A coordinator receives several requests and produces one value. The rule depends on the kind of
request:

| Kind of request | Example | Rule |
|---|---|---|
| "Not more than" | Traction control, gear shift, engine protection, smoke limit | Minimum |
| "At least" | Drag torque control, so that the wheels do not lock when the driver releases the pedal | Maximum |
| "Add this" | Idle controller, damping of vibrations | Sum |

The order matters. A limit that protects the engine must come after the last maximum. Otherwise a
later request could lift the torque above the limit again. EXP_AIPowertrain 6.3.5 shows
an example for the driver, the longitudinal control and the stability control, and says clearly that it is
not a fixed rule.

A gearbox request can also be **absolute** ("reduce to 60 Nm") or **relative** ("reduce by 60 Nm"). The
receiver must know which one is meant, so the type is part of the interface (3.4).

##### Two paths for one demand

Fuel reacts within one combustion, air needs much longer. So the demand is split:

| Path | Question | Feeds |
|---|---|---|
| Set path | Which torque now? | Fuel mass |
| Lead path | Which torque soon? | Air and pressure set points |

During a gear shift, the set path goes down for a moment. The lead path stays up, because the full torque
is needed again a moment later. The air stays ready.

AUTOSAR calls such paths **fast** and **slow**. The words come from the gasoline engine, where ignition is
fast and air is slow. For a conventional diesel the document sees only the fast request interfaces
as relevant, but it expects that future diesel engines could use both (3.3). Inside the engine software a
turbocharged diesel still has to plan its air ahead, so the idea of two paths helps there too.

##### From fuel back to torque

An engine in a car normally has no torque sensor. The ECU calculates the **actual torque** from
the fuel mass and the efficiency. The gearbox and the stability control receive this value. A wrong model therefore
disturbs their functions too.

#### 2. In the Reference Package

Two packages share the work. `NeoTCE` coordinates torques. `NeoTME` is the **torque model**: it converts
between torque and fuel mass in both directions.

| Component | Job |
|---|---|
| `NeoTCE/NeoCoETS_TrqCalc` | Converts the torque demand to inner torque |
| `NeoTCE/NeoPthSet_TrqCalc` | Set path: the torque for now |
| `NeoTCE/NeoPthLead_TrqCalc` | Lead path: the torque that is expected soon |
| `NeoTME/NeoCnvSet_Trq2Q`, `NeoCnvLead_Trq2Q` | Torque to fuel mass, one per path |
| `NeoTME/NeoActMod_Q2Trq`, `NeoActMod_TrqCalc` | Fuel mass to actual inner torque, then to the crankshaft |
| `NeoEngDem` | Demands and limits of the engine, for example the limit against smoke |

The word *lead* in a name means the slow path, *set* means the fast path.

The details belong to [Engine coordination](../../03_ECU-Software-Architecture/12_Application-Software/06_Engine-Coordination/README.md)
and [Vehicle and powertrain](../../03_ECU-Software-Architecture/12_Application-Software/07_Vehicle-and-Powertrain/README.md).

#### 3. Worked Example

The invented engine of [note 01](01_engine_control_basics.md) at 2,000 rpm. Total gear ratio 8, gearbox
without losses, auxiliaries 10 Nm, engine losses 30 Nm, and 4 Nm per mg of fuel.

**Down to the fuel.** A pedal position of 40 % means 960 Nm at the wheels.

1. Clutch: 960 ÷ 8 = 120 Nm.
2. Crankshaft: 120 + 10 = 130 Nm.
3. Inner torque: 130 + 30 = 160 Nm.
4. Fuel mass: 160 ÷ 4 = 40 mg.

**The air is late.** The driver has just pressed the pedal. There is almost no boost yet, and a cylinder gets only 580 mg of air.
The smoke limit allows λ = 1.2 at the lowest.

| Moment | Air mass | Highest fuel mass | Inner torque possible | Set torque | Clutch |
|---|---|---|---|---|---|
| Just after the pedal | 580 mg | 580 ÷ 17.4 = 33.3 mg | 133 Nm | min(160, 133) = 133 Nm | 93 Nm |
| Turbocharger up to speed | 870 mg | 870 ÷ 17.4 = 50 mg | 200 Nm | min(160, 200) = 160 Nm | 120 Nm |

The divisor is 14.5 × 1.2 = 17.4. The lead path asks for the air of 160 Nm from the first moment. If it used
the limited 133 Nm, it would ask for only 33.3 × 14.5 × 1.5 = 725 mg. The air would then rise in steps, and
the driver would wait longer.

**A gear shift.** The gearbox asks for "not more than 60 Nm at the clutch". The set path gives
min(120, 60) = 60 Nm, so 60 + 10 + 30 = 100 Nm inner torque and 25 mg of fuel. The lead path stays at 160 Nm.

#### 4. Elsewhere

| Structure | Strength | Weakness |
|---|---|---|
| Torque-based | Requests from many functions can be compared | Needs a good engine model |
| Fuel-based (older diesel ECUs) | Simple and direct | Every function must know the engine |
| Hybrid drive | Same coordination, then a split between engine and electric motor | One more level of coordination |

**Related**
- [01 · Engine control basics](01_engine_control_basics.md)
- [05 · Functional safety monitoring concept](05_functional_safety_monitoring_concept.md): the torque comparison
- [Software components and VFB](../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
