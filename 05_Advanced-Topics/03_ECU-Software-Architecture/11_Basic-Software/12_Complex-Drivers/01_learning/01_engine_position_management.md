---
id: ecu-bsw-complex-drivers-n-01-engine-position-management
title: Engine position management
kind: concept
packages: [NeoEpm, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5, 7.3.1" }
  code:
    - { package: NeoEpm, path: "NeoEpm/NeoEpmHCrS_IntHndlr" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmHCrS_GapDetn" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmHAgClk_Gen" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmSyn_CrSPos" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmCrS_Spd" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched", symbols: [NeoTask_SyncPre] }
status: draft
---

# Cornell Notes

## Topic: Engine position management

### Cue Column
- Which two sensors are needed to know the engine position, and why is one not enough?
- What does the hardware do at a crank edge, and what does the software do?
- How does a gap in the wheel become an absolute position?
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
teeth marks one place on the wheel. The same gap appears twice per working cycle. The camshaft turns once
per cycle, so its wheel tells the two turns apart. Finding the absolute position is called **synchronisation**.

The CDD guideline names this kind of work as the main purpose of a complex driver: complex sensor evaluation
with special interrupts and direct access to the microcontroller (5). The general rules are in
[IO hardware abstraction and complex drivers](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

`NeoEpm` owns this job. It has 47 C files in many small folders. The folder names show the layers:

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
  participant I as Crank interrupt (core 4)
  participant P as NeoTask_SyncPre (core 0)
  T->>T: store time and angle of the edge
  T->>I: interrupt
  I->>I: filter, gap check, count, set angle clock
  Note over I,P: only at a selected edge
  I->>P: event with time and angle
  P->>P: absolute position, next event, speed
```
*The work moves from hardware to a short interrupt and then to a task. Each step has more time than the one before.*

1. **Hardware.** A small programmable core inside the timer module samples every edge with time and angle. The
   main CPU is not needed for this.
2. **Interrupt.** The crank interrupt runs on core 4 with priority 28. For each edge it adjusts the filter to the
   speed, looks for the gap, updates the counters and adjusts the angle clock.
3. **Task.** In normal running, the interrupt sends an event only when the counter reaches a requested increment.
   During the start, the first valid increments and a found gap also send one. The event
   starts `NeoTask_SyncPre` on core 0. In this task 26 processes of `NeoEpm` run: first position, then
   operating mode and the choice of the next event, then speed. The last process gives the request to the interrupt.

The interrupt knows *where in its count* the edge is. Only the task turns this into an absolute angle.

##### Finding the gap

The gap makes one edge period longer than its neighbours. The driver uses two methods:

| Speed | Method | Reason |
|---|---|---|
| High | Compare the middle one of three periods with the sum of its two neighbours, multiplied by a factor | Speed is nearly constant over three periods |
| Low | Compare ratios of neighbouring periods with limits that depend on the operating point | Compression slows the engine strongly, so a normal period can also look long |

The low-speed method can answer "gap, not yet verified". A later edge or the next gap then confirms it. The
status therefore climbs step by step: valid teeth, valid increments, gap found, gap verified, position verified.

##### From gap to absolute position

The synchronisation part is a state machine:

```mermaid
stateDiagram-v2
  [*] --> None
  None --> Crank: gap found
  None --> Cam: camshaft gives a position
  Cam --> Full: gap confirms it
  Crank --> Full: camshaft position fits the gap
  Cam --> Crank: gap does not fit
```
*Full synchronisation needs both sources to agree. The diagram shows only the main transitions.*

The driver never resets its raw counter when it finds the position. It calculates an **offset**:

$$\text{offset} = \text{raw angle} - \text{absolute angle}$$

Later, every absolute position is `raw − offset`, taken modulo 720°. A new or corrected synchronisation changes
only the offset. Pulses that were already programmed as raw angles are not touched. A second, corrected
offset also contains the delay of the sensor and the filter, which grows as an angle when the engine turns faster.

##### The angle clock

Edges are too far apart for a precise output. A digital phase-locked loop in the timer module fills the space
between them with small ticks. This is the **angle clock**, and output channels can compare against it as they do
against time. At each edge the software predicts the length of the next increment and writes a matching tick rate.
For the long period at the gap it divides the period by the number of increments inside the gap.

##### Several speeds

The package does not have one speed value. A 10 ms task calculates speeds over a short, a medium and a full segment
distance, and `NeoTask_SyncPre` calculates segment speeds. A short distance reacts fast but shows the unevenness
of the wheel and of combustion. A full segment is smooth but late. A selection function picks the source.

#### 3. Worked Example

This example continues in notes 02 and 03. **All numbers are invented** and describe no real engine.

| Invented engine | Value |
|---|---|
| Speed | 2,000 rpm |
| Wheel | one increment every 12°, one gap per turn |
| Cylinders | 3, so one top dead centre (TDC) every 240° |
| Angle clock | 100 ticks per degree |

**Speed in degrees per millisecond:** $2000 \cdot 360° / 60\,000\ \text{ms} = 12°/\text{ms}$. One increment lasts
12° / 12 = 1.000 ms.

**Gap check** with the high-speed method and an invented factor of 0.75. The periods are 1.00, 2.00 and 1.00 ms.
The limit is (1.00 + 1.00) · 0.75 = 1.50 ms. The middle period, 2.00 ms, is longer, so this is the gap. With three
normal periods the middle one is 1.00 ms, and there is no gap.

**Absolute position.** An edge arrives with a raw angle of 2508°. The offset from synchronisation is 72°.

$$2508° - 72° = 2436° \qquad 2436° - 3 \cdot 720° = 276°$$

The edge is at 276° of the working cycle. We set this moment to t = 0.

**Between two edges.** One increment has 12 · 100 = 1200 ticks, and its predicted time is 1.000 ms. The software
writes a rate of 1200 ticks per ms. After 0.25 ms the angle clock has added 300 ticks, or 3°. It shows 279°,
although no edge has arrived.

At t = 0 the interrupt finds that this edge is a requested increment and sends an event. Note 02 follows it.

#### 4. Elsewhere

| Question | Reference package | Alternative |
|---|---|---|
| Fine angle | Phase-locked loop in hardware | Software calculates a time from the last edge and the speed |
| Edge sampling | Programmable core in the timer module | A standard ICU driver with time stamps, no angle |
| Position at start | Search for gap and camshaft edge | Electric motors often use a resolver, which gives the angle at once |

The software solution is enough for small engines with few outputs. Its error grows when the speed changes between
the last edge and the output.

**Related**
- [02 · Engine synchronous control](02_engine_synchronous_control.md)
- [Engine-synchronous tasks](../../../09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md)
- [Atlas · Complex drivers](../../../18_Package-Atlas/10_Complex-Drivers/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
