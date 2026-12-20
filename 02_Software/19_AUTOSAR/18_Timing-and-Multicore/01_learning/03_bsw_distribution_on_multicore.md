---
id: ar-timing-and-multicore-n-03-bsw-distribution-on-multicore
title: BSW distribution on multicore
kind: concept
packages: [Rte, NeoESM, NeoConf, NeoBswLib, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_BSWDistributionGuide, section: "1, 2.1.1, 2.1.2, 2.1.3, 2.2.1, 2.2.2, 2.2.3, 2.2.4, 2.2.5, 2.2.6, 2.2.7, 2.2.8, 2.3, 2.4.1, 2.4.2, 2.4.3, 2.4.4, 2.5.6, 2.6, 3.2.3, 3.2.9" }
    - { release: R19-11, document: SWS_OS, section: "7.9.29, 7.9.30, 7.10.4" }
  code:
    - { package: Rte, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: [NeoTask_C2_Q1_10ms, NeoTask_C5_Q1_5ms, NeoTask_C0_Q1_Infra_10ms, EcuM_MainFunction, BswM_MainFunction] }
    - { package: NeoESM, path: "NeoConf/NeoESM/EcuM/EcuM_Common_EcucValues.arxml", symbols: [EcuMEcucCoreDefinitionRef, EcuMDriverInitItem] }
    - { package: NeoConf, path: "NeoConf/NeoBSMM/BswM/BswM_Cfg_SchM.h", symbols: [SchM_Enter_BswM] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h", symbols: [neo_BswSrv_GetLockCommon, neo_BswSrv_GetLockNonest] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap", symbols: [neo_Mpu_MemMap.h] }
status: draft
---

# Cornell Notes

## Topic: BSW distribution on multicore

### Cue Column
- Why would basic software be spread over several cores or partitions at all?
- What is a BSW functional cluster, and what is a BSW partition?
- Which partition runs a BSW function: the one of the task, or the one of the caller?
- How do a master and its satellites share one module, and how do they talk?
- Why do BSW modules use `SchM_Send` and not the RTE across partitions?
- What separates multi-core reentrant from single-core reentrant code?
- Which five multicore types does the guide give MCAL drivers?
- How many BswMs and EcuMs does a distributed system have?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph PA["Core 0: BSW partition A"]
        COMA["communication cluster: Com, PduR, CanIf, Can"]
        SVA["system service master"]
    end
    subgraph PB["Core 1: BSW partition B"]
        IOB["I/O cluster: IoHwAb, Adc, Dio"]
        SVB["system service satellite"]
    end
    SVB <-->|"SchM_Send / SchM_Receive over the IOC"| SVA
    classDef svc fill:#e6d9ff,stroke:#333
    classDef ecu fill:#d9f2d9,stroke:#333
    class COMA,SVA,SVB svc
    class IOB ecu
