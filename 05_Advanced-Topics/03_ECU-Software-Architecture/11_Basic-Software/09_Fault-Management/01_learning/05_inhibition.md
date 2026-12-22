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
status: draft
---

# Cornell Notes

## Topic: Inhibition

### Cue Column
- What are the three kinds of sources that can stop a function?
- What does a limit such as "failed, debounced" select?
- Why does a trip limit act longer than the fault itself?
- How does the package check its permissions a second time?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Fault check changed"] --> U["Compare old and new conditions"]
  B["Signal quality changed"] --> U
  C["Lamp state changed"] --> U
  U --> L["Links of this source only"]
  L --> W["Status word of each function"]
  W --> P{"Bits 12 and 13 set?"}
  P -- yes --> R["Function may run"]
  P -- no --> N["Function uses its fallback"]
```
*A change walks from the source to the functions. A function only reads its own status word.*

**Inhibition** stops a function when its inputs or actuators have a fault. Each function has a number, the
function identifier (FID). A **link** connects a source with a FID and has a condition. The topic
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) explains the status word
with its counter. Short reminder: the counter in bits 0 to 12 starts at `1000` hex and goes down by 1 for each
active reason. Bit 13 is the permission for the current **trip**, which is roughly one driving cycle.

#### 2. In the Reference Package

##### Links are stored per source

Each source has its own list of places. A place can hold a FID and a limit, or it can stay empty for later
calibration.

| Source | Number | Places | Smallest list | Largest list |
|---|---|---|---|---|
| Fault checks | 1,834 | 40,688 | 5 | 259 |
| Signal qualities | 527 | 3,688 | 5 | 85 |

Every source has at least 5 places, and 759 fault checks have exactly 5. So an engineer can add a link by
calibration, without a new build. The sum is 44,376 places.

The order "source to functions" makes the update fast: one change touches only the list of this source. The
opposite question, "why is this function stopped?", is expensive, because it needs a search through all
lists. For this question the package has special observer functions.

This layout is no contradiction to AUTOSAR. The FiM specification suggests the same one as a possible
implementation: a list of FIDs and masks for each event (SWS FiM 7.2.2.2).

##### What a limit selects

A link of a fault check has one of 18 limits. They combine a few simple ideas:

| Idea | Choices |
|---|---|
| Fault level (note 02) | 100 %, at least 50 %, at least 25 %, or always |
| Debouncing | wait for the verdict, or act on the first bad sample |
| Test state | also stop while not tested, only when tested, or ignore |
| Duration | until healed, or until the next trip |
| Lamp | only while the warning lamp is requested by this fault |

Not every combination exists. The update function translates the old and the new check state into two bit
patterns, one bit per limit. The difference of both patterns shows which limits have changed. If nothing has
changed, it does not touch any link.

Two results are easy to miss:

- **Without debouncing** means: stopped as soon as the first bad sample arrives. The limit stays active until
  the count is back at 0, or until the fault is healed.
- **Debounced** limits stay active during the whole healing time. A first good sample does not release them.

##### Reversible and trip limits

A normal limit lowers the counter, and healing raises it again. A **trip limit** also clears bit 13. Healing
raises the counter, but bit 13 stays 0 until the next trip. At the change of the trip, a separate bit 14 is
prepared first and then copied to bit 13. If the fault is still there at this moment, bit 14 is cleared and
the next trip starts without permission.

##### Signal quality as a source

A **signal quality** is a value from 0 to 15 for one signal. Higher means worse. A link becomes active when the
quality reaches its limit. At the start every quality is 15, the worst value. A function that depends on a
signal therefore waits until its producer has reported for the first time.

This separates two questions. A fault check says "something is broken". A quality says "this value is a
substitute now". A function that only needs the value can depend on the quality and ignore the reason.

##### The scheduler

Some monitors must not run at the same time, for example because both move the same valve. The scheduler in
`NeoDSCHED_Eval` runs on core 0 every 100 ms. In alternating calls it updates priorities and gives releases, so
each part runs every 200 ms. It starts with the FID that has the highest current priority among those that
could run, and asks incompatible FIDs to stop. Then it continues with the next priority. The design also has a
handshake: a function can confirm its stop before another one is released. Only a small group of FIDs takes part.

##### A background audit

A counter that is only changed by differences deserves a second look. A background process therefore derives in
small slices, from all sources, which functions have an active reason to stop:

1. It marks 128 FIDs per call as "unchanged".
2. It goes through all sources, one source per call: 1,834 + 527 = 2,361 calls, and then the memory entries. It
   notes each function with at least one active source.
3. It waits until all updates that are running have finished.
4. It compares 128 FIDs per call with these notes. If a word was changed in between, its mark is gone and the
   word is left for the next round.
5. It corrects a word that does not fit and counts the correction.

A round needs about 2,400 background calls. Its duration depends on the load of the core.

#### 3. Worked Example

The invented check `PumpPress_High` has three links in this example. The functions are invented too.

| Function | Limit |
|---|---|
| A · high-pressure mode | 100 %, without debouncing |
| B · leak test | 100 %, debounced |
| C · learning of pump values | 100 %, debounced, trip limit |

No other source is active. Every status word starts with counter `1000` and trip bit 1. The times come from
note 03.

| Time | Event | A | B | C |
|---|---|---|---|---|
| 0 ms | first bad sample | **stopped** `0FFF` | runs `1000` | runs `1000` |
| 20 ms | one good sample, count still above 0 | stopped `0FFF` | runs `1000` | runs `1000` |
| 50 ms | verdict "failed" | stopped `0FFF` | **stopped** `0FFF` | **stopped** `0FFF`, trip bit 0 |
| 1,000 ms | first good sample | stopped `0FFF` | stopped `0FFF` | stopped `0FFF` |
| 1,040 ms | verdict "passed" | **runs** `1000` | **runs** `1000` | stopped: `1000`, trip bit 0 |
| next trip | trip bits renewed | runs | runs | **runs** |

All changes up to 1,040 ms happen in the report call of the monitor, so on core 1 in the 10 ms task. The
functions see the change at their next query, on any core. A was stopped for 1,040 ms and B for 990 ms.

Compare this with the event memory: the entry follows up to 100 ms later (note 04). The permission does not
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
