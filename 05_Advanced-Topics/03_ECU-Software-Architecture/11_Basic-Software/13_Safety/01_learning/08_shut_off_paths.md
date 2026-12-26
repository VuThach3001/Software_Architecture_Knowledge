---
id: ecu-bsw-safety-n-08-shut-off-paths
title: Shut-off paths
kind: concept
packages: [NeoSftyHw]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.5.3, 1.5.4" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ShtOffPahCen" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ShtOffPahPartn" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ShtOffPahPwrStg" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ShtOffPahDiag" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ShtOffPahCfgGenr" }
status: reviewed
---

# Cornell Notes

## Topic: Shut-off paths

### Cue Column
- What is a shut-off path, and why does one output need more than one?
- What is the difference between a positive and a negative path test?
- Which module leads the test, and which modules only help?
- How do the central part and the output-stage part talk during the test?
- Why is the table for the test generated?
- Why must the test avoid a visible effect on the output?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  C["Command<br/>from level 1"] --> AND{"All agree?"}
  A["Path A<br/>controller permits"] --> AND
  B["Path B<br/>external monitor permits"] --> AND
  AND -->|"yes"| ON["Output may switch on"]
  AND -->|"no"| OFF["Output stays off"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ctl fill:#d9f2d9,color:#193c2c
  classDef hw fill:#e0e0e0,color:#222
  class C app
  class A,B ctl
  class AND,ON,OFF hw
```
*An output needs every permission. Each single path is enough to keep it off.*

A **shut-off path** is a way to switch an output off without the software that normally
controls it. If level 1 is faulty, nobody should have to ask level 1 for help.

One path is not enough, because the path itself can fail. The watchdog manager
specification gives the same advice for resets: controller reset and watchdog reset used
in parallel form a *redundant shutdown path* (SWS_WatchdogManager 1.5.4).

In normal life nobody uses the path. A broken path is a **latent fault**: the output
works perfectly, only the emergency exit is blocked. So the path must be tested.

| Test | Action | Expected |
|---|---|---|
| Positive | Give all permissions, command the output | Output switches on |
| Negative | Take away **one** permission, command the output | Output stays off |

The positive test is needed too. An output that is always off, for example because of a
broken wire, would pass every negative test.

The tables and lists of this note explain the idea. Their order is not the order of a real
test.

#### 2. In the Reference Package

##### The modules
The folder names of this family in `NeoSftyHw` start with `neof_NeoSftyHw_ShtOffPah`. The
main ones are:

| Ending | Role |
|---|---|
| `Cen` | Leads the test. One source for a main controller, one for a dependent controller, one shared library |
| `Partn` | Offers the status of the test to other software of the partition |
| `PwrStg` | Tests the output stages and reads their feedback |
| `Diag` | Reports the result to fault management |
| `CfgGenr` | Generates the table of affected outputs |

There are two central sources because an ECU can contain more than one
microcontroller. One leads the test and the other one follows.

##### The test as a conversation
The central part is a state machine. For a step it prepares a condition, tells the part that
owns the output stages, and waits for an answer:

```mermaid
sequenceDiagram
  participant C as ShtOffPahCen
  participant P as ShtOffPahPwrStg
  participant H as Output stages
  C->>C: prepare the permissions for this step
  C->>P: step command
  P->>H: command the output
  H-->>P: feedback
  P-->>C: acknowledge and result
  C->>C: evaluate
```
*The conversation for one step. The central part controls the permission. The other part controls and observes the output.*

The split has a clear reason. The central part owns the permission lines, because they
exist once per controller. The output stages belong to the software that drives them. So the
two sides have to work together. Commands and answers travel as small frames
through the queues that you know from note 07.

##### A generated table instead of a hand-written list
A list of outputs written by hand would soon be out of date. `ShtOffPahCfgGenr` generates a
table from the configuration and writes a report beside it. The content of the table is left
out here.

```mermaid
flowchart LR
  HWD["Configuration of<br/>the outputs"] --> G["ShtOffPahCfgGenr"]
  G --> T["Table for the test"]
  G --> R["Report for the reader"]
  T --> PS["ShtOffPahPwrStg"]
  classDef cfg fill:#e6d9ff,color:#302448
  classDef ctl fill:#d9f2d9,color:#193c2c
  class HWD cfg
  class G,T,R,PS ctl
```
*The test code does not know the board. It reads a generated table.*

In general, an output is not always a power stage. A bus message can be an output too:
another ECU acts on it. A controller that is not trustworthy should not move other
actuators over the bus. So a safety concept can also put a bus transceiver behind a shut-off
path.

##### Scheduling
A generated dispatcher in `_neoout/neomoexe_co.c` calls the parts of the test. The tasks and
the periods are left out here.

##### How it closes the topic
Look at the chain of this topic from its end:

1. The output needs a permission (this note).
2. The permission depends on a controller that is trusted (note 03).
3. Trust needs hardware tests (note 05), a correct program flow (note 07) and separated
   partitions (note 06).
4. Only then does the judgement of level 2 (note 02) have a value.

> [!NOTE]
> When the test runs, which outputs it covers, which steps it has and how the software reacts
> to a failed step are safety details. They are left out here on purpose.

#### 3. Worked Example
The invented heater has two shut-off paths. Path A is a line from the controller, path B
a line from an external monitoring chip. The transistor conducts only if A and B permit it and
the command is on. The three cases stand in no particular order.

| Case | Command | A | B | Expected feedback |
|---|---|---|---|---|
| Positive | on | permit | permit | on |
| Negative A | on | **off** | permit | off |
| Negative B | on | permit | **off** | off |

The feedback is given in the order of the table rows.

1. A healthy heater gives on, off, off.
2. Now path A has an invented fault: the line always says "permit". The heater gives on,
   **on**, off. Case "Negative A" fails, and it names the broken path.
3. Now the feedback wire is broken and always says "off". The heater gives **off**, off,
   off. Both negative tests pass. Only the positive test shows the problem.

Why take away only one permission at a time? If one case switched off A and B together, the
healthy path B would hide the fault of path A.

How large is the test? Suppose four heaters share both paths (invented). Each case reads
back four feedbacks, so three cases need 3 × 4 = 12 readings.

And the visible effect: the heater must not warm up during the test. So a test pulse is
short, much shorter than the time in which the actuator can react. With an invented
thermal reaction time of 5 s and a test pulse of 1 ms, the driver notices nothing.

#### 4. Elsewhere

| Approach | How it switches off | Remark |
|---|---|---|
| Separate enable line at the output stage | Hardware AND in the driver chip | Common, needs a test pulse |
| Main relay | Removes the supply of all outputs | Strong but slow, and everything is off |
| Reset of the controller | Outputs fall back to their reset state | Works only if this state is safe |
| Safe torque off in industrial drives | Two independent channels block the gate signals | Same principle, other standards |

**Related**
- [01 Three-level monitoring](01_three_level_monitoring_in_the_package.md), [03 Controller monitoring](03_controller_monitoring.md)
- [I/O services in the package](../../11_IO-Services/README.md)
- Package page: [Infrastructure (NeoSftyHw)](../../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