```
*Clusters stay whole inside one partition; services needed everywhere are split into a master and satellites that talk through the BSW scheduler.*

**Why distribute.** Spreading basic software over BSW partitions serves performance and safety
(EXP_BSWDistributionGuide 1). Performance: if a peripheral is used by one core only, its users,
services and driver should run on that core; a gateway may put the FlexRay cluster on one core
and the CAN cluster on another (2.1.2). Safety: modules of different integrity go into different
partitions (chapter 3).

**Clusters and partitions.** A *BSW functional cluster* is a group of modules that together
reach a bus, memory, I/O or a watchdog — ideally a whole stack from service to driver (2.1.3,
2.1.3.1). A cluster can live in one partition, in all of them, or be split, and there is at most
one QM BSW partition per core (2.1.1); the same cluster exists at most once per BSW partition
(2.1.3.1). Only partitions
with `EcucPartitionBswModuleExecution` set may run BSW: they are the *BSW partitions*
(2.1.3.4).

**Where code runs.** The task mapping decides. An event mapped to a task runs in that task's
partition and core; an unmapped event runs in the partition that caused it. Plain calls between
BSW modules run wherever they are called, so the same function may run on several cores at once
and must be written for it (2.1.3.3, 2.4.1).

| Technique | Idea | Section |
|---|---|---|
| Core-dependent branching | one code, behaviour chosen by `GetCoreID()` or `GetApplicationID()`, or an `Init` per core with its own configuration | 2.2.1 |
| Master/satellite | satellites offer the normal API in their partition; the master coordinates, filters and owns the hardware | 2.2.2, 2.2.7 |
| Disjoint data | the same multi-core reentrant function per partition, each on its own data set (for example Com per bus) | 2.2.2 |
| Shared buffer | without memory protection, call directly and guard module data with exclusive areas | 2.2.4 |
| Atomic library | lock-free updates in the style of C11 atomics | 2.2.8 |

**Master/satellite.** Master and satellites come from one vendor, share one configuration and
mostly one code, and keep the standard API, so other modules do not change (2.2.2, 2.4.2). Their
protocol is not standardised; the vendor decides how much the satellite does.

![A token walks one request from an application on core 5 through the satellite, the IOC and the master on core 1 to the driver and back](assets/03_bsw_distribution_on_multicore-master-satellite.svg)
*Follow the orange token: the caller's delay is the IOC copy, the wait for the master's next main-function run, the driver time, the copy back and the satellite's report.*

**Talking across partitions.** BSW modules cannot use the RTE for this: the RTE may not run yet
during startup. The BSW scheduler therefore offers `SchM_Call`, `SchM_Result`, `SchM_Send` and
`SchM_Receive` (2.2.3) and implements them with the IOC's send and receive functions (2.3). The
OS specification itself expects BSW modules not to call the IOC directly (SWS_OS 7.10.4).

**Reentrancy.** The guide names three levels (2.2.6): *multi-core reentrant* — any concurrency,
by locks or by having no shared state; *single-core reentrant* — safe under preemption on one
core only; *non-reentrant*. Cross-core exclusive areas are *protected spinlocks*: an exclusive
area whose implementation mechanism is `NEO_SPINLOCK`, handled by the BSW scheduler (2.2.4).

> [!WARNING]
> Two spinlocks taken in opposite order on two cores deadlock. The OS forbids nesting unless a
> fixed successor order is configured, and the generator rejects cycles (SWS_OS 7.9.29, 7.9.30).

**MCAL types** (2.5.6), by where the API, the kernel and the hardware elements are:

| Type | API | Kernel | Example in the guide |
|---|---|---|---|
| I | one core | one core | Fls, MemIf, Fee |
| II | every core | one per core, own hardware | Can, Eth, Fr |
| III | every core | runs on the calling core, shared hardware | Dio |
| IV | every core | one core, requests serialised | Adc, Pwm, Icu, Ocu |
| V | every core | several cores, own hardware | none (academic) |

**Placement and modes.** Memory mapping gets a core scope: keywords are GLOBAL by default; a
`_LOCAL` suffix asks the integrator to place code or data in one core's memory (2.6). There is
one BswM per BSW partition and one EcuM per core; the master EcuM starts the other cores
(2.4.3, 2.4.4). For safety partitions, a call across a boundary goes through a task activation, a
trusted function or a read-only direct call (3.2.3). Overhead shrinks with fewer partitions,
whole stacks per partition and fewer IOC copies (3.2.9).

#### 2. In the Reference Package
- **One BswM, six EcuM main functions.** `BswM_MainFunction` is called only in
  `NeoTask_C2_Q1_10ms` (core 2); `EcuM_MainFunction` is called in the `Infra_10ms` task of every
  core (`NeoTask_C0_Q1_Infra_10ms` … `NeoTask_C5_Q1_Infra_10ms`) in
  `_neogen/neobuild/filegroup/src_files/rtegen`.
- **Com split by bus.** The receive and transmit main functions exist once per bus; one pair runs
  in a 10 ms task on core 2, one in `NeoTask_C5_Q1_5ms` on core 5, and the FlexRay pair in two FlexRay
  job tasks on core 2 — the disjoint-data pattern.
- **Per-core init.** In `NeoConf/NeoESM/EcuM/EcuM_Common_EcucValues.arxml`, 75 of the 194
  `EcuMDriverInitItem`s carry a core reference (20 core 0, 31 core 1, 6 each on cores 2–5); the
  watchdog driver, for example, has one init item per core instance.
- **BSW partition flag.** Only one of the 12 partitions sets
  `EcucPartitionBswModuleExecution`, yet BSW main functions run on all six cores (to verify how
  the tools use the flag).
- **Locks without OS spinlocks.** The RTE values in `NeoConf/__CONFIG` give 6 exclusive areas
  `NEO_RESOURCE` and 2 `NONE`, none `NEO_SPINLOCK`. Of 74 integrator headers `*_Cfg_SchM.h` under
  `NeoConf`, 38 map `SchM_Enter_<Module>` to the common lock of `NeoBswLib/neo_BswSrv` (8 of them also
  use core-local interrupt suspension), 10 to per-object non-nesting locks and 6 only to
  core-local interrupt suspension; the other 20 call none of these library functions. The
  library's `neo_BswSrv_Lock.c` describes itself as a spinlock implementation for up to eight
  cores.
- **No `_LOCAL` keywords.** None of the 269 memory-mapping headers in
  `_neogen/neobuild/filegroup/includes/armemmap` uses the suffix. 43 of them offer sections named after
  the safety OS-Applications (`BSW_NEOAPP_0_C_1_…`): 25 safety-hardware modules
  (`neof_SftyHw_…`), 8 libraries such as `Crc` and `E2E`, and 10 others such as EcuM and the
  RTE. `neo_Mpu_MemMap.h` has one code section per core.

Deeper: [OS-Applications per core](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md),
[Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md),
[Runtime and stack measurement](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md).

#### 3. Worked Example
An application on core 5 asks a memory service whose flash driver is type I and lives on core 1
(illustrative). The satellite on core 5 takes the call and returns "pending"; `SchM_Send` copies
the request through the IOC; the master's 10 ms main function finds it on its next run — up to
10 ms later; the driver writes; the result goes back through the IOC; the satellite's own main
function reports it. Worst case before the flash even starts: about one master period plus one
small copy; the answer then adds the copy back and up to one period of the satellite's main
function. Mapping the application to core 1 would remove the copies but not the period —
which is why the guide asks to place users next to the hardware they use (2.1.2).

#### 4. Elsewhere

| Need | AUTOSAR Classic BSW | Linux kernel | Zephyr / FreeRTOS SMP |
|---|---|---|---|
| Per-core state | core-dependent branching, master/satellite | per-CPU variables | per-CPU data in the kernel (to verify for FreeRTOS) |
| Cross-core lock | protected spinlock via SchM | `spin_lock`, RCU for readers | `k_spinlock`; critical sections take a lock in FreeRTOS SMP (to verify) |
| Cross-core request | `SchM_Send` over the IOC | work queued to a CPU, inter-processor interrupts | message queues, work queues |
| Device ownership | MCAL type I–V, one owner core | one driver, any CPU, interrupt affinity | one driver, any core |

Linux and the RTOSes let any core run any driver and protect it with locks; AUTOSAR Classic
prefers to fix ownership at configuration time and route requests, which costs latency but makes
the worst case analysable.

**Related**
- [01 Timing extensions](01_timing_extensions.md) · [02 OS applications and partitions](02_os_applications_and_partitions.md)
- [Memory mapping](../../05_BSW-General/01_learning/04_memory_mapping.md) ·
  [Main functions and init](../../05_BSW-General/01_learning/05_main_functions_and_init.md) ·
  topic [Mode management](../../07_Mode-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
