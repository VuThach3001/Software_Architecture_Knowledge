---
id: ecu-asw-application-architecture-n-04-application-supervisor
title: Application supervisor
kind: concept
packages: [NeoESC, NeoHESrv, NeoSysVar, NeoMo, NeoSIA]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.8" }
    - { release: R19-11, document: SWS_OS, section: "7.9.9" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack.c" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_auto_cfg.ct" }
    - { package: NeoHESrv, path: "NeoHESrv/NeoHESrv_Lib/neohesrv_lib.c" }
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS/neosswts_getswt.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Application supervisor

### Cue Column
- What do the five packages of this cluster have in common?
- Why must a function know the time since its last run?
- Why is a stack needed for one number?
- How does each core get its own sample time under the same name?
- What do the engine service macros save?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph S["Application supervisor"]
    TIM["NeoESC<br/>engine-synchronous<br/>timing"]
    VAR["NeoSysVar<br/>software switches"]
    HES["NeoHESrv<br/>helpers for<br/>several banks"]
    SAF["NeoMo and NeoSIA<br/>safety and<br/>security"]
  end
  D["All application domains"]
  O["OS and RTE"]
  O --> TIM
  TIM -->|"sample time"| D
  VAR -->|"switch value"| D
  HES -->|"shared functions"| D
  SAF --- D
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  class TIM,VAR,HES,SAF,D app
  class O os
