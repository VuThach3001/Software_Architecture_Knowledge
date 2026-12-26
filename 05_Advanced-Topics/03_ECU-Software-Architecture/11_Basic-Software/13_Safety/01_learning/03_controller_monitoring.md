---
id: ecu-bsw-safety-n-03-controller-monitoring
title: Controller monitoring
kind: concept
packages: [NeoSftyHw, NeoMo]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "2.3.1, 4" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_InstLyr" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ErrHndlg" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ErrMngtModlSw" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ErrMngtModlHw" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_ProgFlowChk/neof_NeoSftyHw_ProgFlowChk.c", symbols: [NeoMoCPFC_Co_Set] }
status: reviewed
---

# Cornell Notes

## Topic: Controller monitoring

### Cue Column
- Which faults can level 2 not find by itself?
- What are the four jobs of controller monitoring?
- What does the pattern "central, partition, diagnosis" mean?
- What does the instance layer solve?
- Why do old `NeoMoC…` function names still exist?
- How does an error request travel from a monitor to a pin?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  L3["Level 3<br/>controller monitoring"]
  L3 --> A["Does the hardware work?<br/>hardware tests"]
  L3 --> B["Does the code run in order?<br/>program flow"]
  L3 --> C["Does an independent<br/>partner agree?<br/>external watchdog"]
  L3 --> D["Can the output really<br/>be switched off?<br/>shut-off path test"]
  classDef ctl fill:#d9f2d9,color:#193c2c
  class L3,A,B,C,D ctl
```
*Controller monitoring has four jobs. None of them knows anything about torque or heaters.*

Level 2 is software. It needs a working core, working memory, a correct clock and a
scheduler that calls it. If one of them fails, level 2 may give a wrong answer or no
answer. Level 3 checks these conditions.

| Fault | Why level 2 is blind | Who finds it |
|---|---|---|
| A jump skips the comparison | The code that would complain never runs | Program-flow check |
| A converter always returns the same number | The value still looks possible | Hardware test |
| The clock runs too fast or too slow | All software times change together | A partner with its own clock |
| An output cannot be switched off | Nobody asks it to switch off in normal life | Shut-off path test |

The AUTOSAR safety document lists the same family of faults: blocked execution,
deadlock, livelock, wrong allocation of execution time (EXP_FunctionalSafetyMeasures
2.3.1). Chapter 4 adds tests of the core and of the RAM.

#### 2. In the Reference Package
Level 3 is the package `NeoSftyHw`. Its 31 module folders (folder listing) fall into
groups. The most important ones are:

| Group | Module folders (`neof_NeoSftyHw_…`) | Note |
|---|---|---|
| Hardware tests | `AdcTest…`, `GtmTest…`, `MemTestRam`, `MemTestNvm`, `HwLogicTest`, `CfgChk` | 05 |
| Program flow | `ProgFlowChk`, `ProgFlowPartn`, `ProgFlowCen` | 07 |
| Shut-off paths | `ShtOffPah…` | 08 |
| Error handling | `ErrHndlg…`, `ErrMngtModlSw`, `ErrMngtModlHw` | this note |
| Infrastructure | `InstLyr`, `CplHndlg`, `Ladp`, `RtePortMpg`, `MpuCntxtWrpr` | this note, 06 |

##### Central, partition, diagnosis
Several separately built programs can share one controller. In the module names of level 3
such a program is called a **partition**. It can contain several OS-applications, so the
word means more here than in note 06. The hardware exists only once. Therefore many
functions are cut into parts, and the name says which part:

```mermaid
flowchart LR
  HW["Hardware unit"] --> CEN["…Cen<br/>central part:<br/>reads and checks"]
  CEN -->|"test status"| P1["…Partn<br/>decides for partition 1"]
  CEN -->|"test status"| P2["…Partn<br/>decides for partition 2"]
  P1 --> DG["…Diag<br/>reports a diagnostic event"]
  P2 --> DG
  classDef ctl fill:#d9f2d9,color:#193c2c
  classDef hw fill:#e0e0e0,color:#222
  classDef svc fill:#e6d9ff,color:#302448
  class CEN,P1,P2 ctl
  class HW hw
  class DG svc
