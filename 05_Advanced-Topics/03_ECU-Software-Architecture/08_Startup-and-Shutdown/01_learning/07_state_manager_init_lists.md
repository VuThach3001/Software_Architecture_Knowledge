---
id: ecu-startup-and-shutdown-n-07-state-manager-init-lists
title: State manager init lists
kind: flow
packages: [NeoESM, NeoConf, Mem, NeoSysB]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.1.2, 7.3.2, 7.3.5, 7.3.6, 7.3.7, 7.9.5, 7.11.3, 8.3.2.2" }
  code:
    - { package: NeoESM, path: "NeoESM/EcuM", symbols: [EcuM_Init, EcuM_Prv_StartSlaveCores, EcuM_Prv_StartOS] }
    - { package: NeoConf, path: "NeoConf/NeoESM/EcuM/EcuM_Callout_Stubs.c", symbols: [EcuM_AL_SetProgrammableInterrupts, EcuM_SwitchOsAppMode] }
status: reviewed
---

# Cornell Notes

## Topic: State manager init lists

### Cue Column
- What does `EcuM_Init` do, in which order, and on which core?
- What are Init Block 0 and Init Block I in the standard, and what fills them here?
- Why are the slave cores started *before* the driver init lists?
- How do the cores wait for each other inside the init lists?
- Where does the standard place `NvM_ReadAll`, and where does this project place it?
- How is the duration of each init phase measured?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  I0["Init Block 0: DET, no config"] --> PB["PB config and check"]
  PB --> I1["Init Block I: MCU, port, GPT, Wdg"]
  I1 --> SO["StartOS"]
  SO --> ST2["StartupTwo: BswM_Init, SchM_Init"]
  ST2 --> UP["UP phase: BswM init list, NvM_ReadAll, comm"]
  classDef svc fill:#e6d9ff
  classDef os fill:#e0e0e0
  class I0,PB,I1,ST2,UP svc
  class SO os
```
*The standard keeps the pre-OS part short and moves most BSW init behind `StartOS` into the BswM.*

`EcuM_Init` is the first AUTOSAR function after the C start-up code. In the
STARTUP phase it runs the **StartPreOS sequence** (SWS_ECUStateManager 7.3.2): program
the interrupt priorities, run *Init Block 0* (`EcuM_AL_DriverInitZero`, drivers that
need no configuration, DET first, 7.3.6), determine the post-build configuration and
check its consistency hash, run *Init Block I* (`EcuM_AL_DriverInitOne`, drivers that
need configuration, such as MCU, port, GPT and watchdog), read the reset reason, select
the default shutdown target, call the loop-detection callout and finally `StartOS`. The
standard asks to keep this short and to use only category I interrupts (no OS
services) until the OS runs. Everything else — the memory stack, `NvM_ReadAll`, the
communication stacks — belongs in the UP phase under the BSW Mode Manager, as an
`EcuMDriverInitListBswM` or rules (7.1.2, 7.3.7). In multicore systems the master
EcuM starts the slave cores after Init Block I (7.9.5). The general sequence is in
`02_Software/19_AUTOSAR/07_Mode-Management`.

#### 2. In the Reference Package

```mermaid
gantt
  title Start-up phases (relative order, not real times)
  dateFormat X
  axisFormat %s
  section Boot chain
  Boot ROM and NeoBootCtrl          :a1, 0, 3s
  Bootloader hand-over           :a2, after a1, 1s
  section neo_Main (all cores)
  RAM init and stacks            :b1, after a2, 2s
  Reset info and early checks    :b2, after b1, 2s
  Vector tables, core gate       :b3, after b2, 1s
  section EcuM_Init (pre-OS)
  PB config and slave start      :c1, after b3, 1s
  DriverInitOne master core      :c2, after c1, 8s
  DriverInitOne other cores      :c3, after c1, 5s
  Synch point and StartOS        :c4, after c2, 1s
  section OS running
  StartupHook and StartupTwo     :d1, after c4, 1s
  Init task chain                :d2, after d1, 3s
  Cyclic tasks (DRIVE)           :d3, after d2, 4s
