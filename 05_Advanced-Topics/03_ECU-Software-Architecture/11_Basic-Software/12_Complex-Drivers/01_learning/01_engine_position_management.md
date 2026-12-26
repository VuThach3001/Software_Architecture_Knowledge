---
id: ecu-bsw-complex-drivers-n-01-engine-position-management
title: Engine position management
kind: concept
packages: [NeoEpm]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5, 7.3.1" }
  code:
    - { package: NeoEpm, path: "NeoEpm/NeoEpmHCrS_IntHndlr" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmHCrS_GapDetn" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmHAgClk_Gen" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmSyn_CrSPos" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmCrS_Spd" }
status: reviewed
---

# Cornell Notes

## Topic: Engine position management

### Cue Column
- Which two sensors are needed to know the engine position, and why is one not enough?
- What does the hardware do at a crank edge, and what does the software do?
- How does software find the gap, and how does the gap become an absolute position?
- What is the angle clock for?
- Why does the driver keep a counter and an offset instead of one position value?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  W["Crank wheel<br/>edges and one gap"] --> C["Counter<br/>where in the turn?"]
  K["Camshaft wheel"] --> S["Synchronisation<br/>which of two turns?"]
  C --> S
  C --> A["Angle clock<br/>fine steps between edges"]
  C --> N["Speed"]
  S --> P["Absolute position<br/>0° to 720°"]
  A --> P
  classDef hw fill:#ffd6d6,color:#512321
  classDef cdd fill:#fff3b0,color:#4a3f10
  class W,K hw
  class C,S,A,N,P cdd
```
*The crank wheel gives a precise but ambiguous position. The camshaft removes the ambiguity.*

A four-stroke engine repeats its work after two crankshaft turns, so its position runs from 0° to 720°.
A toothed wheel on the crankshaft gives one edge per **increment**, a fixed angle step. A **gap** in the
teeth marks one place on the wheel. The textbook example is the **60 − 2 wheel**: it has room for 60 teeth, one
every 6°, and two of them are missing. The same gap appears twice per working cycle. The camshaft turns once
per cycle, so its wheel tells the two turns apart. Finding the absolute position is called **synchronisation**.

The CDD guideline names this kind of work as the main purpose of a complex driver: complex sensor evaluation
with special interrupts and direct access to the microcontroller (5). The general rules are in
[IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

`NeoEpm` owns this job. It has many small folders, and their names show the parts:

| Part | Task |
|---|---|
| Crank and camshaft hardware | Take edges from the timer module, filter them, count them, find the gap |
| Angle clock | Produce fine angle steps between two edges |
| Synchronisation | Turn the counter into an absolute position |
| Segment and speed | Calculate times and speeds from the edge times |
| Sequence | Choose the angles at which software must run, see [note 02](02_engine_synchronous_control.md) |

##### Three places where work is done

```mermaid
sequenceDiagram
  participant T as Timer module
  participant I as Crank interrupt
  participant P as Engine-synchronous task
  T->>T: store time and angle of the edge
  T->>I: interrupt
  I->>I: gap check, count, set angle clock
  Note over I,P: only at a selected edge
  I->>P: event with time and angle
  P->>P: absolute position, next event, speed
```
*The work moves from hardware to a short interrupt and then to a task. Each step has more time than the one before.*

1. **Hardware.** The timer module stores time and angle of every edge. The main CPU is not needed for this.
2. **Interrupt.** It runs at every tooth, so it must be short. It checks for the gap, counts the edge and
   adjusts the angle clock.
3. **Task.** It is only needed at selected angles. The interrupt compares its count with a requested increment and
   sends an event when they are equal. The event starts the engine-synchronous pre-task `NeoTask_SyncPre`. The task
   calculates the position first, then the next requested angle, then the speed.

The interrupt knows *where in its count* the edge is. Only the task turns this into an absolute angle.

##### Finding the gap

The gap makes one edge period longer than its neighbours. The textbook method compares the middle one of three
periods with its two neighbours:

$$T_{middle} > k \cdot (T_{before} + T_{after})$$

The factor *k* lies between the value for a normal tooth and the value for the gap. For a 60 − 2 wheel at constant speed,
a normal tooth gives $1 / (1 + 1) = 0.5$ and the gap gives $3 / (1 + 1) = 1.5$.

| Speed | Situation | Consequence |
|---|---|---|
| High | Speed is nearly constant over three periods | The two values stay far apart, and one factor is enough |
| Low, for example during the start | Compression slows the engine strongly, so a normal period can also look long | The software needs more evidence, for example a second look at the next edge or at the next gap |

So a position driver does not only say "gap" or "no gap". It also carries a **status** that says how sure it is.

##### From gap to absolute position

Synchronisation is a state machine. This is its general form:

```mermaid
stateDiagram-v2
  [*] --> None
  None --> Crank: gap found
  None --> Cam: camshaft gives a position
  Cam --> Full: gap confirms it
  Crank --> Full: camshaft position fits the gap
