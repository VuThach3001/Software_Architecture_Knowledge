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
status: reviewed
---

# Cornell Notes

## Topic: Fault checks

### Cue Column
- Which facts belong to the state of a check?
- What is the difference between the fault level and the debounce level?
- Which fact is cleared at every start, and which ones stay?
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

Each fault check has a number, a debounce method and a small state. The state is not the
status byte of the diagnostic protocol UDS. That one is calculated from this state and other flags when a
tester asks.

##### The facts in the state

| Fact | Meaning |
|---|---|
| Fault level | How bad the fault is now, in a few stages |
| Debouncing active | Samples are being counted, there is no new verdict yet. |
| Tested | There was a verdict in this cycle. |
| Last verdict failed | The result of the last finished debouncing |
| Passed since clear | At least one "passed" since the memory was cleared |
| Failed since clear | At least one "failed" since the memory was cleared |

These facts are stored together. So one comparison shows whether another report has changed the state in the
meantime. A few more facts per check are kept apart from the state. Examples are "has a memory entry" and
"failed in this driving cycle".

##### Two levels, two questions

A report carries two levels. This note gives both in percent:

- The **fault level** says how bad the fault is now. 0 % is no fault and 100 % is the full fault. From a
  fixed level on, a report counts as a bad sample.
- The **debounce level** says how far the debouncing has come. 100 % is a finished "failed", 0 % is a finished
  "passed", and all values between are "not decided yet".

A yes-or-no monitor uses only the ends of the fault level: 0 % or 100 %. A monitor with a graded result can
also report "half failed". Some functions can then continue with a restriction (note 05).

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

The states survive the power-off in the environment RAM (note 01). At the start, only the fact *tested*
is cleared for every check. The last verdict stays. So a pump that was broken yesterday counts as broken in
the first millisecond of today, and nobody has to wait for the first new sample. For single checks, an
option also clears the old verdict at the start.

The standard has a similar pair of ideas: *test not completed this operation cycle* is set at each cycle
start, while the *test failed* bit can be stored.

#### 3. Worked Example

`PumpPress_High` is invented, like all its values. It uses only the fault levels 0 % and 100 %. It was tested
in this cycle and has only passed since the last clear.

| Event | Fault level | Debouncing active | Last verdict failed | Failed since clear |
|---|---|---|---|---|
| Before the fault | 0 % | no | no | no |
| First bad sample, 0 ms | 100 % | **yes** | no | no |
| Verdict "failed", 100 ms | 100 % | no | **yes** | **yes** |
| First good sample, 1,000 ms | 0 % | **yes** | yes | yes |
| Verdict "passed", 1,080 ms | 0 % | no | no | yes |

Compare the columns. The fault level follows each sample at once. The last verdict waits for the
debouncing, so the two disagree in the second and in the fourth row. In both rows the fact *debouncing
active* explains the difference.

Now compare the first and the last row. They are not the same: *failed since clear* stays, because the check
has failed since the last clear. Only a clear request removes it.

All four changes happen in the monitor's own call, so in our example in the 20 ms task of the monitor.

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
