---
id: ecu-asw-engine-coordination-n-07-engine-timers
title: Engine timers
kind: concept
packages: [NeoEngTmr, NeoSysB]
sources:
  spec: []
  code:
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiEngOn_TotEngRt" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiOff_VdClk/neotioff_vdclk.c" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiOff_VdTiEngOff/neotioff_vdtiengoff.c" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_Rtc" }
status: reviewed
---

# Cornell Notes

## Topic: Engine timers

### Cue Column
- Why can a normal software counter not measure how long the engine was off?
- How does a running clock with two time stamps solve the problem?
- Why should an off-time have a status?
- How can a counter add small steps without losing fractions of a second?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Engine stops<br/>note the clock value"] --> B["ECU stays awake<br/>software counts"]
    B --> C["ECU sleeps<br/>hardware counts"]
    C --> D["ECU wakes up<br/>add the sleep time"]
    D --> E["Off-time =<br/>clock now − noted value"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef hw fill:#ffd6d6,stroke:#a55a5a,color:#152f43
    class A,B,D,E app
    class C hw
```
*The software cannot count while the ECU sleeps. A hardware timer bridges the gap.*

Many functions depend on elapsed time. After ten minutes without running, an engine is still warm. After ten hours it has
the temperature of its surroundings. The software needs to know which case it is, for example to judge
whether two temperature sensors should show the same value.

There are two families of engine times:

| Family | Question | Difficulty |
|---|---|---|
| **On-time** | How long has the engine been running? | Many small steps must add up without an error |
| **Off-time** | How long has the engine been standing? | The ECU sleeps for most of this time |

An on-time is easy in principle: a cyclic task adds its period while the engine runs.

An off-time needs help. Program code does not run while the ECU sleeps. A small hardware timer with its own supply keeps
counting, or another ECU that stays awake provides the time.

#### 2. In the Reference Package

`NeoEngTmr` is a small package. The prefixes of its folders show the two families:

| Folder | Job |
|---|---|
| `NeoTiEngOn_TotEngRt` | Running time of the engine |
| `NeoTiOff_VdClk` | A clock for the off-times |
| `NeoTiOff_VdTiEngOff` | Time since the engine stopped turning |

This note explains the principle of such times. The details of the package are left out on purpose.

##### Adding small steps

An on-time counter adds a small period to a large sum. If the sum has whole seconds and the period is a few milliseconds, each
step would be cut to zero. The general solution uses two variables:

1. A **fine counter** collects the period of the task.
2. When it reaches one second, one second is subtracted from it and added to the sum.

The remainder stays in the fine counter, so nothing is lost by rounding. The topic
[Vehicle and Powertrain](../../07_Vehicle-and-Powertrain/README.md) uses the same idea for a distance.

##### One clock, several stop watches

A clean design separates the clock from the measurement. One component provides a **clock** that also covers the sleep of
the ECU. It is not a date. Only the difference between two readings has a meaning. Each stop watch notes the clock value of
its own start event and subtracts it later:

`off-time = clock now − clock at the event`

This has two advantages. The difficult part, the time during the sleep, is solved once. And a new
off-time needs only a new event, not a new timer.

##### Where the sleep time comes from

| Source | Strength | Weak point |
|---|---|---|
| Hardware timer in the ECU | Works without other control units | Needs a supply during the sleep |
| Time from another ECU | No own hardware | Depends on the network and on the other ECU |

In the package, the folder `neo_SyC_Rtc` in `NeoSysB` has the job of the hardware timer.

##### A time with a status

Any time source can fail. A clock without supply starts again somewhere, and a message can be missing. A wrong off-time is worse than none,
because the reader would take a hot engine for a cold one. An off-time should therefore carry a **status**: valid or not
valid. Each reader then decides what is safe for its own purpose when the time is not valid.

#### 3. Worked Example

All numbers are invented.

**Off-time.** The clock shows 10,000 s when the engine stops. The ECU stays awake for 300 s and then sleeps for 7,200 s.
After wake-up it runs for 10 s.

| Moment | Clock | Off-time |
|---|---|---|
| Engine stops | 10,000 s | 0 s |
| ECU goes to sleep | 10,300 s | 300 s |
| ECU wakes up, sleep time added | 17,500 s | 7,500 s |
| 10 s later | 17,510 s | **7,510 s** |

A software counter alone would know only 300 + 10 = 310 s. The difference of 7,200 s is the
sleep of the ECU.

**On-time.** The engine runs for 2.5 s. An invented task with a period of 8 ms has a fine counter in milliseconds. One second
needs 1,000 ÷ 8 = 125 cycles, and 2.5 s are 312.5 cycles. After 312 cycles the fine counter has collected 2,496 ms. The sum
has grown by 2 s, and 496 ms wait in the fine counter. After 63 more cycles these are 496 + 504 = 1,000 ms, and the sum grows by a
third second.

#### 4. Elsewhere

Another way is a wall clock. If the vehicle distributes date and time, each ECU stores the date of the event and subtracts
later. This needs no own hardware timer. It has a weak point: when somebody corrects the clock, the difference is
wrong. A clock that only counts forward does not have this problem.

In an AUTOSAR system with global time, the Synchronized Time-Base Manager can provide a common time base for
several ECUs.

**Related**
- [01 · Engine coordinator](01_engine_coordinator.md)
- [05 · Engine start](05_engine_start.md)
- [NVRAM manager](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
