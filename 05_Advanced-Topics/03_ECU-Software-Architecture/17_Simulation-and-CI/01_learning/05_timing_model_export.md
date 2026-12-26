---
id: ecu-simulation-and-ci-n-05-timing-model-export
title: Timing model export
kind: tool
packages: [binaries, logs, configuration_output, NeoTOOLCONF, NeoOs]
sources:
  spec:
    - { release: R19-11, document: TPS_TimingExtensions, section: "3.1, 3.6, 7.1.1, 7.7, 7.8" }
  code:
    - { package: binaries, path: "_bin/mtp/e2a" }
    - { package: logs, path: "_neolog/mtp/e2a/e2a.log" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
status: reviewed
---

# Cornell Notes

## Topic: Timing model export

### Cue Column
- Which four kinds of information does a timing analysis need?
- Which of them are in the exported model, and which are not?
- Why is the model made from the ELF file and not from the source code?
- Where do the task priorities and the core of each task come from?
- How do you get from this model to a response time?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    A["Structure<br/>task calls functions"] --> M["Timing model"]
    B["Mapping<br/>core and priority"] --> M
    C["Activation<br/>period, event"] --> M
    D["Duration<br/>execution time"] --> M
    M --> R["Response time<br/>and core load"]
    M --> S["Simulation of<br/>the schedule"]
    classDef have fill:#d9f2d9,color:#193c2c
    classDef miss fill:#ffd6d6,color:#512321
    class A,B have
    class C,D miss
```
*Four inputs of a timing analysis. Green: in the exported model of the reference package. Red: must come from another source.*

A virtual ECU does not know how long a task takes on the target (note 01). For timing
questions another way is needed: a **model** of the software that a tool can calculate or
simulate. Such a model does not contain the code. It contains tasks, their order, their
cores and their times.

Two public formats are important here:

- **AMALTHEA** is the model format of the Eclipse project APP4MC. It was made for software on
  several cores. One file describes software, hardware, operating system and mapping.
- The **AUTOSAR timing extensions** add timing statements to ARXML. There are views for the
  different steps of the method, from the logical level to the whole ECU
  (TPS_TimingExtensions 3.1, 3.6). They can state a period (7.1.1), an execution order
  (7.7) or an execution time (7.8).

The two answer different questions. AUTOSAR says what *shall* be true. An exported model
shows what *is* in the program.

#### 2. In the Reference Package

```mermaid
flowchart LR
    ELF["ELF and<br/>map files"] --> X["Export tool"]
    OS["OS overview<br/>XML"] --> X
    HW["Hardware model<br/>of the tool"] --> X
    OPT["Option file"] -.-> X
    X --> AM[("AMALTHEA<br/>model")]
    AM --> CK["Access and<br/>allocation checks"]
    AM -.->|"after adding<br/>times"| TA["Timing<br/>analysis"]
    classDef os fill:#e0e0e0,color:#222
    classDef t fill:#cfe8ff,color:#17324d
    class OS os
    class X,AM t
```
*The model comes from the linked program and from the OS configuration. The dashed path to timing analysis is possible, but not part of this build.*

The export runs after the build, started by the post script (note 04). The steps and the
size of the run are described in
[Resource model](../../07_Post-Build/01_learning/10_resource_model.md). This note looks *into* the file.

##### Why from the ELF file?
The source shows what could be called. The linked program shows what is really there.
Inlined functions are gone, unused ones are removed, and each symbol has its final address.
The tool disassembles the program and looks at each function: which functions does it
call, which variables does it read or write?

The price is that some links stay unknown. A call through a pointer has no name in the
machine code. The tool tries to resolve such links, and a coverage report shows which ones it found.

##### What the model contains
The numbers belong to a small **invented** program. A real ECU program can have many more.

| Part of the model | Elements (invented) | Meaning |
|---|---:|---|
| Tasks | 40 | One entry per OS task, with an ordered list of calls |
| Interrupt routines | 25 | The same for interrupts |
| Runnables | 6,000 | In AMALTHEA every C function is a "runnable", not only RTE runnables |
| Labels | 14,000 | Variables and constants, with size |
| Function calls | 22,000 | Which function calls which |
| Label accesses | 90,000 | Who touches which data; read or write where the tool knows it |
| Cores | 2 | With a clock frequency |
| Memories | 8 | With size and access delay |
| Task schedulers | 4 | One per OS application, each fixed to one core |
| Memory mapping | 20,000 | Address of each runnable and label |

Count such numbers in the model file. The log of the run counts the symbols it finds before
it writes the model, so its numbers can differ. A small test shows if a file is
complete in itself: every function and every variable needs exactly one address. Here
6,000 + 14,000 = 20,000, so nothing is missing.

A task points to its scheduler, and the entry holds the **priority**. The scheduler points
to a **core**. So you can follow: task → scheduler → core. This part does not come from
the ELF file. It comes from `neo_OsArSchedExtn_OsOverallConf.xml`, an overview that the
configuration process writes for other tools.

##### What the model does not contain
The search in the file for time gives a clear result:

- **No activation.** AMALTHEA has *stimuli* for periods and events. The option file switches
  their loading off, and the model has none.
- **No execution time.** A runnable can carry a number of clock ticks. None does.
- **No timing requirements.** There is no part for constraints.
- **No stack use.** The option for it is off.

So the file is best described as a **structure and access model**. This
fits its use in this build: checks that ask who may touch which data, and where each object is placed.

The missing parts exist elsewhere in the package:

| Missing part | Where it is |
|---|---|
| Period of each cyclic task | The same OS overview XML has a cycle value per task |
| Execution times | Measured on the target, see [run-time measurement](../../09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md) |
| Execution order rules | ARXML files with AUTOSAR timing extensions, see [Timing extensions](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/01_learning/01_timing_extensions.md) |

> [!NOTE]
> A model is a photo of one build. After the next link, addresses and calls have changed. Keep the
> model together with the ELF file it was made from.

#### 3. Worked Example
**From structure to a response time.** Take three tasks on one core. The model gives priority
and core. We add period and execution time. All numbers are invented.

| Task | Priority | Period T | Execution time C | Load C/T |
|---|---|---:|---:|---:|
| A | high | 1 ms | 0.2 ms | 20 % |
| B | middle | 10 ms | 2.5 ms | 25 % |
| C | low | 100 ms | 12 ms | 12 % |

The core load is 20 + 25 + 12 = **57 %**. This says that there is free time. It does not
say when a task is finished.

For the **response time** of B, count how often A interrupts it. Start with B alone and repeat
until the value stays the same. Always round the number of interruptions up.

1. R = 2.5 ms. A runs 3 times in this window: 2.5 + 3 × 0.2 = 3.1 ms.
2. R = 3.1 ms. A runs 4 times: 2.5 + 4 × 0.2 = 3.3 ms.
3. R = 3.3 ms. A still runs 4 times: 3.3 ms. Finished.

Task B needs 2.5 ms of work but is ready only after **3.3 ms**. This is well before its
next start at 10 ms. The method assumes that all three tasks start at the same moment, that
they can be interrupted at any time and that they never wait for each other.

#### 4. Elsewhere
| Need | Reference package | Alternatives |
|---|---|---|
| Model format | AMALTHEA file from the ELF | AUTOSAR timing extensions; the tool vendors' own formats |
| Open tools | – | Eclipse APP4MC: editor and analysis for AMALTHEA |
| Measured times | Tracer on the target | Tracealyzer or SystemView with FreeRTOS; LTTng on Linux |
| Upper limit of an execution time | – | Static analysis, for example aiT; OTAWA is an open one |
| Call graph only | Part of the model | `cflow`, LLVM call graph, `objdump` with a script |

**Related**
- [CI reports](04_ci_reports.md) · [Virtual ECU](01_virtual_ecu.md)
- [Reading the schedule report](../../09_OS-and-Scheduling/01_learning/15_reading_the_schedule_report.md) · [Multicore and Variants](../../14_Multicore-and-Variants/README.md)
- General: [Timing extensions](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/01_learning/01_timing_extensions.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
