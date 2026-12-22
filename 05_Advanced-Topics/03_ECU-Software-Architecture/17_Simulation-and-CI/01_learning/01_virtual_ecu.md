---
id: ecu-simulation-and-ci-n-01-virtual-ecu
title: Virtual ECU
kind: concept
packages: [NeoVBsw, NeoVecuSup, NeoTOOLCONF]
sources:
  code:
    - { package: NeoVBsw, path: "NeoVBsw/vOS/vOs.c", symbols: [vOs_Scheduler, vOs_Terminate] }
    - { package: NeoVBsw, path: "NeoVBsw/vOS/vOs.h", symbols: [vOs_OpMode_e, VOS_1MS_TICK] }
    - { package: NeoVBsw, path: "NeoVBsw/vTasks/vTasks.c", symbols: [Task_Ini] }
    - { package: NeoVBsw, path: "NeoVBsw/vOS/vOsGenerate/VOSGenerate_Task.java", symbols: [SortByTaskname] }
    - { package: NeoVBsw, path: "NeoVBsw/vOS/vOsGenerate/VOsGenerateConstantContainer.java" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSimEnv_vBsw/silver_sil.zip" }
status: draft
---

# Cornell Notes

## Topic: Virtual ECU

### Cue Column
- Which parts of the ECU software stay original on the PC, and which are replaced?
- Which single function drives the whole virtual ECU, and how often is it called?
- In which order do the tasks of one millisecond run, and why is it not the order of the target?
- What happens in the simulation when the software asks for a reset?
- Which results from a virtual ECU can you trust, and which need the real controller?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph PC["Virtual ECU: one library on the PC"]
        A["Application<br/>original"] --> R["RTE<br/>original"]
        R --> B["Basic software<br/>original"]
        B --> M["Drivers<br/>original or replaced"]
        M --> V["Simulated hardware<br/>new"]
        O["Scheduler<br/>replaced"] -.->|"calls"| R
    end
    S["Simulator with<br/>vehicle model"] -->|"one step"| O
    V <-->|"signals"| S
    classDef app fill:#cfe8ff,color:#17324d
    classDef rte fill:#ffe4b3,color:#4d3310
    classDef svc fill:#e6d9ff,color:#302448
    classDef mcal fill:#ffd6d6,color:#512321
    classDef cdd fill:#fff3b0,color:#4a4010
    classDef os fill:#e0e0e0,color:#222
    class A app
    class R rte
    class B svc
    class M mcal
    class V cdd
    class O os
```
*A virtual ECU keeps the upper layers and replaces what touches the hardware: the drivers' environment and the operating system.*

A **virtual ECU** is the ECU software compiled for a PC. A simulator loads it, gives it
sensor values and reads its actuator values. This is **software in the loop** (SIL).
With **hardware in the loop** (HIL) the real controller runs and only the vehicle is
simulated.

The more original code a virtual ECU contains, the more its result says about the real
product. The simplest kind holds one control function. The richest kind runs the
unchanged target binary on a simulated processor. The kind studied here is in between:
original application, RTE and basic software, but compiled with another compiler.

Two standards help to connect such parts. The **Functional Mock-up Interface** (FMI)
packs a model as a zip file, the FMU, with a description and a step function. A
simulator that supports the same FMI version and kind can load the FMU.

#### 2. In the Reference Package

![Four boxes from left to right: the simulator moves time from 41 to 42 ms, the simulated hardware sets an input pin, an original task reads a register held in RAM, and the router passes a lamp output to the model.](assets/01_virtual_ecu-one-step.svg)
*One call of the scheduler function is one simulated millisecond. The times and signals are invented for the picture.*

The result of the simulation build is a 32-bit Windows library (DLL). The simulation
part lives in `NeoVBsw`. It has more than 70 module folders, from a virtual operating system to
virtual buses. The package comes with two ways to use the DLL:

- a small command-line program, which only calls the scheduler function in a loop;
- a project for the simulator **Synopsys Silver**, which calls it every 0.001 s and adds
  input and output files, buses and a debugger.

The post-build step also packs an FMU with its resource files.

##### One function drives everything
`vOs_Scheduler` in `vOs.c` is the only door for time. It is a state machine:

```mermaid
stateDiagram-v2
    [*] --> ECUOFF: DLL loaded, first call
    ECUOFF --> INIT: ignition or wake-up signal
    INIT --> RUN: start-up finished
    RUN --> SHUTDOWN_WAIT: cyclic schedule stopped
    SHUTDOWN_WAIT --> ECUOFF: waiting time over
    RUN --> INIT: reset request
    SHUTDOWN_WAIT --> INIT: reset request
```
*The states of the virtual operating system. It starts switched off, like an ECU without ignition. The DLL stays loaded in all states.*

1. **INIT** calls `Task_Ini`. It starts the simulated hardware first. Then it calls the
   *original* start-up code: `EcuM_Init` once per core, the OS start-up hook, and
   the original init tasks.
2. **RUN** does the work of one step: simulated hardware, virtual drivers, then the
   original cyclic tasks, then the models of external chips.
3. **SHUTDOWN_WAIT** runs the original shutdown task every 10 ms until the time is over.
4. **ECUOFF** is also the first state. It only watches the supply, ignition and wake-up signals.

A reset leads to INIT only while the ignition or a wake-up signal is on. Without them the virtual ECU
goes to ECUOFF.

Normally one tick is 1 ms. A setting in the simulation configuration selects a finer tick
of 100 µs. Then 1 ms equals 10 ticks (`vOs.h`).

##### Tasks become function calls
The list of cyclic tasks is not written by hand. The generator takes the tasks from the same
schedule table values as the target OS and their periods from the OS overview file (see
[From schedule to configuration values](../../09_OS-and-Scheduling/01_learning/09_from_schedule_to_configuration_values.md)).
But it uses only the period. The offsets in the table have no effect:

| Question | Real ECU | Virtual ECU |
|---|---|---|
| Who starts a task? | OS kernel | A generated `Os_ActivateTask` that calls the task body directly |
| Can another task interrupt it? | Yes, by priority | No, it runs to its end |
| How many cores? | Several, at the same time | One thread, one task after another |
| Order inside one step | Priority and offsets | Fixed when the code is generated: period in the task name, then name length, then second name part |
| How long does a task take? | Real execution time | No simulated time at all |

If a task activates another task, the second one runs at once, inside the first.
So the order is always the same. A test gives the same result every time, but it shows
only one of the many orders that can happen on the target.

##### Reset without restart
On the target, a reset starts the program again and the start-up code fills RAM. On the
PC the DLL stays loaded, so nothing would clear the variables. The virtual OS therefore
saves all start values at the first call and copies them back at each reset. A soft
reset keeps the RAM area that survives resets. A hard reset restores this area too.
The jump out of the running task is done with the C functions `setjmp` and `longjmp`.

##### What a result proves
| Good to test on the PC | Needs the real controller |
|---|---|
| Control logic, limits, state machines | Execution time, core load, stack use |
| Data flow through RTE and basic software | Preemption, races between cores |
| Diagnosis and communication content | Electrical behaviour, bus timing |
| Start-up and shutdown *order* | Start-up *time* |
| Saving and restoring data | Hardware protection, for example memory protection |

> [!IMPORTANT]
> A different compiler builds the PC version. A pass on the PC says that the source code
> is right. It does not say that the target binary is right.

#### 3. Worked Example
**How fast does the simulation run?** The virtual OS compares simulated time with the
time that has passed on the PC. The *real-time factor* is simulated time divided by PC time.

| Run (invented) | Simulated | On the PC | Factor |
|---|---:|---:|---:|
| Small test | 100 ms | 50 ms | 2.0 |
| Same test with full logging | 100 ms | 200 ms | 0.5 |
| Drive cycle of 1,800 s at factor 2.0 | 1,800 s | 900 s | 2.0 |

A factor of 0.5 is slow but correct: the software cannot notice it, because its clock
only moves with the scheduler calls. The factor matters only when something outside runs
in real time, such as a real bus or a person at a panel.

The factor also says nothing about the ECU. If a task needs 20 µs on the PC, you cannot
calculate its time on the target from this number.

#### 4. Elsewhere
| Way | What runs | Use |
|---|---|---|
| Virtual ECU, native code (this note) | Source code, PC compiler | Fast tests of the whole software |
| Processor simulator, for example QEMU | Target binary | Tests of the final code, slower |
| FreeRTOS POSIX port | Application and kernel, with a port for Linux | Small open-source projects |
| AUTOSAR Adaptive | Processes on a POSIX system | The software runs on a PC with few changes |
| HIL | Real controller, simulated vehicle | Timing, electrics, protection |

**Related**
- [Virtual BSW stubs](02_virtual_bsw_stubs.md) · [SIL build scripts](03_sil_build_scripts.md)
- [Run-time and stack measurement](../../09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md) · [Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)
- General: [SIL and HIL testing](../../../../02_Software/09_Testing/03_SIL-HIL-Testing/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
