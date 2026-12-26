---
id: ecu-bsw-safety-n-01-three-level-monitoring-in-the-package
title: Three-level monitoring in the package
kind: concept
packages: [NeoMo, NeoSftyHw, NeoWdgS, NeoWdgSApl]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "2, 3.7.2" }
  code:
    - { package: NeoMo, path: "NeoMo" }
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: NeoWdgS, path: "NeoWdgS" }
    - { package: NeoWdgSApl, path: "NeoWdgSApl" }
status: reviewed
---

# Cornell Notes

## Topic: Three-level monitoring in the package

### Cue Column
- What does each of the three levels compute or check?
- Why must level 2 not reuse the inputs and code of level 1?
- What can level 2 never prove about itself?
- Which package holds which level?
- How do the watchdog packages fit beside the three levels?
- Which parts are a general concept, and which can be seen in the folders?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  IN["Sensors and requests"] --> L1["Level 1<br/>do the job"]
  IN --> L2["Level 2<br/>compute again and compare"]
  L1 -->|"result"| L2
  L1 --> OUT["Output stage"]
  L2 -->|"permission"| OUT
  L3["Level 3<br/>check the controller"] -->|"checks"| L2
  L3 -->|"permission"| OUT
  classDef app fill:#cfe8ff,color:#152f43
  classDef mon fill:#fff3b0,color:#3d3510
  classDef ctl fill:#d9f2d9,color:#193c2c
  class L1 app
  class L2 mon
  class L3 ctl
