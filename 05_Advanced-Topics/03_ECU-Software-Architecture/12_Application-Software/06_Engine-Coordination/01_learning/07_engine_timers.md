---
id: ecu-asw-engine-coordination-n-07-engine-timers
title: Engine timers
kind: concept
packages: [NeoEngTmr, NeoSysB, NeoCoEng]
sources:
  spec: []
  code:
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiEngOn_TotEngRt/neotiengon_totengrt.c" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiOff_VdClk/neotioff_vdclk.c" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiOff_VdTiEngOff/neotioff_vdtiengoff.c" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiOff_VdTiStrtEndOff/neotioff_vdtistrtendoff.c" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoTiOff_VdTiVehOff/neotioff_vdtivehoff.c" }
    - { package: NeoEngTmr, path: "NeoEngTmr/NeoEngDa_tiEngOffCalc/neoengda_tiengoffcalc.c" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_Rtc" }
status: draft
---

# Cornell Notes

## Topic: Engine timers

### Cue Column
- Why can a normal software counter not measure how long the engine was off?
- How does a running clock with two time stamps solve the problem?
- What does the status next to an off-time tell the reader?
- How is a total running time counted without losing fractions of a second?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Engine stops<br/>store clock value"] --> B["ECU stays awake<br/>software counts"]
    B --> C["ECU sleeps<br/>hardware counts"]
    C --> D["ECU wakes up<br/>add the sleep time"]
    D --> E["Off-time =<br/>clock now − stored value"]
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
| **On-time** | How long has the engine been running, now or in its whole life? | The total must survive power-off |
| **Off-time** | How long has the engine been standing? | The ECU sleeps for most of this time |

An on-time is easy: a cyclic task adds its period while the engine runs. For a lifetime total, the value is also
kept in non-volatile memory.

An off-time needs help. Program code does not run while the ECU sleeps. A small hardware timer with its own supply keeps
counting, or another ECU that stays awake provides the time.

#### 2. In the Reference Package

`NeoEngTmr` has nine component folders. Seven contain code, two contain shared headers.

##### On-times

`NeoTiEngOn_TotEngRt` counts the total running time in the 100 ms task. It reads the engine state of `NeoCoEng` and
counts only in the state "running". It works with two variables:

1. A fine counter collects the task period in microseconds.
2. When the fine counter reaches one second, one second is subtracted from it and added to the total.

The remainder stays in the fine counter, so nothing is lost by rounding. The total is loaded from non-volatile memory during
initialization and written back to its RAM copy in each cycle. The transfer to flash is the job of the
[NVRAM manager](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md) and is not done in every cycle. The same component
also counts the total time with ignition on.

The time since the last start is not found here. `NeoCoEng_StEng` provides it, because it keeps a time for each engine state
(note 01).

##### One clock, several stop watches

The components with the prefix `NeoTiOff_` separate the clock from the measurement:

| Component | Measures |
|---|---|
| `NeoTiOff_VdClk` | Nothing by itself: it provides a clock in seconds that also covers the sleep of the ECU |
| `NeoTiOff_VdTiEngOff` | Time since the engine stopped turning |
| `NeoTiOff_VdTiStrtEndOff` | Time since the last phase in which a completed start was active |
| `NeoTiOff_VdTiVehOff` | Time since the vehicle was switched off, taken over from another source |

`NeoTiOff_VdClk` loads its last value at power-up and adds the sleep time. The sleep time comes from the hardware timer
that `neo_SyC_Rtc` in `NeoSysB` manages. After that it adds one second for each second of operation. The clock is not a date.
Only differences between two readings have a meaning.

Each stop watch stores the clock value of its start event in non-volatile memory. At any later moment, the off-time is the present
clock value minus the stored one. If the ECU has stayed awake since the engine stopped, the component uses a
simple software counter instead, because it needs no help from the hardware.

##### A time with a status

An off-time can be unknown, for example after the battery was disconnected. The component therefore publishes a **status**
next to the time. A reader can distinguish between a valid time, a time that is not available yet and an
invalid one. For the invalid case there is a further idea: the software can start a new measurement at that moment and
report it as a **minimum**. "At least 20 minutes" is often enough for a decision.

##### An older component beside the new ones

`NeoEngDa_tiEngOffCalc` also calculates an engine-off time. It adds the sleep time of the ECU to a
software count of its own, and it can also support an external time. In the generated cross reference its result
has clearly more readers than the result of `NeoTiOff_VdTiEngOff`. As with the two engine states in note 01, an old and a new interface live side by side. Check
which one a function reads before you compare two traces.

#### 3. Worked Example

All numbers are invented.

**Off-time.** The clock shows 10,000 s when the engine stops. The ECU stays awake for 300 s and then sleeps for 7,200 s.
After wake-up it runs for 10 s.

| Moment | Clock | Off-time from stamps |
|---|---|---|
| Engine stops | 10,000 s | 0 s |
| ECU goes to sleep | 10,300 s | 300 s |
| ECU wakes up, sleep time added | 17,500 s | 7,500 s |
| 10 s later | 17,510 s | **7,510 s** |

A software counter alone would know only 300 + 10 = 310 s, and only if it saved its value. The difference of 7,200 s is the
sleep of the ECU.

**On-time.** The engine runs for 2.5 s. The 100 ms task adds 100,000 µs in each of 25 cycles, in total 2,500,000 µs. The
total grows by 2 s, and 500,000 µs wait in the fine counter. If the engine runs for another 0.5 s in the same
driving cycle, the total grows by a third second.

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
