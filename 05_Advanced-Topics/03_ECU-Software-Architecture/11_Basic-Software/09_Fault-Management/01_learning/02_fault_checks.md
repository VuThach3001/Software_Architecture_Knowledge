---
id: ecu-bsw-fault-management-n-02-fault-checks
title: Fault checks
kind: concept
packages: [NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3.5, 7.7.1.2, 7.7.1.3" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_report.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_prot.h" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_init.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_no_deb.c" }
    - { package: configuration_output, path: "_neoout/neodfc_auto_conf.c" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
status: draft
---

# Cornell Notes

## Topic: Fault checks

### Cue Column
- What do the eight bits of a check state say?
- What is the difference between the fault level and the debounce level?
- Which bit is cleared at every start, and which ones stay?
- What does the report function do when two cores report at the same time?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Report with fault level"] --> D["Calculate new state"]
  D --> E{"Old state unchanged?"}
  E -- no --> D
  E -- yes --> F["Write state, order in memory"]
  F --> G["Update permissions"]
```
*The report function calculates first and locks only for the comparison and the write.*

A **fault check** answers one question about one possible fault. It has three possible answers: not tested
yet, passed or failed. AUTOSAR calls this object a diagnostic event, and its monitor reports with
`Dem_SetEventStatus`. The [Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
topic explains the event and its status byte.

#### 2. In the Reference Package

Each of the 1,834 fault checks has a number, a debounce method and one state byte. The byte is not the
status byte of the diagnostic protocol UDS. That one is calculated from this byte and other flags when a
tester asks.

##### The state byte

| Bits | Name in words | Meaning |
|---|---|---|
| 0–1 | fault level | 0, 1, 2, 3 for 0 %, 25 %, 50 %, 100 % |
| 2 | debouncing active | Samples are being counted, there is no new verdict yet. |
| 3 | tested | There was a verdict in this cycle. |
| 4 | last verdict failed | The result of the last finished debouncing |
| 5 | passed since clear | At least one "passed" since the memory was cleared |
| 6 | full level seen | The fault level has reached 100 %. A finished "passed" clears the bit. |
| 7 | failed since clear | At least one "failed" since the memory was cleared |

Some more facts per check are in separate bit fields, one bit per check. Examples are "has a memory entry"
and "failed in this driving cycle".

##### Two levels, two questions

A report carries two numbers from 0 to 15:

- The **fault level** says how bad the fault is now. 8 or more counts as a fault. The four stages in the
  state byte are the upper two bits of this number, so 15 becomes stage 3.
- The **debounce level** says how far the debouncing has come. 15 is a finished "failed", 0 is a finished
  "passed", and all values between are "not decided yet".

A yes-or-no monitor uses only the ends of the fault level: 0 or 15. A monitor with a graded result can
report 8 for "half failed". Some functions can then continue with a restriction (note 05).

##### One report, step by step

1. Read the old state and calculate the new one, without a lock.
2. Decide which followers need work. An unchanged state needs no permission update. The event memory needs
   work only for a new verdict, for running debouncing, or when the check already has an entry.
3. Prepare the order for the event memory: failed, passed or *shadow*, an early place for a likely fault.
4. Take a short lock. If the state and the debounce counter are still the old ones, write the state, the
   counter and the order together. Release the lock.
5. If another report came first, go back to step 1 and calculate from the new state.
6. Update the function permissions, after the lock.

The state, the counter and the memory order can never disagree, because one lock covers all three. The
permissions follow a moment later, so they are derived a second time in the background (note 05).

##### Start of a new cycle

The state bytes survive the power-off in the environment RAM (note 01). At the start, only the bit *tested*
is cleared for every check. The last verdict stays. So a pump that was broken yesterday counts as broken in
the first millisecond of today, and nobody has to wait for the first new sample. For single checks, an
option also clears the old verdict at the start.

The standard has a similar pair of ideas: *test not completed this operation cycle* is set at each cycle
start, while the *test failed* bit can be stored.

#### 3. Worked Example

`PumpPress_High` is invented, like all its values. It uses only the fault levels 0 and 15. Its state byte
starts at `28` hex: tested (8) and passed since clear (20 hex).

| Event | Fault level | Last verdict failed | Active | State byte |
|---|---|---|---|---|
| Before the fault | 0 | 0 | 0 | `28` |
| First bad sample, 0 ms | 3 | 0 | 1 | `6F` |
| Verdict "failed", 50 ms | 3 | 1 | 0 | `FB` |
| First good sample, 1,000 ms | 0 | 1 | 1 | `FC` |
| Verdict "passed", 1,040 ms | 0 | 0 | 0 | `A8` |

Check the second row: 3 (level) + 4 (active) + 8 (tested) + 20 hex (passed since clear) + 40 hex (full
level seen) = `6F` hex. The first bad sample already sets the bit *full level seen*. The bit *last verdict
failed* waits for the debouncing.

In the last row the byte is not `28` again. Bit 7 stays set, because the check has failed since the last
clear. Only a clear request removes it.

All four changes happen in the monitor's own call, so in our example on core 1 in the 10 ms task.

#### 4. Elsewhere

In a pure AUTOSAR system the monitor reports to the Dem, which keeps a *monitor status* with two flags:
test failed, and test not completed this operation cycle (SWS Dem 7.7.1.2). There is no graded fault level.
A monitor with a "half failed" result needs two events there, and each event needs its own links to the
functions.

**Related**
- [01 · Fault management architecture](01_fault_management_architecture.md)
- [03 · Debouncing](03_debouncing.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
