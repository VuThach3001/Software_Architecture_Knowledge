---
id: ecu-bsw-fault-management-n-05-inhibition
title: Inhibition
kind: concept
packages: [NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.2.1.5, 7.2.1.6, 7.2.2.2, 7.2.2.3" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_updt_dfc.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_updt_dsq.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_updt_dfes.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_init.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_mon.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSQ/neodsq_report.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSCHED_Eval/neodsched_eval_proc.c" }
    - { package: configuration_output, path: "_neoout/neodinh_auto_conf.c" }
    - { package: configuration_output, path: "_neoout/neodinh_auto_pub.h" }
status: reviewed
---

# Cornell Notes

## Topic: Inhibition

### Cue Column
- What are the three kinds of sources that can stop a function?
- What does a limit such as "failed, debounced" select?
- Why does a trip limit act longer than the fault itself?
- Why is it useful to derive permissions a second time?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Fault check changed"] --> U["Compare old and new conditions"]
  B["Signal quality changed"] --> U
  C["Lamp state changed"] --> U
  U --> L["Links of this source only"]
  L --> W["Status of each function"]
  W --> P{"No reason active and trip permission there?"}
  P -- yes --> R["Function may run"]
  P -- no --> N["Function uses its fallback"]
```
*A change walks from the source to the functions. A function only reads its own status.*

**Inhibition** stops a function when its inputs or actuators have a fault. Each function has a number, the
function identifier (FID). A **link** connects a source with a FID and has a condition. The topic
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) explains the status
of a function. Short reminder: it holds a count of the active reasons and a permission for the current **trip**,
which is roughly one driving cycle. The function needs a count of 0 and the trip permission. A
monitor under the scheduler also needs its release (see below).

#### 2. In the Reference Package

##### Links are stored per source

Each source has its own list of places. A place holds a FID and a limit.

| Source | What its list contains |
|---|---|
| Fault check | The functions that must stop when this check fails |
| Signal quality | The functions that need this signal in good quality |

The order "source to functions" makes the update fast: one change touches only the list of this source. The
opposite question, "why is this function stopped?", is expensive, because it needs a search through all
lists. For this question the package has special observer functions.

This layout is no contradiction to AUTOSAR. The FiM specification suggests the same one as a possible
implementation: a list of FIDs and masks for each event (SWS FiM 7.2.2.2).

##### What a limit selects

A link of a fault check has a limit. The limits combine a few simple ideas:

| Idea | Choices |
|---|---|
| Fault level (note 02) | only the full fault, or already a partial one |
| Debouncing | wait for the verdict, or act on the first bad sample |
| Test state | also stop while not tested, only when tested, or ignore |
| Duration | until healed, or until the next trip |
| Lamp | only while the warning lamp is requested by this fault |

Not every combination exists. The update function translates the old and the new check state into two sets
of active limits. The difference of both sets shows which limits have changed. If nothing has
changed, it does not touch any link.

Two results are easy to miss:

- **Without debouncing** means: stopped as soon as the first bad sample arrives. The limit stays active until
  the count is back at 0, or until the fault is healed.
- **Debounced** limits stay active during the whole healing time. A first good sample does not release them.

##### Reversible and trip limits

A normal limit adds a reason, and healing removes it again. A **trip limit** also takes away the permission for
the trip. Healing removes the reason, but the trip permission comes back only with the next trip. At the change
of the trip, the new permission is prepared first and then taken over. If the fault is still there at this
moment, the next trip starts without permission.

##### Signal quality as a source

A **signal quality** is a grade for one signal. A higher grade means worse. A link becomes active when the
quality reaches its limit. At the start every quality has the worst grade. A function that depends on a
signal therefore waits until its producer has reported for the first time.

This separates two questions. A fault check says "something is broken". A quality says "this value is a
substitute now". A function that only needs the value can depend on the quality and ignore the reason.

##### The scheduler

Some monitors must not run at the same time, for example because both move the same valve. The scheduler in
`NeoDSCHED_Eval` solves this. It is a cyclic process and works in two steps: it updates the priorities, and then it gives
releases. It starts with the FID that has the highest current priority among those that
could run, and asks incompatible FIDs to stop. Then it continues with the next priority. The design also has a
handshake: a function can confirm its stop before another one is released.

##### Differences need a second look

The update function works with differences: it adds or takes away one reason. This is fast, but a mistake would
stay, because nobody counts from the beginning. The general answer to this problem is a second calculation. It
derives the permissions from all sources and compares them with the stored ones. It needs much more time, so it
runs in small slices in the background. The package has such a process too.

A small invented example shows the difference in effort. With 200 sources and 10 links each, one change touches
10 links. The second calculation has to look at 200 × 10 = 2,000 links.

#### 3. Worked Example

The invented check `PumpPress_High` has three links in this example. The functions are invented too.

| Function | Limit |
|---|---|
| A · high-pressure mode | 100 %, without debouncing |
| B · leak test | 100 %, debounced |
| C · learning of pump values | 100 %, debounced, trip limit |

No other source is active. Every function starts with 0 reasons and with the trip permission. The times come
from note 03. The number in the table is the count of active reasons.

| Time | Event | A | B | C |
|---|---|---|---|---|
| 0 ms | first bad sample | **stopped**, 1 | runs, 0 | runs, 0 |
| 40 ms | one good sample, debounce count still above 0 | stopped, 1 | runs, 0 | runs, 0 |
| 100 ms | verdict "failed" | stopped, 1 | **stopped**, 1 | **stopped**, 1, no trip permission |
| 1,000 ms | first good sample | stopped, 1 | stopped, 1 | stopped, 1, no trip permission |
| 1,080 ms | verdict "passed" | **runs**, 0 | **runs**, 0 | stopped, 0, no trip permission |
| next trip | trip permission renewed | runs, 0 | runs, 0 | **runs**, 0 |

All changes up to 1,080 ms happen in the report call of the monitor, so in its 20 ms task. The
functions see the change at their next query, on any core. A was stopped for 1,080 ms and B for 980 ms.

Compare this with the event memory: in the training project the entry follows up to 200 ms later (note 04). The permission does not
wait for it.

#### 4. Elsewhere

The AUTOSAR FiM knows four conditions for a link: last failed, not tested, tested, and tested and failed (SWS
FiM 7.2.2.2). It has no graded fault level, no trip limit and no signal quality. A project that needs a stop
until the next cycle must build it in the application. The advantage of the standard model is that every
engineer can read the configuration.

**Related**
- [02 · Fault checks](02_fault_checks.md)
- [06 · Ratio monitoring](06_ratio_monitoring.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
