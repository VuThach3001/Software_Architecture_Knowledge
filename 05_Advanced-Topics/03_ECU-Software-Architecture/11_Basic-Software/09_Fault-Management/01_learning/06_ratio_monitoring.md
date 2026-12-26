---
id: ecu-bsw-fault-management-n-06-ratio-monitoring
title: Ratio monitoring
kind: concept
packages: [NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.9.4" }
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.2.3.1" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDIUMPR/neodiumpr_proc.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDIUMPR/neodiumpr_conf.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDIUMPR/neodiumpr_init.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDIUMPR/neodiumpr_inf.c" }
    - { package: configuration_output, path: "_neoout/neodiumpr_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: Ratio monitoring

### Cue Column
- What do numerator and denominator count?
- Why can each of them grow by only 1 per driving cycle?
- Why do the rules ask for a ratio and not only for a list of monitors?
- Which ratio of a group does a tester see?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Check has a verdict"] --> N["Numerator + 1"]
  G["Drive was normal enough"] --> D["Denominator + 1"]
  S["Special condition of this monitor"] --> D
  N --> R["Ratio per monitor"]
  D --> R
  R --> M["Lowest ratio of the group"]
```
*The ratio compares how often a monitor could decide with how often the car was driven normally.*

A monitor that never runs finds no fault. So emission rules ask for a proof that the monitors run often
enough in real traffic. The proof is a ratio, called **IUMPR** (in-use monitor performance ratio):

- The **numerator** counts driving cycles in which the monitor could have found a fault.
- The **denominator** counts driving cycles that fulfil a standard driving profile.

An invented example: a ratio of 0.5 means that there was one result for every two normal drives. The standard
gives this task to the Dem (SWS Dem 7.9.4). The basics of events are in the topic [Diagnostic
Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

The folder `NeoDSMBas/NeoDIUMPR` contains the native ratio monitoring. It takes the place of the ratio part of a
standard Dem. Its input comes from the neighbours in the fault manager.

##### Building blocks

| Building block | Job | Neighbour |
|---|---|---|
| Ratio list | Connects a fault check, a FID and a monitoring group | Configuration, generated into `_neoout` |
| Numerator part | Reads whether the monitor has a result | State of the fault check (note 02) |
| Denominator part | Reads whether the drive was normal enough | Driving cycle, conditions of the monitor |
| Inhibition check | Asks whether another fault stops the monitor | Permissions (note 05), event memory (note 04) |
| Group evaluation | Selects the ratio that a tester gets | OBD service `09` (note 09) |
| Storage | Keeps the counters without power | Environment RAM (note 01) |

A cyclic process does this work in slices, because the list can be long. A ratio needs no fast reaction, so a slow task
is enough.

##### What the rules ask for

The rules are public. For cars in California they are in 13 CCR 1968.2. Europe has its own texts for the type approval.
The exact numbers and conditions differ between the texts, but the principles are the same:

| Principle | Reason |
|---|---|
| The numerator grows by at most 1 per driving cycle | Many results in one drive are no better proof than one |
| The denominator grows by at most 1 per driving cycle | It counts drives, not kilometres |
| The denominator needs a minimum driving profile | A very short trip gives no monitor a fair chance |
| Some monitors have an extra condition | They can only run in special situations, for example after a cold start |
| A known fault that stops a monitor must not make its ratio worse | The driver already gets a repair hint for the first fault |
| A counter must not overflow | The ratio has to stay usable for the whole life of the car |

These are rules for every manufacturer. This note does not describe how the product fulfils them.

##### What AUTOSAR adds

R19-11 turns the principles into interfaces (SWS Dem 7.9.4):

- A **ratio id** connects one event, one or more FIDs and one monitoring group.
- The numerator comes from the tested event itself, or the monitor reports it by a function call. The configuration calls
  these ways *observer* and *API*.
- The FID shows which other faults can stop the monitor. So the Dem can reuse the knowledge of the FiM. The FiM
  specification describes the same connection (SWS FiM 7.2.3.1).

The second point needs a decision. A *symmetric* monitor finds "good" as easily as "faulty". Each result proves that it
could have found a fault, so the observer way is enough. An *asymmetric* monitor needs more effort to find a fault than
to see that all is well. Then only the monitor itself knows if a fault could have been found, and it must report this.

##### Groups and the tester

A tester does not get one ratio per monitor. It gets one pair of counters per monitoring group, for example for one kind of
device. The pair with the lowest ratio stands for the group. So a group is only as good as its weakest monitor.

The tester gets both counters and not the finished ratio. It calculates the ratio itself. This shows also how many
drives stand behind the number.

#### 3. Worked Example

All values are invented. The example uses the public principles from above. A group has two monitors, A and B.

| Cycle | Drive normal? | A has a result? | B has a result? | A | B |
|---|---|---|---|---|---|
| Start | | | | 10 / 30 | 6 / 20 |
| 1 | yes | yes, 5 times | no | 11 / 31 | 6 / 21 |
| 2 | no, too short | yes | no | 12 / 31 | 6 / 21 |
| 3 | yes | no | yes | 12 / 32 | 7 / 22 |

1. In cycle 1, five results still count as one.
2. In cycle 2, A gets a numerator without a denominator. This is allowed: a ratio can even be above 1.
3. In cycle 3, A has no result in a normal drive. Its ratio falls.

The ratios are A = 12 / 32 = 0.375 and B = 7 / 22 = 0.318. The tester sees B, so 7 and 22.

What does the result say? B found a result in about every third normal drive. If the rule for this group asked for 0.3, an
invented limit, the group would pass, but with little margin. An engineer would now ask which condition keeps B from
running more often.

#### 4. Elsewhere

In a standard Dem, the monitor reports with `Dem_RepIUMPRFaultDetect` if the numerator uses the API way. A monitor with an
extra condition releases its denominator with `Dem_RepIUMPRDenRelease`. In a vehicle with several ECUs, one of them can
tell the others by a bus signal that the drive was normal. A simple alternative without any ratio is a flag "monitor has
run", as in the *readiness* of a car. It shows that a monitor ran once, but not how often.

**Related**
- [05 · Inhibition](05_inhibition.md)
- [09 · OBD base services](09_obd_base_services.md)
- [Automotive concepts, with the legal background of OBD](../../../../02_Automotive_Concepts/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
