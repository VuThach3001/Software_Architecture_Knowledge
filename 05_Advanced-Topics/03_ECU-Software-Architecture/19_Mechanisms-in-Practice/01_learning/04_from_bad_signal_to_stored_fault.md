---
id: ecu-mechanisms-in-practice-n-04-from-bad-signal-to-stored-fault
title: From a bad signal to a stored fault
kind: flow
packages: [NeoDSMBas, NeoDSMApl, NeoComDia, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.7.1.2, 7.7.1.3, 7.7.3.2, 7.7.4, 7.7.6, 7.7.8, 7.7.9.1, 7.11.2.6" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDTC" }
    - { package: configuration_output, path: "_neoout/neodsm_report.txt" }
  ref:
    - { title: "ISO 14229-1, Road vehicles: Unified diagnostic services (UDS)" }
status: reviewed
---

# Cornell Notes

## Topic: From a bad signal to a stored fault

### Cue Column
- Why is one bad result not a fault?
- What does one good result do during the debounce?
- Which bits make the status bytes `27`, `AF` and `28`?
- What is the difference between *passed*, *healed* and *aged*?
- Where do I look first when a fault is not stored?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Bad results"] --> B["Debounce"]
  B --> C["Verdict<br/>failed"]
  C --> D["Pending"]
  D --> E["Confirmed"]
  E --> F["Healed<br/>lamp off"]
  F --> G["Aged<br/>entry removed"]
  D -->|"clean cycle"| H["Not pending"]
  classDef fast fill:#cfe8ff,color:#17324d
  classDef slow fill:#e6d9ff,color:#302448
  class A,B,C fast
  class D,E,F,G,H slow
