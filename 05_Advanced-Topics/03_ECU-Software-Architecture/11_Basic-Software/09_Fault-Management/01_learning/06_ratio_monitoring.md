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
status: draft
---

# Cornell Notes

## Topic: Ratio monitoring

### Cue Column
- What do numerator and denominator count?
- Why can each of them grow by only 1 per driving cycle?
- What happens when a counter reaches 65,535?
- Which ratio of a group does a tester see?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Check has a verdict"] --> N["Numerator + 1"]
  G["Drive was normal enough"] --> D["Denominator + 1"]
  S["Special condition of this monitor"] --> D
  B["Pending fault blocks the function"] --> X["Both stop for this cycle"]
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

The folder `NeoDSMBas/NeoDIUMPR` contains the native ratio monitoring. The main process runs on core 0 every
100 ms.

##### Two sets of ratios

| Set | Places | Assignment of check and FID |
|---|---|---|
| Calibration | 400 | by calibration |
| Configuration | 35 | generated from the module configurations |

One call works on 8 ratios of a set. The first 50 calls cover the 400 places of the first set. Call 50 also
starts the second set, and 35 ratios need 5 calls. So one round takes 50 + 5 − 1 = **54 calls**, or 5.4 s. At
the end of the drive one call handles everything, so that no result is lost.

##### When the numerator grows

All of these conditions must be true:

1. The fault check has the bit *tested* (note 02), or the monitor has released the numerator by a function
   call.
2. The start of the engine is finished.
3. The numerator is not locked in this cycle.

After the increment the function sets the lock. So the numerator grows by at most 1 per driving cycle, even
if the monitor runs a hundred times.

##### When the denominator grows

The **general denominator** counts cycles with a normal drive. Its conditions come from the emission rules, for
example a minimum time of driving. A single ratio also needs its own activation: a physical signal must have
been in a configured range. Some monitors use special conditions in place of the general one:

| Special condition | For monitors that |
|---|---|
| A long distance since the last count | can only run rarely |
| Conditions for the fuel vapour system | depend on tank and temperature |

The denominator has its own lock and also grows by at most 1 per cycle.

##### What stops both counters

A ratio must not get worse because of a known fault. If a **pending** fault blocks the FID of the monitor,
numerator and denominator are locked for this cycle. The code asks the inhibition part whether the FID is
blocked by an entry that is visible in OBD service 07. The FiM specification has the same rule (7.2.3.1).

The process waits until this information is complete after a start. Otherwise it could count a cycle that has to
be locked.

##### No overflow

The counters have 16 bits. If one of them is at 65,535 before an increment, both are divided by 2 and then
the increment follows. The ratio stays almost the same.

##### Groups and the tester

Laws do not ask for each ratio but for one ratio per monitoring group. The package keeps 10 groups. For
each group it searches the **lowest** ratio. If two ratios are equal, it takes
the one with the larger denominator, because it rests on more drives.

The answer to a tester contains 8 of the groups. Its data has 37 bytes:

| Part | Bytes |
|---|---|
| Number of data items: 18 | 1 |
| General denominator and ignition cycle counter | 2 × 2 = 4 |
| Numerator and denominator of 8 groups | 8 × 4 = 32 |

The tester gets both counters and not the finished ratio. It calculates the ratio itself.

##### Storage

The counters are in the environment RAM, so they survive the power-off. A normal clear of the event memory does
not touch them.

#### 3. Worked Example

All values are invented. A group has two monitors, A and B.

| Cycle | Drive normal? | A tested? | B tested? | A | B |
|---|---|---|---|---|---|
| Start | | | | 10 / 30 | 6 / 20 |
| 1 | yes | yes, 5 times | no | 11 / 31 | 6 / 21 |
| 2 | no, too short | yes | no | 12 / 31 | 6 / 21 |
| 3 | yes, but a pending fault blocks A | no | yes | 12 / 31 | 7 / 22 |

1. In cycle 1, five results still count as one.
2. In cycle 2, A gets a numerator without a denominator. This is allowed: a ratio can even be above 1.
3. In cycle 3, both counters of A are locked. B is not affected.

The ratios are A = 12 / 31 = 0.39 and B = 7 / 22 = 0.32. The tester sees B, so 7 and 22.

**Overflow:** a ratio has 40,000 / 65,535 = 0.6104. In the next normal drive the denominator must grow. Both
counters are halved to 20,000 and 32,767. Then the denominator becomes 32,768. The new ratio is 0.6104 again.

#### 4. Elsewhere

In a standard Dem, the monitor reports with `Dem_RepIUMPRFaultDetect`, or the Dem takes the numerator from the
tested event itself. The configuration calls these two ways *API* and *observer*. The denominator can be
controlled with `Dem_RepIUMPRDenLock` and `Dem_RepIUMPRDenRelease`. The adapter of the package offers these
names too and forwards them to the native part (note 07).

**Related**
- [05 · Inhibition](05_inhibition.md)
- [09 · OBD base services](09_obd_base_services.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