```
*Three levels guard one output. Each higher level asks a different question, not the same question again.*

Engine controllers use a safety concept with three levels. It is often called the
E-Gas monitoring concept. AUTOSAR mentions it, but says that it comes from an industry
working group and is **not part of the AUTOSAR standard**
(EXP_FunctionalSafetyMeasures 3.7.2).

| Level | Name | Question |
|---|---|---|
| 1 | Function | What should the output be? |
| 2 | Function monitoring | Is the output of level 1 plausible? |
| 3 | Controller monitoring | Can I trust the controller that runs level 2? |

Two ideas make it work:
- **Independence.** Level 2 reads its own inputs and uses its own code. If it shared a
  wrong input with level 1, both would agree on the wrong answer.
- **Permission.** Level 2 and level 3 do not steer the output. They allow it or take
  the permission away.

AUTOSAR supplies building blocks for this: memory partitioning, timing monitoring,
logical supervision and end-to-end protection (chapter 2 of the same document). How
they are combined is the job of the project.

#### 2. In the Reference Package

```mermaid
flowchart TB
  subgraph A["Level 1"]
    APP["Application packages"]
  end
  subgraph B["Level 2"]
    MO["NeoMo<br/>function monitoring"]
  end
  subgraph C["Level 3"]
    SH["NeoSftyHw<br/>hardware tests, program flow,<br/>shut-off paths"]
  end
  subgraph D["Task supervision"]
    WD["NeoWdgS and NeoWdgSApl"]
  end
  APP --> MO
  MO -->|"program-flow marks"| SH
  MO -->|"error request"| SH
  WD --> HW["Hardware watchdogs"]
  SH --> HW2["Output stages"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef mon fill:#fff3b0,color:#3d3510
  classDef ctl fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  classDef hw fill:#e0e0e0,color:#222
  class APP app
  class MO mon
  class SH ctl
  class WD svc
  class HW,HW2 hw
```
*Level 2 and level 3 are separate packages. The watchdog packages stand beside them.*

##### Where each level lives

| Level | Package | What you see in the folders |
|---|---|---|
| 1 | Application packages (torque, fuel, air, …) | Normal functional modules |
| 2 | `NeoMo` | 53 of its 65 folders start with `NeoMoF` (folder listing) |
| 3 | `NeoSftyHw` | 31 module folders named `neof_NeoSftyHw_<Name>` |
| Beside them | `NeoWdgS`, `NeoWdgSApl` | AUTOSAR watchdog manager, watchdog interface and project helpers |

In `NeoMoF…` the letter F marks a function-monitoring module. The names show the
subject: `NeoMoFTrqCmp_Eng` compares engine torque, `NeoMoFIn_Co` handles inputs,
`NeoMoFInj…` deals with injection.

##### General concept or package fact?

| Statement | Kind |
|---|---|
| Level 2 recomputes with its own inputs | General concept |
| Level 2 is a separate package with its own arithmetic library | Package: `NeoMo/NeoMoFSrv_Lib` |
| Level 3 checks that level 2 ran in the right order | General concept |
| A monitoring process marks its start and its end with two program-flow functions | Package: see note 07 |
| A question-and-answer watchdog outside the controller | General concept |
| Each hardware topic has its own test module | Package: see note 05 |

##### How the levels meet at run time
Nobody writes the list of monitoring calls by hand. A generator in `NeoMo/NeoMoExe_Co`
writes **dispatcher functions**, one set per task, into `_neoout/neomoexe_co.c`. It serves
level 2 and level 3. A dispatcher calls its processes in the configured order. This order
matters, because the program-flow check relies on it.

Which task and which core run the processes is a detail of the safety concept. It is left
out here.

##### Reading order for this topic
1. Note 02 opens one level-2 process.
2. Note 03 shows how level 3 is divided into modules.
3. Notes 04 to 07 take the main mechanisms one by one.
4. Note 08 ends at the output: how a permission is taken away, and how that is tested.

> [!NOTE]
> These notes explain structure. Real limits, times, test results and reactions of the
> reference package are left out on purpose.

#### 3. Worked Example
The whole topic uses one invented function: an electric heater. **All numbers are
invented.** Full power is 2,000 W. The driver asks for a share of it.

![Four steps: level 1 outputs 1,900 W by mistake, level 2 computes 1,370 W as permissible, level 2 finds 1,900 greater than 1,370, level 3 checks that the two level-2 steps ran in order](assets/01_three_level_monitoring_in_the_package-heater-check.svg)
*A wrong level-1 value is found by level 2. Level 3 makes sure that the finding can be trusted.*

1. **Level 1** reads a demand of 60 %. The correct power is 0.60 × 2,000 W = 1,200 W.
   A fault in the code produces 1,900 W instead.
2. **Level 2** reads the demand on its own path and gets 61 %. It computes
   0.61 × 2,000 W = 1,220 W. It adds an invented margin of 150 W for normal
   differences. The permissible power is 1,370 W.
3. **Level 2** compares: 1,900 W is more than 1,370 W. The value is not plausible.
4. **Level 3** does not look at watts at all. It checks that the steps of level 2 ran,
   in the right order, on a controller whose hardware tests pass.

Why the margin? The two demand readings differ by 1 % in normal life. Without a margin
that difference would already look like a fault. With a margin that is too large, a real
fault would hide in it.

#### 4. Elsewhere

| Approach | Idea | Typical use |
|---|---|---|
| Three levels on one controller | Different questions per level, plus an external watchdog | Engine and drive control |
| Lockstep cores | Two cores run the same code, hardware compares | Finds random core faults, not software faults |
| Two controllers | The second one computes and compares | Steering and braking with high availability |
| AUTOSAR building blocks | Partitions, watchdog manager, end-to-end protection | Any project, combined by its own safety concept |

Lockstep and level 2 do not replace each other. Two lockstep cores would both compute
1,900 W from the same faulty code.

**Related**
- [02 Function monitoring](02_function_monitoring.md), [03 Controller monitoring](03_controller_monitoring.md)
- [Automotive concepts (monitoring concept in general)](../../../../02_Automotive_Concepts/README.md)
- [Watchdog stack (general)](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- Package pages: [Application supervisor (NeoMo)](../../../18_Package-Atlas/01_Application-Supervisor/README.md), [Infrastructure (NeoSftyHw)](../../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
