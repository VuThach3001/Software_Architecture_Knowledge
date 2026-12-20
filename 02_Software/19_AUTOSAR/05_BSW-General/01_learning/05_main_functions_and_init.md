---
id: ar-bsw-general-n-05-main-functions-and-init
title: Main functions and init
kind: concept
packages: [configuration_output, generated_intermediates, NeoCanStack]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.11, 7.1.12, 8.3.2, 8.3.3, 8.5" }
    - { release: R19-11, document: SRS_BSWGeneral, section: "5.1.4.11, 5.2.3.2.8" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "y331a, y331b, y331c" }
    - { release: R19-11, document: SWS_RTE, section: "6.5.1, 6.5.2, 8.5.3" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [EcuM_Cfg_Startup.c, EcuM_AL_DriverInitOne, "neof_NeoSftyHw_MpuCntxtWrpr_CanIf_Init_Wrapper.c"] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: ["NeoTask_<Core>_<Period>.c", NvM_MainFunction, CanSM_MainFunction] }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf", symbols: [CanIf_Init.c] }
status: reviewed
---

# Cornell Notes

## Topic: Main functions and init

### Cue Column
- Who may call `<Mip>_Init`, and how often?
- Why does an init function get a configuration pointer, and when may that pointer be `NULL`?
- What must every API do if it is called before init?
- What is a scheduled function, how is it named, and what is its signature?
- Who calls `<Mip>_MainFunction` — and why may no module call it itself?
- What does a main function do if its module is not initialised yet?
- What are exclusive areas, and what may they protect?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant EcuM as EcuM (startup)
    participant BswM as BswM
    participant Mod as Module Xxx
    participant OS as OS task (BSW scheduler)
    Note over Mod: state UNINIT
    OS->>Mod: Xxx_MainFunction()
    Mod-->>OS: returns at once, no error
    EcuM->>Mod: Xxx_Init(&Xxx_Config)
    Note over Mod: state INIT
    OS->>Mod: Xxx_MainFunction() every period
    Mod-->>OS: one slice of work done
    BswM->>Mod: Xxx_DeInit() on shutdown
    Note over Mod: state UNINIT
```
*Life of a BSW module: only the mode managers move it between states; the scheduler drives its periodic work, which does nothing while the module is uninitialised.*

**Init is controlled.** Most modules have an initialisation function `<Mip>_Init`, for
example `CanIf_Init` or `Eep_21_LDExt_Init` (SWS_BSWGeneral 8.3.2). To protect the ECU from a
faulty start, only the ECU State Manager and the BSW Mode Manager may call it
(SWS_BSW_00150). After a reset the init function runs before any other function of the
module — exceptions such as `<Mip>_GetVersionInfo` or a Dem pre-init aside (SWS_BSW_00230) —
and it runs once, again only after a reset or a de-init (SWS_BSW_00231). At its end the module
sets its internal state (SWS_BSW_00071), which the other APIs check: called before init, they
report `<MIP>_E_UNINIT` as a development error (note 06).

**The configuration pointer.** The argument selects one of several configuration sets
(variants) that were compiled into the image. With pre-compile or link-time configuration and
only one set, the init function does not use it and the caller passes `NULL_PTR`; with
post-build configuration or several sets it must point to the selected set. When parameter
checking is on, a violation is reported to Det as an invalid configuration set selection
(SWS_BSW_00050; note 08). The mode manager gets it from the ECU
State Manager, which chose the set at startup.

**De-init** mirrors init: only EcuM and BswM call it (SWS_BSW_00152), only after init
(SWS_BSW_00232), only once (SWS_BSW_00233), and the module sets its state at the
*beginning* of de-init so that late calls are already rejected (SWS_BSW_00072).

```mermaid
stateDiagram-v2
    [*] --> UNINIT: reset
    UNINIT --> INIT: Xxx_Init(ConfigPtr) by EcuM or BswM
    INIT --> UNINIT: Xxx_DeInit() by EcuM or BswM
    INIT --> INIT: Xxx_MainFunction(), APIs
    UNINIT --> UNINIT: Xxx_MainFunction() returns at once; APIs report XXX_E_UNINIT