```
*The supervisor cluster is a group of helpers for the domains. It is not a single program that controls them.*

The name **application supervisor** sounds like one master function. The cluster is something else: five
packages that serve or accompany all domains and belong to none of them.

The most important service is the **sample time**. This is the time between two runs of the same function. Many
algorithms need it:

- An integrator adds *input × sample time* at each run.
- A filter needs the ratio of the sample time to its time constant.
- A ramp moves by *slope × sample time*.

In a 10 ms task the value is known. In an **engine-synchronous task** it is not. Such a task runs at certain crank
angles, so the time between two runs changes with the engine speed. A library function that is called from both kinds of
task must ask for the sample time.

#### 2. In the Reference Package

| Package | Purpose | More in |
|---|---|---|
| `NeoESC` | Starts the engine-synchronous tasks and provides the sample time | This note and [Engine-synchronous tasks](../../../09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md) |
| `NeoSysVar` | Gives access to software switches at run time | [Note 06](06_system_variability_switches.md) |
| `NeoHESrv` | Functions and macros for engines with several banks | This note |

The other two packages, `NeoMo` and `NeoSIA`, contain safety and security functions and are not described here; see
[Safety](../../../11_Basic-Software/13_Safety/README.md) and [Security](../../../11_Basic-Software/14_Security/README.md).

##### The sample-time stack
All functions read the same global variable. Its unit is one microsecond. Many use a short macro that stands for it. To
find all users in a project, search the C files for the variable **and** for the macro.

One variable is not enough, because tasks interrupt each other. A 10 ms task can be interrupted by an engine-synchronous task. When the 10 ms
task continues, it must find its own value again. So `NeoESC_Stack` keeps a **stack**, a list where the last entry is
removed first:

1. At the start of a task body, a **push** stores the new sample time on the stack. Then it writes the public variable.
2. The application processes run and read the public variable.
3. At the end, a **pop** removes the entry and writes the previous value back to the public variable.

The order inside the push matters. The entry is on the stack before the public variable changes. If another task
interrupts between these two steps, its pop restores the entry that is already on the stack.

Push and pop must form pairs. You can check this in your own project: count the calls of both in the generated task files. The two
numbers must be equal.

##### Where the value comes from

The last column shows such a count for the invented demo project of [note 01](01_domain_structure.md). It has six tasks that
use the sample time:

| Kind of task | Source of the sample time | Push calls in the demo project |
|---|---|---|
| Time-synchronous | A generated table: task and core give the period | 3 (10, 20 and 100 ms) |
| Engine-synchronous | The measured time of the last segment or part of a segment | 2 |
| Pre-task of the engine-synchronous chain | The difference between its own last two activation times | 1 |

The sum is 3 + 2 + 1 = 6, so the search for the pop must also find 6 calls.

A **segment** is the crank angle between two neighbouring combustions. The engine position package measures its time. A system
constant can also select time stamps as the source for the second kind.

The table for the first kind is not written by hand. The template `neoesc_stack_auto_cfg.ct` reads the task configuration and
generates one entry for each task. If the period of a task changes, the table follows with the next build.

##### One name, one copy per core
The package runs on several cores. Each core needs its own stack, because the tasks on two cores do not interrupt each other, they
run at the same time. The code still uses only one C name.

This works with the memory layout. The variables lie in a section that exists once in the local memory of every core. The address in the program
is the same, but each core reaches its own copy. For the other cores there is a table of pointers to all copies. A function
uses the normal name and gets the right value on every core.

##### Helpers for several banks
A **bank** is a group of cylinders with its own air or exhaust path. Some engines have one bank, others have two. The package
`NeoHESrv` holds helpers for such engines:

| Part | What it gives |
|---|---|
| `NeoHESrv_Lib` | Functions that make one value out of several: from two banks (minimum, maximum, sum or average), or from the cylinders of one bank or one control unit (minimum, maximum or average) |
| `NeoHESrv_MacroDef` | Macros that add a bank ending to a name, so one source text can serve bank 1, bank 2 or a single bank. With two control units, other macros read a signal from the own IO or take it from a message |
| `NeoHESrv_RCVnsync` | A process that copies the values of the bank to which the current cylinder belongs |

The macros avoid a second copy of the source. A correction is made once and is valid for both banks. Which form is built, a project
chooses with system constants.

#### 3. Worked Example
Follow the stack of one core. The engine is invented: one segment covers 180° of crank angle. The engine
turns at 2,000 revolutions per minute.

One revolution takes 60 s / 2,000 = 30 ms. A segment is half of it: **15 ms = 15,000 µs**.

| Event | Stack | Public sample time |
|---|---|---|
| 20 ms task starts, push | 20,000 | 20,000 µs |
| 10 ms task interrupts, push | 20,000 · 10,000 | 10,000 µs |
| Segment task interrupts, push | 20,000 · 10,000 · 15,000 | 15,000 µs |
| Segment task ends, pop | 20,000 · 10,000 | 10,000 µs |
| 10 ms task ends, pop | 20,000 | 20,000 µs |

Now use the value. An integrator in the segment task adds an error of 4 with a gain of 0.5 per second. One run adds 0.5 × 4 × 0.015 s =
**0.03**. In one second there are 1 / 0.015 = 66.7 runs, which gives 2.0.

At 4,000 revolutions per minute the segment takes 7,500 µs. One run adds only 0.015, but there are 133.3 runs per
second. The result after one second is again 2.0. With a fixed sample time the integrator would run twice as fast at the higher speed.

#### 4. Elsewhere

| Way to get the sample time | Used in | Advantage | Limit |
|---|---|---|---|
| Stack with a global variable | Reference package | No parameter, works in nested tasks | Needs a correct pair of push and pop |
| Fixed constant for each task | Models with a fixed step | No run-time cost | Not usable for engine-synchronous tasks |
| Time stamp difference | Many robot and drone programs | Measures the real time, including delays | Reads a timer at each run |
| Parameter `dt` of the function | Game engines and simulations | Visible in the interface | Every caller must pass it on |

Classic AUTOSAR has no such service for the application. A component knows the period of its timing event from its own
description (SWS_RTE 4.2.2.8). To find out which task is running, the OS offers `GetTaskID` (SWS_OS 7.9.9).

**Related**
- General: [Timing and multicore](../../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)
- Specific: [Generated task bodies](../../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md) · [Engine-synchronous tasks](../../../09_OS-and-Scheduling/01_learning/12_engine_synchronous_tasks.md) · [Supervisor packages](../../../18_Package-Atlas/01_Application-Supervisor/README.md)
- This topic: [Domain structure](01_domain_structure.md) · [System variability switches](06_system_variability_switches.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
