---
id: ecu-asw-fuel-and-injection-n-01-injection-system-pulses
title: Injection system pulses
kind: flow
packages: [NeoInjSys, NeoInjSet, NeoInjHyd, NeoTME, NeoInjVlv]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1, 5.3.2" }
  code:
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCtl_qCo/neoinjctl_qco.c" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCrv_PiI/neoinjcrv_pii.c" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCrv_MI1/neoinjcrv_mi1.c" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCrv_QntLim/neoinjcrv_qntlim.c" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjSys_CtlQnt/neoinjsys_ctlqnt.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_ProgInj/neoinjvlv_proginj.c" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched", symbols: [NeoTask_SyncS0, NeoTask_SyncS1] }
status: reviewed
---

# Cornell Notes

## Topic: Injection system pulses

### Cue Column
- Why is the fuel of one combustion split into pulses?
- Which package decides the quantity, and which one the duration?
- What are the two general ways to split a demand into pilot and main?
- Why can one engine-synchronous event be too late for a pulse?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  Q["Fuel quantity<br/>demand"] --> S{"Split"}
  S --> P["Pilot pulse<br/>small, early"]
  S --> M["Main pulse<br/>gives the torque"]
  P --> D["Start and duration<br/>for each pulse"]
  M --> D
  D --> V["Injector driver"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class Q,S,P,M,D app
  class V cdd
```
*One demand becomes several pulses. Each pulse has its own quantity, start and duration.*

The torque model ends with a **fuel quantity demand**: a fuel mass in mg for one combustion of one cylinder. The
injector can only be switched on and off. The **injection system** functions stand between these two.

A diesel engine rarely injects all fuel at once. Fuel needs a short time to ignite. If much fuel is already in the
cylinder at that moment, it burns suddenly and the engine knocks loudly. A small **pilot injection** burns first
and warms the cylinder. The **main injection** then ignites quickly and burns more softly.
The software can also support injections after the main one. These notes follow only pilot and main.

Every pulse needs three values:

| Value | Unit | Why this unit |
|---|---|---|
| Quantity | mg | Torque depends on fuel mass |
| Start | Degrees of crank angle | Combustion must fit the piston position |
| Duration | ms | The valve is open for a time, not for an angle |

General terms such as rail pressure and top dead centre (TDC) are explained in
[Automotive concepts](../../../../02_Automotive_Concepts/README.md).

#### 2. In the Reference Package

##### Four packages in a row

```mermaid
flowchart LR
  T["NeoTME<br/>torque to quantity"] --> A["NeoInjSys<br/>quantity and start<br/>of each pulse"]
  B["NeoInjSet<br/>pattern and<br/>set points"] --> A
  A --> C["NeoInjHyd<br/>duration and<br/>hand-over"]
  C --> D["NeoInjVlv<br/>interrupts and<br/>output stage"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class T,A,B,C app
  class D cdd
```
*`NeoInjSys` is the meeting point: the demand comes from one side, the set points from the other.*

`NeoInjSys` has 15 C files. These components carry the normal path:

| Component | Job |
|---|---|
| `NeoInjCtl_qCo` | Quantity coordinator. Forms the one quantity that the injection has to deliver |
| `NeoInjCrv_PiI` | Quantity and start of the pilot injections |
| `NeoInjCrv_MI1` | Quantity and start of the main injection |
| `NeoInjCrv_QntLim` | Quantity limits, for example the smallest quantity that an injector can dose |
| `NeoInjSys_CtlQnt` | Bookkeeping: adds up the quantities for other functions |

Other folders contain, for example, later injections and service tests for the workshop.

##### Two general ways to split

Every system with a pilot injection must divide the demand. There are two general ways:

| Way | Calculation | Good | Weak |
|---|---|---|---|
| Split the mass | Main = demand − pilot | One subtraction | Assumes that 1 mg gives the same torque in each pulse |
| Split the torque | Take away the torque of the pilot, convert the rest into a mass | Can treat early and late fuel differently | Needs a value for the torque of each pulse |

Fuel that burns far from the best angle gives less torque. So the first way is exact only if both pulses burn equally well. The
worked example uses it, because it is easy to follow. Which way a product takes is a decision of its designers.

##### Two events for one combustion

A pulse belongs to a crank angle, so its plan belongs to an engine-synchronous task. The package has two of these tasks for each
combustion: `NeoTask_SyncS1` comes first, `NeoTask_SyncS0` comes later. The note on
[engine-synchronous control](../../../11_Basic-Software/12_Complex-Drivers/README.md) explains how they start. Two events make a division of
the work possible, and the choice is always a compromise:

- **Early event:** much time until the pulse, but older input values.
- **Late event:** fresh input values, but little time until the pulse.

The distance between two pulses must be right as well. If a design plans them at different events, the first plan needs an expected value
for the second pulse. If it plans both at one event, that event must be early enough for the first pulse.

##### The hand-over

`NeoInjVlv_ProgInj` hands the plan to the driver. The name looks like a driver part, but the component belongs to
`NeoInjHyd`, which is application software. A plan must say at least which cylinder is meant, which pulse it is and when it starts. The
driver turns the plan into interrupts and an output pulse. When the duration is
calculated is a question of its own ([note 04](04_injection_hydraulics.md)).

##### Relation to AUTOSAR

EXP_AIPowertrain names two neighbours: *Engine Speed and Position* (5.3.1) and *Engine Torque Mode Management* (5.3.2), which
turns the torque set point into air, fuel and ignition. Single injection pulses are not described there.
This interface is therefore the choice of each supplier.

#### 3. Worked Example

This example continues through all notes of the topic. All numbers are **invented**. The engine is the one from the driver
notes: 3 cylinders, 2,000 rpm = 12° per ms. We look at the cylinder with TDC at 360°.

![Five cards: demand 40 mg, split into 4 and 36 mg, start at 354 degrees, corrected main quantity 37.8 mg, duration 0.8 ms](assets/01_injection_system_pulses-demand-to-pulse.svg)
*From the demand to the pulse. The five highlights repeat in order.*

**Split.** The torque demand of 160 Nm needs 40 mg at 4 Nm per mg. The pilot set point is 4 mg. We split the mass, so we assume that
both pulses give the same torque per mg. The main injection gets 40 − 4 = 36 mg.

**Start.** The main pulse starts 6° before TDC. The pilot starts 2.0 ms before the main pulse.

| Step | Calculation | Result |
|---|---|---|
| Main start | 360° − 6° | 354° |
| Pilot start | 354° − 2.0 ms · 12° per ms | 330° |
| Pilot duration at 50 mg per ms | 4 ÷ 50 | 0.08 ms |
| Pause between the pulses | 2.0 − 0.08 | 1.92 ms |
| Main wake-up, lead time 1.5 ms | 354° − 18° | 336° |
| Pilot wake-up, lead time 1.5 ms | 330° − 18° | 312° |

**Is the plan early enough?** The driver needs the plan before the wake-up. The two events of this invented engine lie 132° and 84° before
TDC, at 228° and at 276°. How much time is left?

| Event | Until the pilot wake-up at 312° | Until the main wake-up at 336° |
|---|---|---|
| Early, 228° | 84° = 7 ms | 108° = 9 ms |
| Late, 276° | 36° = 3 ms | 60° = 5 ms |

At 4,000 rpm the lead time of 1.5 ms becomes 36° and the pilot distance 48°. The pilot then starts at 306° and wakes up at 270°. The late
event at 276° is too late for it. The main wake-up is at 318°, so 42° or 1.75 ms remain. A division that works at low speed must also be
checked at the highest speed.

**Why is the distance a time?** At 4,000 rpm (24° per ms) a fixed distance of 24° would be only 1.0 ms. The distance of
2.0 ms becomes 48°, and the pilot has the same time to ignite.

#### 4. Elsewhere

| | Several pulses per combustion | One pulse per combustion |
|---|---|---|
| Typical for | Common rail, direct gasoline injection | Port fuel injection, older pumps with a cam |
| Noise | Can be shaped | Depends on ignition delay |
| Software | Split, distances, minimum quantities | One quantity, one start |

Another choice is where the plan is made. A smart injector driver can take the whole plan of a combustion at once and keep the distances
itself.

**Related**
- [02 · Injection setpoints](02_injection_setpoints.md)
- [04 · Injection hydraulics](04_injection_hydraulics.md)
- [Complex drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md) (the injector driver)
- [Combustion](../../04_Combustion/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