```
*The blue steps take milliseconds. The violet steps take whole operation cycles.*

A **fault check** compares a signal with a limit and gives a **result**: good or bad. One bad result can be noise. The
**debounce** waits until the signal was bad for long enough. Then it gives a **verdict**: failed. The same happens in the other
direction, and the verdict is *passed*.

After the verdict, a slower clock counts. It counts **operation cycles**, for example from ignition on to ignition off. A failed
verdict makes the fault **pending**. Enough failed cycles make it **confirmed**. Three words are often mixed up:

| Word | What has happened | How long it takes |
|---|---|---|
| Passed | The signal was good for long enough | milliseconds |
| Healed | Enough clean cycles, the lamp request ends | some cycles |
| Aged | Enough further cycles, the entry is removed | many cycles |

A **clean cycle** has a passed verdict and no failed verdict. A cycle without any verdict is not clean.

##### The status byte

A tester sees all this in one byte per fault. ISO 14229-1 defines the bits. The values are hexadecimal.

| Bit | Value | Meaning | Set by | Back to 0 by |
|---|---|---|---|---|
| 0 | `01` | failed now | verdict failed | verdict passed |
| 1 | `02` | failed in this cycle | verdict failed | new cycle |
| 2 | `04` | pending | verdict failed | end of a clean cycle |
| 3 | `08` | confirmed | enough failed cycles | aging |
| 4 | `10` | no verdict since clear | clear | first verdict |
| 5 | `20` | failed since clear | verdict failed | clear |
| 6 | `40` | no verdict in this cycle | new cycle, clear | first verdict of the cycle |
| 7 | `80` | lamp requested | rule of the project | healing |

A clear sets the byte to `50`: bits 4 and 6 are 1, all others are 0.

#### 2. In the Reference Package

| Package | Part in the chain |
|---|---|
| Component with the sensor | Runs the check and reports good or bad |
| `NeoDSMBas` | Debounce, verdict, event memory, cycle counters |
| `NeoDSMApl` | Project rules, and the interface between fault memory and tester services |
| `NeoComDia` | Handler of the UDS services that read and clear faults |

The component describes its check: name, debounce method and start values for the times. The project adds the trouble code, which is the number that a tester shows, and a **fault
class**, which is a set of rules for confirmation, healing and aging. The generator gives the check a number, creates its parameters and
lists it in `_neoout/neodsm_report.txt`.

##### The mechanism, step by step

1. The process of the component asks if the check may run ([note 05](05_find_what_blocks_a_function.md)). Then it compares the raw value with the limit.
2. It reports the result and the time since the last report. The debounce runs inside this call.
3. A new verdict *failed* reserves a place in the event memory. It also orders a **freeze frame**, a snapshot of other signals.
4. A slower process moves the entry from state to state and counts the cycles.
5. When a tester asks, the status byte is calculated from the check and its entry.

So a fault can be *failed* some milliseconds before its entry is complete. [Fault Management](../../11_Basic-Software/09_Fault-Management/README.md)
explains the modules.

##### Good results in between

| Method | A good result before the verdict |
|---|---|
| In a row | The count is lost. The next bad result starts again at 0. |
| Up/down | The count goes back by one step. |

*Up/down* finds a loose contact that is bad most of the time.

##### Find the cause

These general causes are valid for any fault memory.

| Symptom | First look | Reason |
|---|---|---|
| Signal is bad, the count stays 0 | Does the process run? Has the check permission? | The check is skipped |
| Result is always good | Raw value and limit | The raw value cannot reach the limit |
| Count goes up and down | Good results in between | The signal is noisy, or the debounce does not fit |
| Verdict too early or too late | Reported time and real raster | Wrong time step |
| Reports have no effect | Enable conditions, "DTC setting off" of a tester | The report is not accepted now |
| Verdict failed, no entry | Storage conditions, free places, priority | The memory does not take the fault |
| Entry exists, tester shows nothing | Trouble code, status mask of the request | The filter removes the fault |
| Status stays `64` | Does the check run in this cycle? | Pending, but no new verdict |
| Fault returns after a clear | The signal | The fault is still there |

#### 3. Worked Example

All names, numbers and rules are invented. `FanDemo_TOilHi` finds a sensor voltage that is too high, for example when the line touches
the supply. It runs every 20 ms. Bad for 100 ms means failed, good for 200 ms means passed. The method is up/down: a bad result adds 20 ms, a
good one takes 20 ms away. The first bad result only starts the count at 0.

![Time line of the debounce: results, count, verdict and status byte](assets/04_from_bad_signal_to_stored_fault-timeline.svg)
*Two good results delay the verdict from 100 ms to 180 ms. Later the signal must be good for 200 ms until the verdict is passed.*

##### Milliseconds: the debounce

The line has a loose contact. The results at 60 ms and 120 ms are good, all others are bad.

| Time in ms | 0 | 20 | 40 | 60 | 80 | 100 | 120 | 140 | 160 | 180 |
|---|---|---|---|---|---|---|---|---|---|---|
| Result | bad | bad | bad | good | bad | bad | good | bad | bad | bad |
| Up/down | 0 | 20 | 40 | 20 | 40 | 60 | 40 | 60 | 80 | **100** |
| In a row | 0 | 20 | 40 | – | 0 | 20 | – | 0 | 20 | 40 |

- Without good results the verdict comes at 100 ms, with the sixth bad result.
- Up/down needs 180 ms here. Each good result costs 40 ms: its own 20 ms, and the 20 ms that it takes away.
- In a row needs 240 ms: the count starts at 140 ms, and 140 + 100 = 240.

The line is good again from 300 ms. The verdict *passed* comes at 300 + 200 = 500 ms.

##### Cycles: the memory

The invented fault class: confirmed and lamp on in the 3rd failed cycle in a row, healed after 2 clean cycles, aged after 4 more cycles.
The memory was cleared before. The status is read after the event in the row.

| Cycle | Event | Bits at 1 | Status |
|---|---|---|---|
| 1 | debounce runs, no verdict | 4, 6 | `50` |
| 1 | verdict failed | 0, 1, 2, 5 | `27` |
| 1 | verdict passed | 1, 2, 5 | `26` |
| 2 | cycle starts | 2, 5, 6 | `64` |
| 2 | verdict failed | 0, 1, 2, 5 | `27` |
| 3 | verdict failed, confirmed | 0, 1, 2, 3, 5, 7 | `AF` |
| 4 | repaired, verdict passed | 2, 3, 5, 7 | `AC` |
| 5 | verdict passed | 3, 5, 7 | `A8` |
| 6 | verdict passed, healed | 3, 5 | `28` |
| 10 | verdict passed, aged | 5 | `20` |

Check `AF`: 01 + 02 + 04 + 08 + 20 + 80 = `AF`. In cycle 4 the fault is still pending, because a cycle is clean only when it ends. The lamp goes
off at the end of cycle 5, the second clean cycle. Cycles 6 to 9 are the 4 aging cycles. The status `20` is no active fault. It says that the check has failed
since the last clear.

A clean cycle 2 would set the count of failed cycles back to 0.

##### A wrong time step

| Real raster | Reported step | Verdict of a constant fault |
|---|---|---|
| 20 ms | 20 ms | 5 steps · 20 ms = 100 ms |
| 100 ms | 20 ms | 5 steps · 100 ms = 500 ms, too late |
| 100 ms | 100 ms | 1 step · 100 ms = 100 ms |

The second row is a mistake: somebody moved the process and forgot the time. The third row has the right time, but only two results decide.

#### 4. Elsewhere

The AUTOSAR Dem has a time-based debounce that works differently (SWS Dem 7.7.3.2). The monitor reports *pre-failed* once, and the Dem timer
runs by itself. More pre-failed reports do not restart it. The monitor sends no time step, so this mistake cannot happen. A *pre-passed* report starts the
timer for the other direction.

The Dem calculates the UDS status outside the report call (7.7.1.2). As an option, aging also clears bit 5 (7.7.8).

**Related**
- [03 · Signal quality and substitute values](03_signal_quality_and_substitute_values.md)
- [05 · Find what blocks a function](05_find_what_blocks_a_function.md)
- [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [Integration Recipes](../../15_Integration-Recipes/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