```
*The state every module keeps for itself; a second Init without DeInit is not allowed.*

**Scheduled functions.** Periodic work runs in *scheduled functions*, called main
processing functions: `<Mip>_MainFunction`, or `<Mip>_MainFunction_<Sd>` when a module has
several, such as a receive and a transmit part (SWS_BSW_00153). They take no parameters and
return nothing (SWS_BSW_00154), and they never enter a wait state, so that they can run in a
basic task (SWS_BSW_00156). No module may call a scheduled function —
not even its own (SWS_BSW_00133, from SRS_BSW_00433). The BSW scheduler, part of the RTE and
mapped onto OS tasks, calls them in the configured order and period, which keeps timing in
one place and visible in the configuration (EXP_LayeredSoftwareArchitecture y331a–y331c).
If a main function is called before its module was initialised, it returns immediately,
without doing anything and without reporting an error (SWS_BSW_00037) — startup order
then never causes false alarms.

| Function | Called by | Arguments | When |
|---|---|---|---|
| `<Mip>_Init` | EcuM, BswM | Configuration pointer (or none) | Once after reset |
| `<Mip>_DeInit` | EcuM, BswM | None | Once, on shutdown or restart |
| `<Mip>_MainFunction[_<Sd>]` | BSW scheduler only | None | Every configured period |
| API services | Upper layers, RTE | As specified | After init |
| Callbacks `<Mip>_<Event>` | Lower layers | As specified | On the lower layer's event |

**Exclusive areas.** Main functions, APIs, callbacks and interrupt routines of one module
can pre-empt each other. A module declares *exclusive areas* in its module description
(SWS_BSWGeneral 7.1.12, SWS_BSW_00038); the BSW scheduler header `SchM_<Mip>.h` then offers
`SchM_Enter_<Mip>_<Area>` and `SchM_Exit_<Mip>_<Area>` for each area (SWS_RTE 6.5.1, 6.5.2),
and the integrator picks the mechanism per area — interrupt blocking, OS resource, OS
spinlock, an RTE plug-in or nothing (`RteExclusiveAreaImplMechanism`, SWS_RTE 8.5.3). An
exclusive area may only protect data inside the module (SWS_BSW_00134).

> [!TIP]
> When a module "does nothing", check two things first: was its init called (look for
> `XXX_E_UNINIT` in the error tracer), and is its main function mapped to a task at all.

#### 2. In the Reference Package
```mermaid
flowchart LR
    ECUM["EcuM_AL_DriverInitOne in _neoout/EcuM_Cfg_Startup.c"] --> W["MPU context wrapper per module"]
    W --> INI["Det_Init, Mcu_Init(&Mcu_Config), … CanIf_Init(NULL_PTR)"]
    TASK["generated OS task body, one per core and period"] --> MF["NvM_MainFunction, CanSM_MainFunction, Com_MainFunctionRx …"]
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef os fill:#e0e0e0,stroke:#666
    class ECUM,W,INI srv
    class TASK,MF os
```
*Init and scheduling are both generated: one list in EcuM's startup file, one function per OS task.*

- Module inits are called from `EcuM_AL_DriverInitOne` in the generated `_neoout/EcuM_Cfg_Startup.c`
  — standard and supplier-specific modules alike, with `Det_Init` before `Mcu_Init` and the
  communication stacks. 86 distinct init functions are called through a generated
  memory-protection wrapper (`_neoout/neof_NeoSftyHw_MpuCntxtWrpr_<Module>_Init_Wrapper.c`); 14 more,
  such as `neo_Gtm_Init`, `neo_Emm_Init` and the repeated `neo_Dme_CoreX_Init`, are called directly. Each init receives its entry of
  `ModuleInitPtrPB` in `_neoout/EcuM_PBcfg.c`: about 50 entries point to a configuration
  structure (`&Mcu_Config`, `&Port_Config` …), 36 are `NULL_PTR` — among them CanIf and the
  rest of the CAN and LIN stacks, which are configured as pre-compile (note 08).
  `EcuM_AL_DriverInitZero` is empty in this configuration.
- Main functions are called from 97 generated task-body files in
  `_neogen/neobuild/filegroup/src_files/rtegen`, named `NeoTask_<Core>_<Period>.c` (e.g.
  `NeoTask_C5_Q1_5ms.c`) or after an event, each call framed by RTE runnable hooks such as
  `Rte_Runnable_CanSM_SE_MainFunction_Start`/`_Return`. `NvM_MainFunction` runs in a background task, `CanSM_MainFunction` in a
  5 ms task, `BswM_MainFunction` in a 10 ms task, and `Com_MainFunctionRx`/`Tx` once per bus
  (`_MAIN_BUS`, `_Motor_SUBCAN`, `_Motor_LIN`).
- Details: planned notes [State manager init lists](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md)
  and [Generated task bodies](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md).

#### 4. Elsewhere

| | AUTOSAR Classic BSW | Zephyr driver | Linux driver |
|---|---|---|---|
| Init | `<Mip>_Init` from EcuM/BswM lists | `DEVICE_DT_DEFINE` with init level (`PRE_KERNEL_1`, `POST_KERNEL` …) and priority | `module_init`, `probe()` per matched device |
| Periodic work | `<Mip>_MainFunction` from generated task | Work queue item, timer, or own thread | Workqueue, timer, kthread |
| Not ready | Main function returns, APIs report `E_UNINIT` | `device_is_ready()` returns false | `-EPROBE_DEFER` |
| Critical section | `SchM_Enter_…` / `SchM_Exit_…` | `k_spin_lock` | `spin_lock_irqsave` |

Zephyr's init levels play the role of EcuM's ordered init lists; the difference is that a
Zephyr driver usually owns its thread or work item, while a Classic module never decides its
own timing.

**Related**
- [06 Development and production errors](06_development_and_production_errors.md) ·
  [08 Configuration classes](08_config_classes_precompile_link_postbuild.md)
- Topic: [Mode management](../../07_Mode-Management/README.md) · [RTE](../../04_RTE/README.md)
- Specific side: [BSW scheduler headers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/12_bsw_scheduler_headers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