```
*The idea of the split, drawn with two partitions as an example: one part owns the hardware, each partition draws its own conclusion, and diagnosis is separate.*

- **Cen** exists once. It reads the hardware unit and checks the result.
- **Partn** takes over the status and decides what it means for its partition. It needs no
  access to the hardware unit.
- **Diag** talks to fault management. It is kept apart, so the safety code does not
  depend on the diagnostic code.

Not every topic has all three parts.

##### The instance layer
One source file, many instances: `neof_NeoSftyHw_InstLyr` solves this. The layer finds out
which OS-application and which task is running and gives access to the data of that
instance. A generator writes the instance tables from the configuration. Without the layer,
a module that runs in several tasks would need its own copy per task.

##### Complement handling
`neof_NeoSftyHw_CplHndlg` is a small library for the complement idea of note 02: write a
variable together with its complement, and compare the two later.

##### The error path
A monitor that finds a fault does not touch a pin itself. It sends a request:

1. The monitor calls the request interface of `neof_NeoSftyHw_ErrHndlg`. This interface
   is the same for all applications.
2. The module passes the request on to the central part. The code supports two ways: a
   direct call inside one program, and a queue between separately built programs.
3. `neof_NeoSftyHw_ErrMngtModlSw` collects the requests of all partitions for each error
   pin. "Modl" stands for the software model of the pin.
4. `neof_NeoSftyHw_ErrMngtModlHw` is the only module of the chain that controls the
   hardware pin.
5. `neof_NeoSftyHw_ErrHndlgCfgGenr` generates the table that connects applications and
   pins.

The gain is the same as in a communication stack: many users, one owner of the
hardware, and a generated table between them.

##### Old names still work
Older monitoring code used function names that start with `NeoMoC`, for "controller
monitoring". In `NeoSftyHw/neof_NeoSftyHw_ProgFlowChk/neof_NeoSftyHw_ProgFlowChk.c` you
find `NeoMoCPFC_Co_Set` and its partner. They only forward the call to the new
functions. Many source files in `NeoMo` still use the old name. So a new
controller-monitoring package could be introduced without touching each level-2 model.
`neof_NeoSftyHw_Ladp` is the adapter for other old interfaces.

##### Scheduling
The same generator that writes the level-2 dispatchers also writes those of level 3. All of
them stand in `_neoout/neomoexe_co.c`. A dispatcher calls its processes in the configured
order. Note 07 shows how the program-flow check uses this order. The real tasks, cores and
periods are left out here on purpose.

In general, one job of level 3 always needs a partner outside the controller: an
external watchdog with its own clock. The controller has to
prove to it again and again that it still works correctly.

#### 3. Worked Example
Back to the invented heater. Level 2 works well: it computes 1,370 W and compares.
Now look at three invented faults that level 2 cannot see.

| Fault | What level 2 says | What level 3 sees |
|---|---|---|
| A corrupted jump skips the comparison | Nothing. The old "plausible" stays | One mark is missing in the program flow |
| The converter delivers 61 % for every voltage | "Demand is 61 %, all fine" | The converter gives a wrong number for a known test voltage |
| The heater transistor is shorted | "Not plausible", asks for a reaction | The shut-off path test has looked for this before |

Follow the first one through the package structure:
1. The flow check of the heater task delivers its result to the partition part.
2. The partition part compares it with the expectation from the build.
3. The central part learns that this partition is not in order.

The heater monitor itself did nothing wrong and reported nothing. That is why a monitor
that is silent is not the same as a monitor that says "all fine".

#### 4. Elsewhere

| Approach | Controller monitoring | Remark |
|---|---|---|
| Reference package | Own package, split into central part, partition part and diagnosis | Built for several cores and several programs |
| Vendor safety library | Tests delivered by the chip maker | The project still needs program flow and shut-off tests |
| AUTOSAR modules | Core Test, RAM Test, Watchdog Manager | Standard interfaces, one module per topic |
| Small controller | One file with a RAM test and a watchdog trigger | Fine for low risk, hard to argue for high risk |

**Related**
- [01 Three-level monitoring](01_three_level_monitoring_in_the_package.md), [05 Hardware safety tests](05_hardware_safety_tests.md)
- [OS-applications per core](../../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)
- [Task naming](../../../09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md)
- Package page: [Infrastructure (NeoSftyHw)](../../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
