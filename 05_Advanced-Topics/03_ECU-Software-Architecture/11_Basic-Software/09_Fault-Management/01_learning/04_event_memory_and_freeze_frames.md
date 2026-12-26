---
id: ecu-bsw-fault-management-n-04-event-memory-and-freeze-frames
title: Event memory and freeze frames
kind: concept
packages: [NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.7.1.4, 7.7.2.1, 7.7.2.4, 7.7.4, 7.7.7.1, 7.7.7.2, 7.7.8, 7.7.9.1" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_decouple_inlfct.h" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_scan_order.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_init.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_entry_diag_res.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_entry_state.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_env.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSMAux/neodsmaux_syc_postdrive.c" }
    - { package: configuration_output, path: "_neoout/neodfes_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: Event memory and freeze frames

### Cue Column
- Who creates an entry, and who moves it to the next state?
- When does a new fault push an old one out?
- Which data does a freeze frame contain, and when is it captured?
- What must happen before an entry disappears by itself?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> Shadow: fault is likely
    [*] --> Pending: failed
    Shadow --> Pending: failed
    Pending --> ConfirmedLampOn: failed in enough cycles
    Pending --> Service: healed
    ConfirmedLampOn --> ConfirmedHealing: first clean cycle
    ConfirmedHealing --> ConfirmedLampOff: enough clean cycles
    ConfirmedHealing --> ConfirmedLampOn: failed again
    Service --> [*]: delete counter 0
    ConfirmedLampOff --> [*]: delete counter 0
```
*The main states of one entry. The words are ours. The real table has more states, for example for permanent
trouble codes.*

The **event memory** keeps faults for the workshop. An entry holds the fault, its state, some counters and a
**freeze frame**: a snapshot of operating data from the moment of the fault. The standard names the steps
event retention, fault confirmation, healing and aging (SWS Dem 7.7.2.1, 7.7.4, 7.7.9 and 7.7.8). The
general topic [Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
introduces them.

#### 2. In the Reference Package

The memory is in `NeoDSMBas/NeoDFES`. A project chooses its size. Each fault check belongs to a **fault
class**. The class decides how a fault behaves: its priority, how often it must fail before it is
confirmed, and when it heals and disappears.

##### Three workers

| Worker | Where | Job |
|---|---|---|
| Reporter | task of the monitor | Finds or creates the entry, sets the order flags |
| Data process | a fast cyclic task | Captures freeze frames |
| Order process | a slower cyclic task | Moves entries to the next state, a few per call |

The reporter creates the entry itself, inside its short lock. So the place is reserved at once, even though
the state changes later.

##### Early place: the shadow entry

An entry can be created before the verdict. When the debounce level reaches a calibrated limit, the reporter
places a **shadow** order. A tester cannot see a shadow entry. It reserves the place and allows an early
freeze frame. When the verdict "failed" follows, the entry becomes *pending* and the freeze frame is captured
again. A frame that the monitor itself stored in advance is different: it is kept.

##### When the memory is full

A memory has fewer places than there are fault checks. So a new fault can meet a full memory. R19-11 lets a project
choose the strategy (7.7.2.4): no displacement, or displacement by these criteria, one after the other:

| Order | Criterion | Rule |
|---|---|---|
| 1 | Priority | A more important event replaces a less important one |
| 2 | Active or passive, only in the full strategy | A *passive* event, whose last verdict is "passed", goes first (7.7.1.4) |
| 3 | Age | The oldest of the remaining candidates goes |

If no entry may be replaced, the new event gets no place. For emission-related events the standard has an extra
option that protects important entries.

The choice has consequences for the workshop. The first fault of a chain is often the cause, and the later ones are
effects. If the memory is small, a chain of effects can push out the cause. Three questions help in a review:

- Is the memory large enough for the longest chain that you expect?
- Do the priorities put causes before effects?
- What happens to a new fault of equal priority?

##### The freeze frame

A freeze frame is a list of data identifiers. The project defines the list. The process reads the values through the same
read functions that answer a tester. In each call it looks for entries that wait for a frame, and it limits the number
of captures, so that the task stays short. A new fault can need more than one capture, for example its frame and
its environment data. If two entries need a frame in the same call, the data is read once and copied for the second
entry. So faults that appear together show the same moment.

The size of a frame is easy to estimate. An invented frame with 6 identifiers of 2 bytes and 4 of 1 byte has
6 · 2 + 4 · 1 = 16 bytes. With 10 places in the memory this is 160 bytes, for one frame per entry.

The snapshot is late by up to one task period, and later if many faults come together. Fast signals can
differ from the values at the verdict. A monitor that needs exact values can store the frame in advance.

If the fault goes away and comes back, the first frame stays. Only the small block of environment data and an
occurrence counter are updated. A second storage place holds a frame of the latest occurrence.

##### Counters and triggers

An entry has several counters: for confirmation, for healing and for deletion. The class says what makes each
counter move:

| Trigger | Example of use |
|---|---|
| Time | Confirm a fault after some seconds |
| Start of a qualified driving cycle | Count cycles with a failure |
| Close of a driving cycle | Count clean cycles for healing |
| Warm-up cycle | Count towards deletion |

A **clean cycle** here means: the check reported "passed" and never "failed" in this cycle. A cycle in which
the monitor did not run does not count as clean.

The delete counter belongs to the *aging* of the standard. Aging starts when healing is finished, so when the lamp is
no longer requested (7.7.8). At the end of the count the entry is erased and its place is free.

##### End of the drive and next start

A driving cycle ends in two steps:

1. After ignition off, a post-drive sequence runs. It marks the cycle as complete,
   goes once through all entries and prepares the environment RAM for storage (note 01).
2. At the next start, the init sequence goes through all entries again and **closes** the old cycle. Only now do
   the healing counters move. Then the new cycle begins.

#### 3. Worked Example

`PumpPress_High` is invented. The periods are those of the training project in
[note 01](01_fault_management_architecture.md). For its class we take the usual numbers of the public
OBD rules: 2 failed cycles to confirm, 3 clean cycles to switch the lamp off and 40 warm-up cycles to delete.
The shadow limit is an invented debounce level of 60 %.

**Within the first cycle** (sample times from note 03):

| Time | What happens | Where |
|---|---|---|
| 60 ms | Level 62 % ≥ 60 %: the reporter creates a shadow entry | task of the monitor |
| by 80 ms | First freeze frame | data process, every 20 ms |
| 100 ms | Verdict "failed": the reporter sets the order | task of the monitor |
| by 120 ms | Freeze frame is captured again | data process |
| by 300 ms | Entry becomes *pending* | order process, 2 calls of 100 ms |
| 1,080 ms | Verdict "passed": order "passed" | task of the monitor |

The entry stays *pending* after 1,080 ms. The cycle had a failure, so it is not clean.

**Over the driving cycles.** Each row shows the entry after its cycle was closed:

| Cycle | Result | Entry | Confirm counter | Heal counter |
|---|---|---|---|---|
| 1 | failed | pending | 2 → 1 | – |
| 2 | failed | confirmed, lamp on | 1 → 0 | loaded with 3 |
| 3 | clean | confirmed, healing | 0 | 3 → 2 |
| 4 | clean | confirmed, healing | 0 | 2 → 1 |
| 5 | clean | confirmed, lamp off | reloaded with 2 | 1 → 0 |

Cycle 5 is closed at the start of cycle 6. So the lamp stays on during cycles 3, 4 and 5 and is off from cycle 6.
With the lamp off, warm-up cycles count the delete counter down from 40. A new failure loads it again. At 0 the
entry is erased and its place is free.

#### 4. Elsewhere

An AUTOSAR Dem configures the same ideas per event or per trouble code: priority, confirmation threshold,
healing cycles, aging cycles. It can store the freeze frame at different moments, for example when the
*test failed* bit or the *confirmed* bit is set, or when the debounce counter reaches a threshold (SWS Dem
7.7.7.1). The last choice is close to the shadow entry. The Dem captures the data itself, or the monitor stores
it in advance with `Dem_PrestoreFreezeFrame`. This function samples the data directly in the call (7.7.7.2).

**Related**
- [03 · Debouncing](03_debouncing.md)
- [05 · Inhibition](05_inhibition.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
