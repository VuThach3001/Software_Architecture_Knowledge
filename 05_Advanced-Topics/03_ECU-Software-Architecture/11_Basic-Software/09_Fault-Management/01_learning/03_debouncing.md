---
id: ecu-bsw-fault-management-n-03-debouncing
title: Debouncing
kind: concept
packages: [NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.7.3.1, 7.7.3.2, 7.7.3.3, 7.7.3.4, 7.7.3.5" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_switch.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_evnt_ud.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_evnt_row.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_ti_ud.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_prot.h" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDem_Deb/neodem_deb_ddrc_artime.c" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: Debouncing

### Cue Column
- What do *in a row* and *up/down* mean?
- What does the ratio change in up/down counting?
- Why are there large and small debounce counters?
- How many good samples does the first "passed" verdict need?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> Untested
    Untested --> Passed: enough good samples
    Untested --> Failing: bad sample
    Passed --> Failing: bad sample
    Failing --> Passed: counter back at 0
    Failing --> Failed: limit to defect reached
    Failed --> Healing: good sample
    Healing --> Failed: counter back at 0
    Healing --> Passed: limit to OK reached
```
*Failing and Healing are undecided states. The last verdict stays valid in both of them.*

**Debouncing** filters short disturbances. One bad sample is not a fault. The verdict changes only after
enough samples or enough time. AUTOSAR knows three ways: a counter, a timer, or a monitor that debounces
by itself (SWS Dem 7.7.3). The general topic
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) shows the counter with
its range from −128 to 127.

#### 2. In the Reference Package

##### Eight native methods

The native methods come from three yes-or-no choices.

| Choice | Option A | Option B |
|---|---|---|
| What is counted | time | events, so the number of samples |
| What a contrary sample does | *in a row*: the count starts again | *up/down*: the count goes back a little |
| Size of the counter | large | small |

The three choices give 2 × 2 × 2 = 8 methods. Which one fits depends on the monitor:

| Situation | Method that fits |
|---|---|
| A contact is open or closed, and any good sample proves that it works | in a row |
| A noisy signal is bad most of the time, but not always | up/down |
| The monitor runs in a fixed raster | time |
| The monitor runs only when an event happens, for example once per valve movement | events |

The generated configuration sorts the numbers of the fault checks by method. So the number of a check already tells its
method. Some checks have no native debouncing: they use the AUTOSAR methods, or the monitor delivers a finished
verdict.

A table of function pointers selects the method. It has one more entry for "no debouncing". The adapter and the
report function get the method together with the check number, so the choice costs one table access.

##### One word per check

Each check with a native debounce method has one word for its debouncing. It holds the count and a few flags, for
example "last verdict failed". The project chooses between a large and a small word:

| | Large | Small |
|---|---|---|
| Memory per check | more | less |
| Range of the count | wide | narrow |
| Resolution of time | fine | coarse |

The small word saves memory. It fits checks with short limits that need no fine resolution of time.

Flags and count are in one word, so one comparison is enough to see whether another report came in between
(note 02).

##### Three parameters

Each parameter set has a *limit to defect*, a *limit to OK* and a *ratio*. In the up/down methods the ratio
gives bad samples more weight:

| State | Bad sample | Good sample | Verdict at |
|---|---|---|---|
| Last verdict passed | + ratio | − 1 | limit to defect × ratio |
| Last verdict failed | − ratio | + 1 | limit to OK |

Without any good sample between them, the number of bad samples up to "failed" is still the limit to defect.
The ratio only matters when good and bad samples are mixed. With ratio 2, two good samples cancel one bad
sample. Time methods work in the same way and use the elapsed time in place of the step 1.

##### The first verdict

After a start no check is tested. Take a check whose last verdict is not "failed". Its first good sample does
not give "passed" at once. The function counts good samples until it reaches the **limit to defect**, not the
limit to OK. The idea: if a fault were present, the same number of samples would have found it. Only then does
the check count as tested. A check that starts with the verdict "failed" uses its limit to OK as usual.

##### Progress as one number

The debounce level from 0 % to 100 % (note 02) is calculated from the count.

- On the way to "failed": count × 100 / limit, rounded down.
- On the way to "passed": 100 − count × 100 / limit.

Other parts use this number without knowing the method. The event memory compares it with a calibrated limit
to reserve a place early (note 04).

##### Calls and time

Native debouncing has no task of its own. It runs inside the report, so a time method needs the elapsed time
as a parameter. If a monitor stops calling, the count stands still. The AUTOSAR time method is different: a
cyclic function counts the time, also when no new report arrives.

Most counts start again with a new driving cycle. An option keeps the count of selected checks with a small
counter over several cycles, for monitors that run only once per drive.

#### 3. Worked Example

The invented check `PumpPress_High` uses *event, up/down*. Its monitor runs every 20 ms. The invented parameters are: limit to defect 4,
limit to OK 5, ratio 2. So "failed" needs a count of 4 × 2 = 8.

**From passed to failed.** One good sample disturbs the series.

| Time | Sample | Count | Level = count × 100 / 8 | Verdict |
|---|---|---|---|---|
| 0 ms | bad | 2 | 25 % | open |
| 20 ms | bad | 4 | 50 % | open |
| 40 ms | good | 3 | 37 % | open |
| 60 ms | bad | 5 | 62 % | open |
| 80 ms | bad | 7 | 87 % | open |
| 100 ms | bad | 9 ≥ 8 | 100 % | **failed** |

Without the good sample at 40 ms, the fourth bad sample at 60 ms would have reached 8. One good sample cost
two periods, so 40 ms.

**From failed to passed.** The pressure is normal again from 1,000 ms.

| Time | Sample | Count | Level = 100 − count × 100 / 5 | Verdict |
|---|---|---|---|---|
| 1,000 ms | good | 1 | 80 % | still failed |
| 1,020 ms | good | 2 | 60 % | still failed |
| 1,040 ms | good | 3 | 40 % | still failed |
| 1,060 ms | good | 4 | 20 % | still failed |
| 1,080 ms | good | 5 ≥ 5 | 0 % | **passed** |

A bad sample at 1,040 ms would subtract 2. The count would be 0, and the healing would start from the
beginning. Everything here happens in the task of the monitor.

#### 4. Elsewhere

The AUTOSAR counter method uses one signed counter for both directions, with a failed limit at the top and a
passed limit at the bottom. Two step sizes play the role of the ratio. *Jump* options let the counter restart
from a configured value when the direction changes, which is similar to *in a row* (SWS Dem 7.7.3.1).

**Related**
- [02 · Fault checks](02_fault_checks.md)
- [04 · Event memory and freeze frames](04_event_memory_and_freeze_frames.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