```
*The bars show order and overlap only; the long `DriverInitOne` bar is the point: almost the whole BSW is initialised before the OS starts.*

##### `EcuM_Init` in this project
The EcuM is the NeoESM package's `EcuM` (`NeoESM/EcuM`), configured to multicore with six OS
cores, one start-up core, and the option to start slave cores early. The sequence:

1. Master: set the phase to START_PREOS. If a project enables it, the callout
   `EcuM_AL_SetProgrammableInterrupts` follows
   (`NeoConf/NeoESM/EcuM/EcuM_Callout_Stubs.c`).
2. Every core: `EcuM_AL_DriverInitZero`, generated into `_neoout/EcuM_Cfg_Startup.c`.
3. Master: `EcuM_DeterminePbConfiguration` and the post-build steps of the standard.
4. Master: `EcuM_Prv_StartSlaveCores` (`NeoESM/EcuM/EcuM_Prv.c`) loops over all OS core
   ids, calls `StartCore` for each and calls `EcuM_ErrorHook` if one fails. This is
   *before* driver init, unlike the standard's order, because the slave cores carry part
   of the init list.
5. `EcuM_AL_DriverInitOne` on **every** core, with a core-specific list.
6. Master: map the MCU reset reason to a wakeup source (note 05), set the default
   shutdown target and mark the EcuM as initialised.
7. Every core: `EcuM_SwitchOsAppMode`, the hook in which a project can choose another
   application mode (note 08), then `EcuM_Prv_StartOS`: `StartOS` with the default application
   mode of the post-build configuration.

The standard leaves init errors to the modules: each one reports and reacts on its own, and
the EcuM ignores the results (7.11.3). With the option "startup duration" the EcuM measures
`DriverInitZero`, `DeterminePbConfiguration` and `DriverInitOne` per core with
`EcuM_GetTicks` and keeps them in microseconds.

##### What the init lists contain
The list is generated into `_neoout/EcuM_Cfg_Startup.c`, one part per core. Count the calls in each part to see
how the work is split. In an **invented** project with three cores, the start-up core has 40 calls, the second core 10 and
the third 3: the start-up core does 40 of 53 calls, about 75 %. The table shows the rough order on the start-up core. It leaves
out the safety and security modules, which have their own places in the list:

| Block | Examples |
|---|---|
| Base | `Det_Init`, system-control first init, timer module, DMA, serial link, SPI, ADC, MCU, port |
| I/O | DIO, PWM, ICU, power-signal, under-voltage |
| — | **set wait point 1** |
| Memory | `Fee_Init`, `NvM_Init`, EEPROM |
| I/O diagnosis | ADC signals, power diagnosis, RTC |
| — | **wait for point 2** |
| System | power manager, `neo_T15_Init`, measurement and calibration, main relay |
| Communication | CAN, LIN, FlexRay stacks, network management, ComM, PduR, Com, FiM |
| Data | **`NvM_ReadAll`**, Dcm, trap-log mirror (note 12) |
| End | system-control last init, **set wait point 3**, synch point, `EcuM_Ini_done` |

##### How cores wait for each other
```mermaid
sequenceDiagram
  participant C0 as Start-up core
  participant C1 as Second core
  participant C2 as Other cores
  C0->>C0: base drivers incl. SPI, DMA
  C1->>C1: start of its own list
  C1-->>C0: wait point 1
  C0->>C1: set 1 (SPI ready)
  C1->>C1: external chips on the SPI bus
  C0->>C0: NvM_Init, I/O diagnosis
  C1->>C0: set 2 (chips ready)
  C2->>C2: own short list
  C1->>C1: rest of its own list
  C0->>C0: T15, comm stacks, NvM_ReadAll
  C0->>C1: set 3
  C0->>C2: set 3
  Note over C0,C2: EcuM_Synch_Point_01 on all cores
```
*Wait points are one-way signals between list positions; the final synch point is a barrier for all six cores.*

The picture shows the principle with two cores that depend on each other. The second core waits for point 1 because its external chips are reached over the serial
peripheral bus that the start-up core initialises. The start-up core waits for point 2 because a later
driver in its list needs those chips. All other cores wait for point 3, then
`EcuM_Synch_Point_01` lets everybody continue to `StartOS` together.

> [!NOTE]
> `NvM_ReadAll` and the communication stacks run *before the OS* here. The standard places them in the UP phase (7.1.2, 7.3.7). With the early
> place, stored data is ready before the first task runs. In return, all this code must do
> without OS services: it cannot wait for an event, and it cannot use a task or an alarm.

#### 3. Worked Example
Adding a new driver that needs NvM data: put its init after `NvM_ReadAll` in the start-up core's
list (it is pre-OS, so no OS services and no waiting on tasks). If it only needs the
SPI and runs on the second core, place it between `wait_1` and `set_2`, and make sure the start-up core
does not need it before `wait_2`.

#### 4. Elsewhere

| Item | AUTOSAR standard | Reference package |
|---|---|---|
| Init Block 0 | DET, drivers without configuration | Generated list, for all cores |
| Init Block I | MCU, port, GPT, watchdog … | One generated list per core, the longest on the start-up core |
| Slave start | After Init Block I | Before Init Block I |
| `NvM_ReadAll`, comm stacks | UP phase, through BswM | Pre-OS, in Init Block I |
| Rest of the BSW init | BswM driver init list recommended | EcuM init list |

**Related**
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)
- [06 Early self-tests](06_early_self_tests.md), [08 Starting the OS](08_starting_the_os.md), [09 Startup two and mode manager](09_startup_two_and_mode_manager.md)
- Package pages: [System services atlas (NeoESM)](../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
