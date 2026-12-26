---
id: ecu-mechanisms-in-practice-n-05-find-what-blocks-a-function
title: Find what blocks a function
kind: concept
packages: [NeoDSMBas, NeoDSMApl, NeoSigQly, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.2.1.6, 7.2.2.2, 7.2.2.3, 7.2.2.4" }
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.7.6" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSQ" }
    - { package: NeoDSMApl, path: "NeoDSMApl" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_Srv" }
    - { package: configuration_output, path: "_neoout/neodsm_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Find what blocks a function

### Cue Column
- Which sources can take the permission away?
- Why is it a counter and not a flag?
- How can a function be blocked when no fault is stored?
- Why does a monitor ask for permission too?
- In which order do I search from the function back to the source?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["Fault check<br/>verdict"] -->|"limit reached?"| C["Count of<br/>active reasons"]
  Q["Signal quality"] -->|"limit reached?"| C
  X["Fade-out of the<br/>diagnosis"] -.->|"holds back new verdicts"| F
  C -->|"0"| P["Permission: yes"]
  C -->|"1 or more"| N["Permission: no"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef res fill:#cfe8ff,color:#17324d
  class F,Q,X,C svc
  class P,N res
```
*Sources add reasons to one count. The fade-out adds no reason. It only stops new verdicts.*

A function must not work with a broken part or a wrong value. So it asks one central place: "Do I have permission?" The name of this
permission is a **function identifier**.

A **link** connects one source with one function. Each link has a **limit**: how bad must the source be? The central place counts the links that are
active now. With 0 active reasons the function may run.

It must be a counter, because reasons overlap. With one flag for two reasons, the first repair would clear the flag, and the function would run too early.
A counter goes from 2 to 1, and the function stays blocked.

##### Held back is not the same as marked bad

At low voltage or during start-up, a diagnosis can give wrong results. So a project can **fade out** a check for this time: its reports
are held back. The value itself is a different matter. If no message arrives, the value is missing in any case.

| | Fault is held back | Value is marked bad |
|---|---|---|
| Question | May we blame a part now? | Can we use this value now? |
| Decided by | Conditions of the diagnosis | Provider of the value |
| Fault memory | No new entry | Not touched |
| Function | No new verdict, so no new reason from it | Blocked, if a link exists |

Both can be true at the same time. Then a function is blocked, and the tester shows no fault.

A fade-out also does not remove a reason. If the verdict was *failed* before, it stays *failed* until the check runs again and passes.

#### 2. In the Reference Package

| Package | Part |
|---|---|
| `NeoDSMBas` | Verdicts, reported qualities, the count and the permission call |
| `NeoDSMApl` | Project part: rules and conditions for the diagnosis |
| `NeoSigQly` | States of a value, such as OK, replacement or invalid ([note 03](03_signal_quality_and_substitute_values.md)) |
| Project folder `NeoConf` | Lists: which source blocks which function |

Two scales have the name "quality". `NeoSigQly` stores a state in a message beside the value. The fault management uses its own number from
0 (good) to 15 (worst), and only this number can be a source here.

A component describes its checks, qualities and function identifiers, and can name sources. Project files can add more.
The final list per function is in `_neoout/neodsm_report.txt`. Read this list, not only the file of the component.

##### What happens inside

1. A check gets a new verdict, or a provider reports a new quality.
2. The report call compares old and new state with the limit of each link of this source.
3. If a link changed, the count of its function goes one up or one down. If not, nothing happens.
4. The function asks in its own task and sees the new answer in its next run.

Some implementations store the count in a packed form together with other bits. So measure it with the variable that is made for display, or
read the description of the word first.

##### Limits

The check `FanDemo_TOilHi` (invented, as are all numbers here) has its first bad result at 2,000 ms, the verdict *failed* at 2,100 ms, the first good result
at 3,000 ms and the verdict *passed* at 3,200 ms.

| Limit of the link | Blocked from | Until |
|---|---|---|
| Failed, debounced | 2,100 ms | 3,200 ms |
| Failed, without debounce | 2,000 ms | 3,200 ms |
| Not tested in this cycle | start of the cycle | first verdict |

"Without debounce" reacts faster, but one disturbed sample is enough to block. A link of a quality is active when the quality is at the limit or worse.

##### A monitor asks too

A check can also need permission before it runs. Example: a sensor supply is broken, so every sensor on this supply looks broken. The fault of
the supply blocks the checks of these sensors. The memory then shows one cause and not many effects.

The general pattern: without permission, a monitor skips its test and starts its debounce again later. The check then has no new verdict, and a
function with the limit "not tested" can stay blocked.

##### Search from the function back to the source

1. **Permission.** Measure it. If it is there, look at the function's own conditions, such as temperature or operating state.
2. **Count.** How many reasons are active?
3. **List.** Read the final sources and limits in the report.
4. **Sources.** Measure the state of each source. The package also has observer functions that name the active ones.
5. **One step back.** For a fault, go to the raw signal ([note 04](04_from_bad_signal_to_stored_fault.md)). For a quality, go to the provider. For "not
   tested", go to the permission of the monitor.
6. **Repeat** until the number of explained reasons is equal to the count.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Blocked, no fault stored | Quality sources | Value is marked bad, the fault is held back or not linked |
| One repair done, still blocked | Count | A second reason is active |
| Blocked since the start | "Not tested" links, first quality report | There is no first result yet |
| Fault stored, function runs | Final list and limit | No link, or the limit is not reached |
| New source has no effect | Final list | The link did not get into the build |
| Short blocks again and again | Limit without debounce | Single bad samples |
| Permission there, no action | The function's own conditions | The reason is not a fault |

#### 3. Worked Example

`FanDemo_FullSpd` is the permission to run the fan at 100 % when the oil is hot. The function runs every 100 ms. It has two links:

| Source | Limit |
|---|---|
| Fault `FanDemo_TOilHi` | failed, debounced |
| Quality of `FanDemo_rReq` | the number for "replacement", or worse |

The receive function also reports the quality to the fault management, as a number. The message `Demo_Climate_01` has a time-out of 500 ms. Its fault
`FanDemo_ReqTout` is held back during the first 5,000 ms after the start. At 0 ms FanDemo is ready and receives one good message. Then the bus
connector falls off.

| Time | Event | Reasons | Permission |
|---|---|---|---|
| 0 ms | Message received, quality OK | 0 | yes |
| 500 ms | Time-out: `FanDemo_rReq` = 300 (30 %), marked as replacement | 1 | no |
| 2,000 ms | First bad result of the oil check | 1 | no |
| 2,100 ms | Verdict failed, fault is stored | 2 | no |
| 3,000 ms | Line repaired, first good result | 2 | no |
| 3,200 ms | Verdict passed | 1 | **no** |
| 4,000 ms | Connector repaired, message received | 0 | yes |

The block lasts 4,000 − 500 = 3,500 ms. The function sees the permission in its next run, so at 4,100 ms at the latest.

**The search at 3,500 ms.** The oil is hot, but the fan stays slow. The tester shows only the oil fault, and it is not active any more.

1. Permission: no. So the reason is a source.
2. Count: 1.
3. The report lists two sources: the oil fault and the quality.
4. The oil check is *passed*. The quality is *replacement*: the one reason.
5. The provider waits for `Demo_Climate_01`. The last message came 3,500 ms ago.

Why is there no fault for the missing message? Its report is held back until 5,000 ms, and the message returned at 4,000 ms. With a flag instead of a
counter, the verdict at 3,200 ms would have given permission 800 ms too early.

`FanDemo_ReqTout` has no link. It has the same cause as the quality, so one broken connector could count as two reasons.

#### 4. Elsewhere

| Question | AUTOSAR R19-11 |
|---|---|
| Counter | The FiM counts up, and permission needs 0 (SWS FiM 7.2.2.3) |
| Sources | Events and components of the Dem, no signal quality |
| Limit | A mask such as "last failed" or "not tested" per link (7.2.2.2) |
| Fade-out | Enable conditions of the Dem: reports are ignored while one is not fulfilled (SWS Dem 7.7.6) |
| Physical conditions | Not part of the permission (7.2.1.6) |

The value side is separate: a receiver can check the status that the RTE returns with the value.

**Related**
- [03 · Signal quality and substitute values](03_signal_quality_and_substitute_values.md)
- [04 · From a bad signal to a stored fault](04_from_bad_signal_to_stored_fault.md)
- [Fault Management](../../11_Basic-Software/09_Fault-Management/README.md)
- [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
