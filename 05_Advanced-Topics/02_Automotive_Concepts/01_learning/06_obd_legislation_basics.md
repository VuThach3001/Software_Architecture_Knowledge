---
id: automotive-concepts-n-06-obd-legislation-basics
title: OBD legislation basics
kind: concept
packages: [NeoDSMBas, NeoDiaBas]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.6, 7.7.9.3, 7.9.1, 7.9.3, 7.9.4, 7.9.6" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDIUMPR" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSMRdy" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDTR" }
    - { package: NeoDiaBas, path: "NeoDiaBas" }
status: reviewed
---

# Cornell Notes

## Topic: OBD legislation basics

### Cue Column
- Whom does OBD protect, and from what?
- What is the difference between a pending and a confirmed fault?
- What does "readiness" tell an inspector?
- Why is a monitor that never runs a legal problem?
- What do the EU and the US do differently?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  state "No fault stored" as N
  state "Pending · lamp off" as P
  state "Confirmed · lamp on" as C
  state "Confirmed · lamp off" as H
  [*] --> N
  N --> P: fault detected
  P --> N: next cycle with a result is good
  P --> C: detected again
  C --> H: 3 good cycles in a row
  H --> N: 40 warm-up cycles without the fault
  H --> C: detected in 2 cycles again
```
*The basic California rule for one fault, simplified (13 CCR 1968.2, section (d)(2)). Some monitors have rules of their own.*

**On-board diagnostics** (OBD) is self-diagnosis that the emission law requires. A broken catalyst makes no noise, and the
driver would not notice it. So the vehicle must find faults that raise the emissions, inform the driver and give the data
to any workshop. The aim is clean air during the whole life of the vehicle, not only on the day of approval.

##### Words you need

| Term | Meaning |
|---|---|
| Monitor | A function that tests one component or system and gives a result |
| Threshold monitor | Reports a fault before the emissions pass a legal **OBD threshold**. It is not the emission limit, but a higher value. |
| Malfunction indicator lamp (MIL) | The engine symbol in the instrument cluster. EU texts call it MI. |
| Diagnostic trouble code (DTC) | Standardised number of a fault |
| Freeze frame | Operating data stored together with the fault |
| Driving cycle | A trip with engine start, driving and engine shut-off. Each law has its own exact definition. |
| Warm-up cycle | A drive in which the engine really becomes warm |
| Readiness | Per group of monitors: have they finished since the memory was cleared? |
| In-use ratio (IUMPR) | How often a monitor could decide, compared with how often the car was driven normally |

##### Why two driving cycles?
A single bad result can come from a rare situation. So the first detection only gives a **pending** code. If the
monitor finds the fault again before the end of the next driving cycle in which it runs, the code is **confirmed** and
the lamp comes on. This is the general rule in California. Rules in other markets are similar in idea, but not in every number.

AUTOSAR does not contain the law. The Dem specification offers operation cycles, counters and a lamp request, and the
project configures them for its market (SWS Dem 7.6, 7.7.9.3).

##### Readiness
Clearing the memory makes the lamp go out, even if nothing was repaired. Readiness shows this. After a clear, the
groups are "not complete" until their monitors have run again. An inspector who sees "not complete" knows that a
missing fault code proves nothing yet.

##### In-use ratio
A monitor with very narrow conditions would never run. Then it would never find a fault. So the law asks for a minimum ratio:

$$\text{ratio} = \frac{\text{numerator: a fault could have been found}}{\text{denominator: normal drives}}$$

Both counters grow by at most 1 per driving cycle. A drive counts as normal only if it fulfils all three conditions
below, outside extreme cold and height. Some monitors have extra conditions. The two texts nearly agree:

| Condition in one driving cycle | California, 13 CCR 1968.2 (d)(4.3.2) | EU, **older text**: Regulation (EC) 692/2008, Annex XI, Appendix 1 |
|---|---|---|
| Time since engine start | ≥ 600 s | ≥ 600 s |
| Faster driving | ≥ 300 s at 25 mph or more | ≥ 300 s at 40 km/h or more |
| Idle without a break | ≥ 30 s | ≥ 30 s |
| Minimum ratio, example value | 0.336 for many monitors | 0.336 for "all other monitors" |

> [!NOTE]
> The EU column is **not the current law**. Regulation (EC) 692/2008 was repealed on 1 January 2022. Its successor (EU) 2017/1151
> points to UN Regulation 83 for these rules. The California column was read in the rule text in December 2026. California
> sets other ratios for some monitors and model years, for example for the diesel particulate filter. For real work, use the valid
> text of the market and model year.

##### EU and US

| | EU | US |
|---|---|---|
| Main texts for cars | (EC) 715/2007 and (EU) 2017/1151, with UN Regulation 83, until Euro 7 replaces them. (EU) 2024/1257 is "Euro 7". | California: 13 CCR 1968.2. Federal rules of the EPA. |
| OBD thresholds | Own table, mostly in mg/km ((EU) 2017/1151, Annex XI, 2.3) | California: often a multiple of the emission standard. The factor depends on monitor, vehicle class and model year. |
| Approval | An authority approves the type before sale | The manufacturer applies for a certificate; California checks the OBD system in detail |
| New step | Euro 7 adds **on-board monitoring** (OBM): the vehicle observes its exhaust emissions, detects when they are too high and can report this | – |

Euro 7 applies to new types of cars and vans from 29 November 2026, and to all new ones from 29 November 2027. Small
manufacturers have more time (Article 21).

Heavy vehicles have their own texts. A worldwide form, **WWH-OBD**, sorts faults into classes A, B1, B2 and C by their effect
on emissions. The Dem supports these classes (7.9.6).

#### 2. In the Reference Package

| Term of the law | Where to start reading |
|---|---|
| Faults, pending and confirmed | `NeoDSMBas/NeoDFES` |
| Readiness | `NeoDSMBas/NeoDSMRdy` |
| In-use ratio | `NeoDSMBas/NeoDIUMPR` |
| Test results for the tester | `NeoDSMBas/NeoDTR` |
| OBD services | `NeoDiaBas`, one folder per service or group of services |

The monitors themselves live in the application packages, next to the function that knows the component. They report
their results to the fault management. This division is the same as in AUTOSAR: the application tests, and the Dem
stores and counts.

Read on in [Fault management](../../03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management/README.md),
[Diagnostic communication](../../03_ECU-Software-Architecture/11_Basic-Software/08_Diagnostic-Communication/README.md) and
[System diagnosis](../../03_ECU-Software-Architecture/12_Application-Software/08_System-Diagnosis/README.md).

#### 3. Worked Example

The invented engine of [note 01](01_engine_control_basics.md) gets a crack in the hose after the turbocharger. A cylinder
receives 700 mg of air where the model expects 870 mg. All drives are invented, and the general rule of California applies.

| Driving cycle | Monitor result | Code | Lamp |
|---|---|---|---|
| 1 | Fault | Pending | Off |
| 2 | No result, the trip was too short | Pending | Off |
| 3 | Fault | Confirmed | On |
| Repair | | Confirmed | On |
| 4, 5, 6 | Good | Confirmed | Off after cycle 6 |
| At least 40 warm-up cycles later | Good | May be erased | Off |

Cycle 2 does not help and does not harm. Only a cycle in which the monitor runs counts as the "next" one.

**The ratio.** Another monitor in the car has the counters 6 and 21.

1. Ratio: 6 ÷ 21 = 0.286. This is below the example value 0.336.
2. The car makes 10 more normal drives, so the denominator is 31.
3. The numerator must reach 0.336 × 31 = 10.4, so 11. The monitor must finish in at least 5 of the 10 drives.
4. Result: 11 ÷ 31 = 0.355.

#### 4. Elsewhere

| Kind of diagnosis | Who decides the content? |
|---|---|
| OBD | The law. Every generic tester can read it. |
| UDS diagnosis of the manufacturer | The manufacturer. It covers all functions, for example the comfort functions. |
| Safety monitoring ([note 05](05_functional_safety_monitoring_concept.md)) | The safety goals. It must react in fractions of a second, while OBD may take several drives. |
| Periodic inspection | The state. It reads OBD data and may measure the exhaust gas. |

**Related**
- [03 · Exhaust after-treatment basics](03_exhaust_aftertreatment_basics.md)
- [Diagnostic stack](../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [UDS and OBD](../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
