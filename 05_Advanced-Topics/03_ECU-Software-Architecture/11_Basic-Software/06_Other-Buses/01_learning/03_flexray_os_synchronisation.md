---
id: ecu-bsw-other-buses-n-03-flexray-os-synchronisation
title: FlexRay–OS synchronisation
kind: concept
packages: [NeoOs, NeoComVeh, NeoFrStack, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.4.1, 7.4.2.1, 7.4.2.2, 7.4.2.3, 8.4.14" }
  code:
    - { package: configuration_output, path: "_neoout/neo_FrOsSync_Cfg.h" }
    - { package: NeoOs, path: "NeoOs/neo_FrOsSync/neo_FrOsSync.c" }
    - { package: NeoOs, path: "NeoOs/neo_FrOsSync/neo_FrOsSync_Prv.h" }
    - { package: NeoOs, path: "NeoOs/neo_FrOsSync/neo_FrOsSync_Types.h" }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_auto_fr.c" }
status: draft
---

# Cornell Notes

## Topic: FlexRay–OS synchronisation

### Cue Column
- Is the OS time kept in step with the bus time here?
- Which code runs with the bus, and which with the OS?
- What happens to the FlexRay tasks when the bus is gone?
- What would `neo_FrOsSync` calculate if it were on?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph BUS["Bus time"]
    FT["FlexRay timer"] --> FI["Interrupt"] --> FJ["Three FlexRay tasks"]
  end
  subgraph OSS["OS time"]
    CT["OS counter"] --> ST["Schedule table"] --> RT["1 ms to 1 s tasks"]
  end
  RT -.->|"starts them if the bus is silent"| FJ
  classDef os fill:#e0e0e0,color:#222
  classDef mcal fill:#ffd6d6,color:#512321
  classDef app fill:#cfe8ff,color:#16324a
  class CT,ST os
  class FT,FI mcal
  class FJ,RT app
```
*This build has two independent clocks. The dashed arrow is the only link, and it is used without a bus.*

A FlexRay cluster agrees on one global time. The operating system of an ECU has its own counter, driven
by its own crystal. The two run at almost, but not exactly, the same speed. So a task of the OS slowly
moves against the bus cycle.

AUTOSAR knows two ways to couple a schedule table to a global time:

- **Implicit**: the global time itself is the counter of the table. Nothing has to be corrected.
- **Explicit**: the table keeps its own counter. Software regularly reports the global time with
  `SyncScheduleTable`, and the OS makes the next steps shorter or longer.

#### 2. In the Reference Package

##### The module exists but is off

`NeoOs/neo_FrOsSync` is a module that can couple the two clocks. In this build its generated header sets
the strategy to **off**. Three independent searches agree:

| Search | Result |
|---|---|
| Strategy in `_neoout/neo_FrOsSync_Cfg.h` | Off. The main function is compiled as an empty function |
| Module name in the linker map | No match, so nothing of it is in the program |
| Main function in the generated tasks | No call |

The OS configuration fits this picture. It has three schedule tables: one for normal operation, one for
shutdown and one for a wake-up case. All three have the synchronisation strategy "none".

So the OS counter is **not** kept in step with the global time. The package solves the problem from the
other side.

##### Bus work follows the bus

Work that needs the bus time does not use an OS schedule table at all. The timer of the FlexRay
controller starts it, as [note 02](02_flexray_stack.md) shows. The work is split like this:

| Runs with the bus | Runs with the OS |
|---|---|
| Job list, Com for this bus, SecOC and IpduM | The 1 ms to 1 s tasks |
| FrSM, FrNm and FrArTp | LIN, SENT time-out checks, device drivers |
| Two torque processes | Most of the application |

A value that crosses from one side to the other has an age that changes slowly. The receiver must
accept each age between zero and one full period.

##### When the bus is silent

The bus tasks also contain work that must go on without a bus, for example network management. If the
timer interrupts stop, somebody else must start these tasks. The coordinator file does it:

1. Each first timer interrupt of a cycle restarts a hardware timer.
2. A process in `NeoTask_C1_Q1_1ms` looks at this timer every millisecond.
3. After 6 ms without a restart it activates all three FlexRay tasks together, and then again every 5 ms.
   That is the cycle rate, now counted in OS time.
4. It also counts the cycles by itself, from 0 to 63 and back to 0.
5. When interrupts return, the hardware timer runs again and this second starter stops.

The same starter works after start-up, until the first timer interrupt of the bus arrives.

A task must know who started it. The starter writes a mark into a small queue next to each activation,
and the task reads the mark at its beginning. The job list runs only after a start by the bus. Everything
else in the task runs in both cases.

The watching process runs on core 1, the tasks run on core 2. `ActivateTask` works
across cores, and a lock protects the queue.

##### What the module would do

The source still shows the calculation. The main function runs every 5 or 10 ms:

1. Lock interrupts and read two values: the bus time, and the OS ticks until the next sync task.
2. Calculate the bus time at the start of that next task.
3. Compare it with the wanted bus time and take the shorter way round the cycle.
4. Convert the difference from macroticks to OS ticks and correct the OS.

Four states describe the progress: not initialised, not synchronous, correcting, synchronous. The last
one needs a difference below 20 µs. If the bus time is lost, the state falls back.

| | AUTOSAR explicit | Module `neo_FrOsSync`, explicit |
|---|---|---|
| Service | `SyncScheduleTable` with the global time | An OS service with a relative correction |
| Who calculates the difference | The OS | The module |
| Limit of one step | Shorten and lengthen limits of each expiry point | Half of the sync period |
| Synchronous when | Difference inside the configured precision | Difference below 20 µs |

It also has an implicit strategy. There, a project function changes the time base itself.

#### 3. Worked Example

**How fast do the clocks drift apart?** Assume a speed difference of 100 ppm, an invented but realistic
size.

- In one second: $1\,\text{s} \times 100 \times 10^{-6} = 0.1$ ms.
- A 10 ms task has moved through its whole period after $10 / 0.1 = 100$ s.

A value sent over the bus can be fresh when it is read now, and almost 10 ms old within the next
100 seconds. No error has happened. A test that runs for ten seconds sees only a tenth of this range.

**What would one correction look like?** Take invented numbers: 1,000 macroticks of 1 µs per cycle, a
pattern of 4 cycles and 10 OS ticks per µs.

1. Bus time now: cycle 2, macrotick 300, so 2,300.
2. The next sync task starts in 4,500 ticks. That is 450 µs or 450 macroticks.
3. Bus time at that start: $2300 + 450 = 2750$.
4. Wanted bus time: 2,700. The bus is ahead by 50 macroticks.
5. Correction: $50 \times 10 = 500$ ticks. The OS must move forward by 50 µs.
6. 50 µs is more than 20 µs, so the state is still "correcting".

**The shorter way.** Now the bus time at the start is 3,950 and the wanted time is 50. The plain
difference is 3,900. The pattern has a length of 4,000, so the other way is only $4000 - 3900 = 100$
macroticks. The module waits 100 instead of running 3,900 ahead. A configurable switch point decides
which way it takes.

#### 4. Elsewhere

A chassis ECU that closes a control loop over FlexRay usually needs a fixed distance between sampling,
calculation and sending. There, the schedule table is synchronised, and every task keeps its place in
the bus cycle.

On an Ethernet network the global time comes from the synchronised time base manager (StbM). It can also
correct a schedule table. The principle is the same: measure the difference, then correct in small steps.

**Related**
- [02 · FlexRay stack](02_flexray_stack.md)
- [OS and scheduling in the reference package](../../../09_OS-and-Scheduling/README.md)
- [Package page: NeoFrStack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