```
*Full synchronisation needs both sources to agree. The diagram shows only the way up.*

A raw counter does not have to be reset when the position is found. It is enough to calculate an **offset**:

$$\text{offset} = \text{raw angle} - \text{absolute angle}$$

Later, every absolute position is `raw − offset`, taken modulo 720°. A new or corrected synchronisation changes
only the offset. Pulses that were already programmed as raw angles are not touched. The delay of a sensor can be
corrected in the same way. It is a time, so as an angle it grows when the engine turns faster.

##### The angle clock

Edges are too far apart for a precise output. A digital phase-locked loop in the timer module fills the space
between them with small ticks. This is the **angle clock**, and output channels can compare against it as they do
against time. At each edge the software predicts the length of the next increment and writes a matching tick rate.
For the long period at the gap it divides the period by the number of increments inside the gap.

##### Several speeds

There is no single best speed value. A speed over a short distance reacts fast but shows the unevenness of the wheel and
of combustion. A speed over a full **segment**, the distance between two top dead centres, is smooth but late. A
position driver therefore offers several values, and each user picks the one that fits.

#### 3. Worked Example

This example continues in notes 02 and 03. **All numbers are invented** and describe no real engine.

| Invented engine | Value |
|---|---|
| Speed | 2,000 rpm |
| Wheel | 60 − 2 teeth: one increment every 6°, one gap per turn |
| Cylinders | 3, so one top dead centre (TDC) every 240° |
| Angle clock | 100 ticks per degree |

**Speed in degrees per millisecond:** $2000 \cdot 360° / 60\,000\ \text{ms} = 12°/\text{ms}$. One increment lasts
6° / 12 = 0.500 ms.

**Gap check** with an invented factor of 0.75. Two teeth are missing, so the gap is 3 increments long. The periods are
0.50, 1.50 and 0.50 ms. The limit is (0.50 + 0.50) · 0.75 = 0.75 ms. The middle period, 1.50 ms, is longer, so this is
the gap. With three normal periods the middle one is 0.50 ms, and there is no gap.

**Absolute position.** An edge arrives with a raw angle of 2508°. The offset from synchronisation is 72°.

$$2508° - 72° = 2436° \qquad 2436° - 3 \cdot 720° = 276°$$

The edge is at 276° of the working cycle. We set this moment to t = 0.

**Between two edges.** One increment has 6 · 100 = 600 ticks, and its predicted time is 0.500 ms. The software
writes a rate of 1200 ticks per ms. After 0.25 ms the angle clock has added 300 ticks, or 3°. It shows 279°,
although no edge has arrived.

At t = 0 the interrupt finds that this edge is a requested increment and sends an event. Note 02 follows it.

#### 4. Elsewhere

| Question | Reference package | Alternative |
|---|---|---|
| Fine angle | Phase-locked loop in hardware | Software calculates a time from the last edge and the speed |
| Edge sampling | Timer module stores time and angle | A standard ICU driver with time stamps, no angle |
| Position at start | Search for gap and camshaft edge | Electric motors often use a resolver, which gives the angle at once |

The software solution is enough for small engines with few outputs. Its error grows when the speed changes between
the last edge and the output.

**Related**
- [02 · Engine synchronous control](02_engine_synchronous_control.md)
- [Engine-synchronous tasks](../../../09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md)
- [Atlas · Complex drivers](../../../18_Package-Atlas/10_Complex-Drivers/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
