---
id: ecu-end-to-end-flows-n-08-power-on-to-first-task
title: Power on to first task
kind: flow
packages: [NeoBootCtrl, NeoESM, NeoOs, NeoConf, Mem, NeoTDev, NeoInjHyd, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.2, 7.3.3" }
    - { release: R19-11, document: SWS_OS, section: "7.9.31" }
  code:
    - { package: NeoBootCtrl, path: "NeoBootCtrl/neo_NeoBootCtrl" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_Main" }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Startup.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_InitProc.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd" }
    - { package: NeoTDev, path: "NeoTDev/NeoCEngDsT_DD" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Power on to first task

### Cue Column
- Which code runs before the OS, and which after it?
- Where does a stored value become a variable that a function can use?
- Why are there two large init tasks and not one?
- A variable is wrong in the very first cyclic round. Which four places could have written it?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Boot stages<br/>no application code"] --> B["Entry function<br/>of each core"]
  B --> C["EcuM_Init<br/>drivers, stored data"]
  C --> D["StartOS"]
  D --> E["Init tasks<br/>functions"]
  E --> F["Schedule table"]
  F --> G["First cyclic task"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  classDef app fill:#cfe8ff,color:#152f43
  class A,B,D,F oth
  class C svc
  class E,G app
```
*Each stage may only use what the stages before it have prepared.*

At power-on no variable has a meaning. The software must prepare memory, drivers, stored values and functions, and then
start the time. AUTOSAR splits this into the part before the OS (StartPreOS) and the part after it (StartPostOS) (SWS ECUStateManager 7.3.2, 7.3.3).

The stages are described in [startup and shutdown](../../08_Startup-and-Shutdown/README.md). This note follows two values through them:
a **stored** value, the learned injector factor of [note 05](05_nv_data_write_to_flash.md), and a **measured** value, the coolant temperature of
[note 01](01_sensor_to_actuator.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant B as Boot stages
  participant M as neo_Main, each core
  participant E as EcuM
  participant O as OS and its shell
  participant I as Init tasks
  participant T as Cyclic tasks
  B->>M: jump through the jump table
  M->>M: prepare RAM
  M->>E: EcuM_Init
  E->>E: list of driver inits, read stored data
  E->>O: StartOS
  O->>E: StartupHook, EcuM_StartupTwo
  O->>I: autostart task
  I->>I: chain of init tasks
  I->>O: start NeoTable_Drv
  O->>T: first activation
```
*Until `StartOS`, one function calls the next. After it, tasks take over.*

##### The step table

| # | Stage | Core | The stored factor | The coolant temperature | What starts the next step |
|---|---|---|---|---|---|
| 1 | Boot stages (`NeoBootCtrl`, bootloader) | One core first | In flash | A voltage at the pin | Jump to the application |
| 2 | `neo_Main_Core<n>` | Each core | In flash | – | RAM is ready |
| 3 | `EcuM_Init`, list of driver inits | Each core, with its own list | The memory drivers and the adapter start. **Copied to the RAM block** | The ADC driver gets its configuration | End of the list |
| 4 | `StartOS`, `EcuM_StartupTwo` | Each core | In the RAM block | – | Autostart (SWS OS 7.9.31) |
| 5 | First large init task, **Ini** | One core | In the RAM block | Start value for the later stages | Chain to the next init task |
| 6 | Short init tasks | Other cores | – | – | Chain |
| 7 | Second large init task, **IniEnd** | One core | The learning component reads it into **its own variable** | `NeoCEngDsT_DD`, then `NeoCEngDsT_VD` prepare a first value | Chain to the last init task |
| 8 | Last init task | One core | Ready | Ready | Start of `NeoTable_Drv` |
| 9 | First cyclic tasks | All cores | Used | Measured again in each round | The schedule table |

The core of each init task is a decision of the project. The task names in the folder `rtegen` show it, because they follow the
rule `NeoTask_<Core>_<Partition>_<Name>`.

##### Hand-over 1: from an image to the application

The boot stages are programs of their own. They know the application only through its jump table, with one entry per core. Each
core has its own start function, so there is no single `main()`.

##### Hand-over 2: the list before the OS

`_neoout/EcuM_Cfg_Startup.c` holds one generated list of init calls per core. The lists can have different lengths, because a driver is prepared on the core that owns it. The
order of the list is the dependency: flash driver, Fee, then NvM and the adapter. A driver can only use what stands above it.

In this phase there are no tasks yet. A read of stored data may simply wait until it is finished. That makes it a good place to
fill the RAM blocks. After a restart without power loss, the adapter can keep RAM blocks that are still valid.

##### Hand-over 3: two init tasks

The tasks Ini and IniEnd both run a long list of init processes. They do the same kind of work, but in two rounds:

- **Ini**: a component sets its own start values. As a rule, it does not trust values of others yet.
- **IniEnd**: a component can read what others have prepared.

The coolant chain uses both. The value device sets a start value in the first round. In the second round the device component comes
first, and the value device follows a few calls later. The learned factor also waits for the second round.

##### Hand-over 4: time begins

The last init task starts the schedule table `NeoTable_Drv` with a short offset. From now on, tasks come periodically. The first
run of a cyclic process should already find complete inputs.

##### Where would I look?

| Symptom | First place |
|---|---|
| Stored value wrong in the RAM block | Record in flash, or the last after-run ([note 09](09_shutdown_and_after_run.md)) |
| RAM block right, variable of the function wrong | Init process of the function in the IniEnd task |
| Right after IniEnd, wrong in the first round | A cyclic process writes it. Search for the second writer |
| Driver returns nothing | Place of its init call in the list before the OS |
| Value is 0 only in the first round | Init process missing in the schedule. See [note 06](06_process_from_schedule_to_task.md) |
| A task never comes | Is the init chain finished? Has the schedule table started? |

Tests, monitoring and access protection also belong to the start of an ECU. This flow leaves them out.

#### 3. Worked Example

All times are **invented**. The flash holds the factor 0.945 as `7B 3C`. The coolant has 80 °C, so the pin has 1.22 V.

| Time | Stage | Factor in the function | Coolant temperature in the global message |
|---|---|---|---|
| 0 ms | Power on | undefined | undefined |
| 20 ms | Entry of the first core, RAM prepared | 0 | 0 |
| 50 ms | Adapter ready before the OS | 0, but the RAM block has 0x3C7B | 0 |
| 60 ms | `StartOS` | 0 | 0 |
| 65 ms | Ini task | 0 | 20 °C, a start value |
| 80 ms | IniEnd task | **0.945** | **80 °C** |
| 90 ms | First 10 ms round | 0.945 | 80 °C |
| 110 ms | Third 10 ms round | 0.945 | 80 °C |

Check: 0x3C7B = 15,483, and 15,483 ÷ 16,384 = 0.945.

**What if the function read its factor in the first round already?** In this example it would still be right, because the RAM block is ready since 50 ms. So why
wait? With the coolant temperature it would be wrong: a function that reads it in the Ini task may get 20 °C instead of 80 °C. The
result then depends on the order of all calls in this task. The second round makes this risk much smaller.

**What does a wrong start value cost?** Take the correction factor of note 01. At 20 °C it is 1, at 80 °C it is 0.25. The pilot quantity would be 3 + 4 = 7 mg
instead of 4 mg, until the first real value arrives. The time-based steps
of the coolant path need up to 2 + 100 + 100 + 20 = 222 ms (note 01). At 600 rpm, one turn takes 100 ms, so the 240° between two combustions take 66.7 ms. 222 ÷ 66.7 = 3.3,
so three or four pilot pulses would be wrong.

#### 4. Elsewhere

A standard AUTOSAR ECU reads the stored data with `NvM_ReadAll` after the start of the OS, while the BSW mode manager waits for the end. The
components are initialised by runnables that start with an init event or a mode change. A small microcontroller has a simple `main()`: clocks, drivers, variables, then an endless loop.

**Related**
- [09 · Shutdown and after run](09_shutdown_and_after_run.md): the same way back
- [Starting the OS](../../08_Startup-and-Shutdown/01_learning/08_starting_the_os.md)
- [Init, shutdown and special tasks](../../09_OS-and-Scheduling/01_learning/13_init_shutdown_and_special_tasks.md)
- [Startup and shutdown sequence](../../../../02_Software/19_AUTOSAR/07_Mode-Management/01_learning/04_startup_and_shutdown_sequence.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
