---
id: ecu-asw-vehicle-and-powertrain-n-01-powertrain-coordination
title: Powertrain coordination
kind: concept
packages: [NeoPwrTrn]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.4, 5.1, 5.2, 6.1, 6.3.2" }
  code:
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoTra_GearInfo/neotra_gearinfo.c" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPT_Grip/neopt_grip.c" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPT_TrqRat/neopt_trqrat.c" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPtCoornEng_ModCmb/neoptcoorneng_modcmb.c" }
    - { package: NeoPwrTrn, path: "NeoPwrTrn/NeoPtCoornSpd_CmbEng/neoptcoornspd_cmbeng.c" }
status: reviewed
---

# Cornell Notes

## Topic: Powertrain coordination

### Cue Column
- Which questions does a powertrain coordinator answer?
- Why does the engine software need to know the gear and the state of the clutch?
- Why is "the gear" more than one value?
- What happens to speed and torque when the gear changes?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    W["Wishes: driver, vehicle,<br/>gearbox"] --> P["Powertrain coordinator"]
    P --> M["Operating mode<br/>run or stand still?"]
    P --> T["Torque<br/>how much at the clutch?"]
    P --> N["Speed<br/>which engine speed?"]
    P --> R["Ratio<br/>which gear?"]
    M --> E["Engine and<br/>gearbox functions"]
    T --> E
    N --> E
    R --> E
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class W,P,M,T,N,R,E app
```
*One coordinator answers four questions, so that the engine and the gearbox do not work against each other.*

The **powertrain** is everything between the fuel tank and the driven wheels: engine, clutch or converter,
gearbox and axle drive. Each part has its own functions. A coordinator above them decides what the whole chain
shall do.

AUTOSAR describes this coordinator as a composition with four groups of functions: operation mode, torque,
speed and ratio (`EXP_AIPowertrain` 5.1). Two remarks in the document are easy to miss:

- The coordinator chooses the ratio, but the transmission system carries it out (5.1, 5.2).
- It is not one component. Its functions shall be divided into several sub-components (6.3.2).

A software component is also not the same as a control unit (6.1). The four answers can be calculated in one
ECU or in several. The functions that use an answer should not notice the difference.

#### 2. In the Reference Package

`NeoPwrTrn` holds the powertrain side of this picture. It is not one large coordinator. Several components each
provide one kind of information about the powertrain, and the engine functions read it.

##### Four questions, several components

| Question | Component | What it provides |
|---|---|---|
| Mode | `NeoPtCoornEng_ModCmb` | Desired operating mode of the engine |
| Speed | `NeoPtCoornSpd_CmbEng` | Desired engine speed |
| Torque | `NeoPT_TrqRat` | Torque ratio between engine and wheel |
| Ratio | `NeoTra_GearInfo` | Information about the gear and the shift |
| Connection | `NeoPT_Grip` | State of the connection between engine and wheels |

The table follows the four AUTOSAR groups and adds one more line, the connection. Without it, the other answers
are hard to use: a torque ratio has a meaning for the vehicle only when engine and wheels are connected.

##### One owner for each value

Each of these values has one owner. A function that needs the torque ratio takes it from the interface of
`NeoPT_TrqRat`. It does not calculate its own version from gear and speed. This has two effects:

- All functions use the same definition and the same unit.
- When the powertrain of a project is different, the component that owns the value changes. The readers stay
  as they are.

##### The gear is not one number

In steady driving, the question "which gear is it?" has one answer. During a shift it has at least two: the gear that
is still **engaged** and the gear that is **wanted**. For a moment no gear may be engaged at all.

Each reader needs the answer that fits its purpose:

| Reader | Needs | Reason |
|---|---|---|
| A function that prepares the engine for the next gear | The wanted gear | It must act before the shift is finished |
| A function that converts torque | The engaged gear | Only this gear transfers torque now |

`NeoTra_GearInfo` has the job to provide the gear information. One place that follows the shift is much safer
than many functions that each guess the gear from two speeds.

##### Grip

`NeoPT_Grip` answers another simple question: are engine and wheels connected? A clutch or converter can be open, it can slip,
or it can be closed. This is general knowledge about powertrains, and it changes the meaning of every torque:

- **Open:** more engine torque only accelerates the engine.
- **Slipping:** the clutch transfers a torque, but both sides turn with different speeds. The lost power becomes heat.
- **Closed:** the engine torque accelerates the vehicle, and the engine speed follows from the wheel speed.

##### How the values work together

A function that wants to know the torque at the wheels needs three answers at the same moment: the engine
torque, the torque ratio and the state of the connection. If one of them belongs to the old gear and another
one to the new gear, the result is wrong for a short time. This is why the values around a shift are kept
together in one package.

#### 3. Worked Example

An invented vehicle drives at a constant 72 km/h and changes to a higher gear. All values are invented, and
losses are ignored.

| Value | Before | After |
|---|---|---|
| Gear ratio | 1.5 | 1.2 |
| Axle ratio | 3.0 | 3.0 |
| Total ratio | 4.5 | 3.6 |

**Step 1: wheel speed.** 72 km/h = 20 m/s. With a wheel radius of 0.30 m the wheel turns with 20 / 0.30 = 66.7
rad/s, which is 637 rpm.

**Step 2: engine speed.** Before: 66.7 × 4.5 = 300 rad/s, or 2,865 rpm. After: 66.7 × 3.6 = 240 rad/s, or
2,292 rpm. The engine must lose 573 rpm during the shift.

**Step 3: torque at the wheel.** With 150 Nm from the engine the wheels get 150 × 4.5 = 675 Nm before the
shift. The same 150 Nm would give only 150 × 3.6 = 540 Nm after it. The driver would feel a drop.

**Step 4: keep the wheel torque.** The engine must deliver 675 / 3.6 = **187.5 Nm** in the new gear.

**Check with power.** Before: 150 Nm × 300 rad/s = 45 kW. After: 187.5 Nm × 240 rad/s = 45 kW. The gear
changes speed and torque, but not the power.

The example shows why coordination is needed. Gear, speed and torque must change together. If the torque
followed 200 ms late, the driver would feel exactly this delay.

#### 4. Elsewhere

In AUTOSAR interfaces the gearbox can ask the engine for more or less torque during a shift. The document
describes two ways: one torque signal with an additional type of request, or two signals for a lower and an
upper limit (`EXP_AIPowertrain` 3.4).

Another architecture gives the coordination to a central vehicle computer. The engine ECU then receives a
torque or speed set point and has no own view of the gearbox. The engine software becomes simpler, but it
depends more on the communication.

**Related**
- [04 · Vehicle motion](04_vehicle_motion.md)
- [05 · Speed control](05_speed_control.md)
- [Engine Coordination](../../06_Engine-Coordination/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
