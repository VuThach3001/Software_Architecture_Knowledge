---
id: ecu-end-to-end-flows-n-09-shutdown-and-after-run
title: Shutdown and after run
kind: flow
packages: [NeoSysB, NeoESM, NeoOs, NeoConf, Mem, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.4, 7.4.1, 7.4.2" }
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.2.2.2" }
  code:
    - { package: NeoSysB, path: "NeoSysB/neo_T15" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_Power" }
    - { package: NeoESM, path: "NeoESM/EcuM" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Shutdown.c" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_SycAdapt.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_Q1_Bg.c" }
status: draft
---

# Cornell Notes

## Topic: Shutdown and after run

### Cue Column
- The driver turns the key off. Why does the ECU still have power?
- From which point on does "key on" always lead to a restart?
- Two storage moments exist: which data go in the first, which in the second?
- A learned value is lost after the night. Which stage do you check first?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  K["Key off<br/>terminal 15"] --> D["Logical state<br/>debounced"]
  D --> P["After-run<br/>tasks still run"]
  P --> S["Shutdown<br/>one last list of calls"]
  S --> R["Main relay opens"]
  R --> O["No power"]
  P -.->|"key on again"| B["Driving,<br/>or a restart"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef svc fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class K,R,O oth
  class D,P app
  class S svc
  class B app
```
*The key is only a request. The ECU itself switches off its power, at the very end.*

The ignition key does not cut the power of the ECU. It changes a signal, **terminal 15** (T15). The ECU keeps itself alive with the main
relay. It finishes its work and then opens this relay.

The time between key off and power off is the **after-run**. AUTOSAR describes the last part in two steps: OffPreOS, while the OS still works, and OffPostOS after
it (SWS ECUStateManager 7.4). The parts are in
[system control, power and terminal 15](../../08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md) and
[shutdown and after-run](../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md). This note follows one event, "key off", and one value that must
survive it: the learned injector factor.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant K as neo_T15
  participant S as neo_SyC_States
  participant A as Legacy adapter
  participant E as EcuM
  participant O as OS shell, core 0
  participant P as Main relay
  K->>S: logical state "off"
  S->>S: DRIVE to POSTDRIVE
  S->>A: storage, begin and end
  A-->>S: blocks are written
  S->>S: WAIT, then PREPARE_SHUTDOWN
  S->>E: EcuM_OnGoOffOne
  S->>O: switch to the shutdown task list
  O->>E: EcuM_OnGoOffTwo, with NvM_WriteAll
  O->>E: EcuM_AL_SwitchOff
  E->>P: open
```
*System control leads the first half. The OS shell and EcuM lead the second half.*

##### The step table

| # | Stage | Where | The event here | The learned factor here | What starts the next step |
|---|---|---|---|---|---|
| 1 | Pin | Hardware | A voltage falls | RAM copy, newer than the flash | Cyclic read |
| 2 | `neo_T15` | `NeoTask_C2_Q1_10ms`, core 2 | Raw level, then a logical state | Same | Debounce time is over |
| 3 | `neo_SyC_States`: POSTDRIVE | Same task | Main state of the ECU | Same | Sub-state after sub-state |
| 4 | POSTDRIVE, storage | State machine, and background task on core 1 | – | **Written to flash** by the adapter | Adapter reports "finished" |
| 5 | WAIT | Same as 3 | "Nobody needs me" | In flash | No request |
| 6 | PREPARE_SHUTDOWN | Same as 3 | `Rte_Stop` | In flash | Preparation finished |
| 7 | SHUTDOWN | `EcuM_OnGoOffOne`, new task list | One shutdown task per core | In flash | Cores have ended their normal work |
| 8 | `EcuM_OnGoOffTwo` | Core 0 | A generated list of calls | Other blocks follow: fault memory, NvM | End of the list |
| 9 | `EcuM_AL_SwitchOff`, `neo_SyC_PowerOff` | Core 0 | Relay opens | – | The supply falls |

##### Hand-over 1: from a voltage to a decision

A short drop of the supply looks like "key off". So `neo_T15` waits until the level is stable. Only the logical state starts the
after-run. If you measure the pin and the state at the same time, you see this delay.

##### Hand-over 2: the after-run asks, others work

POSTDRIVE goes through a chain of sub-states: diagnosis, storage, waiting for users and network, diagnosis, storage. The state machine does little itself. It asks
a partner and moves on when the partner is ready. For storage the partner is the legacy adapter. The adapter searches the blocks of this moment, and the background task
writes them. The learned factor belongs to the storage step at the end. The way from there to the pages is [note 05](05_nv_data_write_to_flash.md).

Functions can keep the ECU awake at this stage. They are called **prolongers**. A fan that must still cool the engine is a typical example.

##### Hand-over 3: the point of no return

| State | Key on again |
|---|---|
| POSTDRIVE | The state machine has a way back to DRIVE. A project can choose a restart instead |
| WAIT | The same choice: PREPARE_DRIVE or a restart |
| PREPARE_SHUTDOWN | Always a restart |

The choice is a setting in the configuration of system control. After `Rte_Stop` there is no choice any more: parts of the
software are gone, and a clean restart is simpler than repairing them one by one.

##### Hand-over 4: two storage moments

| Moment | Who | Which data |
|---|---|---|
| After-run, step 4 | Adapter, with all tasks alive | Blocks of functions, for example learned values. A few follow in step 6 |
| Shutdown list, step 8 | Adapter finishes its open orders, `NvM_WriteAll`, then the last adapter work | Data that can change until the end, and the NvM blocks |

A module that wants its data in `NvM_WriteAll` must hand them over before this call. In the list, everything after it comes too late. In the
standard, too, one request saves all blocks at shutdown (SWS NVRAMManager 7.2.2.2).

##### Where would I look?

| Symptom | First place |
|---|---|
| ECU stays awake | Main state and sub-state in `neo_SyC_States`, then the list of prolongers |
| ECU never enters the after-run | Logical state of `neo_T15`, then the raw level |
| Learned value lost | Was it in the RAM copy at step 3? Then step 4 |
| NvM block lost | Is it selected for `NvM_WriteAll`? Was it handed over in time? |
| Restart instead of driving | State at the moment of "key on", and the setting of hand-over 3 |

The time limits, the checks and the protection of this phase belong to the safety concept of a product.

#### 3. Worked Example

All times are **invented**. `neo_T15` reads the level every 10 ms. It needs a stable low level for 30 ms.

**Case A: the driver goes home.** The key turns at 500 ms.

| Time | Stage | Factor in flash |
|---|---|---|
| 500 ms | First low level | 0.950 |
| 510, 520 ms | Still low, waiting | 0.950 |
| 530 ms | Logical state "off", POSTDRIVE | 0.950 |
| 600 ms | First storage step. This block is not in it | 0.950 |
| 3,600 ms | A fan has cooled for 3 s, its prolonger is released | 0.950 |
| 3,640 ms | Second storage step, order placed | 0.950 |
| 3,680 ms | Header written | **0.945** |
| 3,900 ms | WAIT and PREPARE_SHUTDOWN are over | 0.945 |
| 4,000 ms | `NvM_WriteAll` is finished, relay opens | 0.945 |

The ECU lives 4,000 − 500 = 3,500 ms longer than the ignition. The fan needs 3,000 ms of it, 86 %.

**Case B: a short dip.** The engine starts, and the level drops for 20 ms. The reads at 500 and 510 ms see "low". The read at 520 ms sees "high". The 30 ms are
never reached. The logical state stays "on", and nothing happens.

**Case C: the driver comes back.** The same story as case A, but the key returns.

| Key on at | State | Result |
|---|---|---|
| 2,000 ms | POSTDRIVE, the fan still runs | DRIVE or a restart. The flash holds 0.950, the RAM copy 0.945 |
| 3,850 ms | PREPARE_SHUTDOWN | Restart with 0.945 from the flash. The way of [note 08](08_power_on_to_first_task.md) begins |

In the first case the new value is only in the RAM copy. Without a restart it stays there, and the next after-run saves it. With
a restart the power stays on, so the adapter can keep the RAM copy if it is still valid.

#### 4. Elsewhere

With the standard run handling, components request RUN or POST_RUN from EcuM or the BSW mode manager. When the last request is released, the mode manager stops
the RTE, starts `NvM_WriteAll`, waits for it and calls for the shutdown. An ECU that sleeps instead of switching off keeps its RAM and waits for a wakeup. Then the
last step is not a relay, but a sleep mode of the microcontroller.

**Related**
- [05 · NV data write to flash](05_nv_data_write_to_flash.md)
- [08 · Power on to first task](08_power_on_to_first_task.md)
- [04 · Fault to DTC to tester](04_fault_to_dtc_to_tester.md): the fault memory is saved here too
- [ECU state manager](../../../../02_Software/19_AUTOSAR/07_Mode-Management/01_learning/01_ecu_state_manager.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
