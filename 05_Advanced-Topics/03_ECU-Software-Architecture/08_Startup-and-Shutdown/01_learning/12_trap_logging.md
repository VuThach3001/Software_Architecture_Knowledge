---
id: ecu-startup-and-shutdown-n-12-trap-logging
title: Trap logging
kind: flow
packages: [NeoBswLib, Mem, NeoOs, NeoESM, NeoSftyHw]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.7.2" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler, neo_TrapLog_Update_RamMirror_Ini, neo_TrapLog_Proc, neo_TrapLog_Write_NvM, neo_TrapLog_ClrLog] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset", symbols: [neo_Reset_Callback_Cfg] }
status: reviewed
---

# Cornell Notes

## Topic: Trap logging

### Cue Column
- What is a trap, and why log it before resetting?
- Which RAM can hold a log across the reset, and why only that RAM?
- What does `neo_TrapLog_Handler` save, and in which order?
- What happens when two cores trap at the same time, or a second trap follows?
- How does the log get from RAM into non-volatile memory?
- Why is the risky part of the logging done last?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["Fault: bad address, illegal instruction"] --> X["Exception vector"]
  X --> L["Log: registers, stack, time"]
  L --> RS["Reset"]
  RS --> M["Start-up: copy log to a mirror"]
  M --> N["Later: write to non-volatile memory"]
  classDef os fill:#e0e0e0
  classDef lib fill:#d9f2d9
  classDef svc fill:#e6d9ff
  class F,X os
  class L,RS,M lib
  class N svc
```
*A crash log needs three hand-overs: exception to RAM, RAM across the reset, RAM to NvM once the system is up again.*

A **trap** (exception, fault) is the CPU's reaction to something it cannot execute: a
data or prefetch abort from a bad address or a protection violation, an undefined
instruction, a supervisor call, an NMI. In an ECU the safe reaction is nearly always a
**reset**, but a reset alone destroys the evidence. So the trap handler first saves the
CPU state into RAM that the start-up code will **not** clear after this kind of reset,
and the next start moves it into non-volatile memory where workshop or developer tools
can read it.

The pattern has three rules: log quickly with minimal dependencies (no OS services, no
drivers), keep the log in RAM that survives the reset (note 04), and do the slow NvM
write later in a normal task. AUTOSAR covers only part of this: the EcuM may track time
and cause of previous resets (SWS_ECUStateManager 7.7.2); trap logging itself is
platform-specific.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant CPU as Core with trap
  participant RR as neo_Reset exception handling
  participant TL as neo_TrapLog_Handler
  participant PR as Power-on-cleared RAM
  participant INI as DriverInitOne
  participant MR as RAM mirror (saved zone)
  participant T50 as NeoTask_C0_Q1_50ms
  participant NV as NvM
  CPU->>RR: exception vector
  RR->>TL: log callback
  TL->>PR: registers, context, call stack, time
  TL->>RR: return
  RR->>CPU: trap reset (boot chain runs again)
  INI->>INI: NvM_ReadAll, Dcm_Init
  INI->>MR: neo_TrapLog_Update_RamMirror_Ini
  PR-->>MR: shift ring buffer, newest trap at index 0
  T50->>NV: neo_TrapLog_Proc writes 24 blocks step by step
  T50->>PR: clear power-on-cleared log when all written
```
*Read top to bottom: the trap is logged in the exception context, survives the trap reset in power-on-cleared RAM, is copied into the RAM mirror during the next start and reaches NvM from a 50 ms task.*

##### Who calls the logger
The reset module owns the exception vectors. Its exception handling structure in
`_neoout/neo_Reset_Cfg.c` names `neo_TrapLog_Handler` as the log callback, so every trap
first enters `neo_Reset`, which saves a few registers itself, then calls the trap
logger, then performs the trap reset with one of the 7 trap reset ids (note 05). After
the reset "the boot block is executed", in the words of the handler's description: the
whole chain of notes 01 to 03 runs again.

##### What `neo_TrapLog_Handler` saves
In order (`NeoBswLib/neo_TrapLog/neo_TrapLog_<Device>.c`):
1. If an over-the-air update is in progress, check first whether the exception belongs
   to it.
2. Take the logger semaphore and set this core's "active" bit.
3. If no earlier trap is waiting for NvM (the NvM flag says "no core"), set the flag and
   write the full log:
   - **main core registers**: exception type and core id, fault status and address
     registers (also of the hypervisor level), stack pointer and link register of several
     processor modes, plus interconnect and firewall error registers;
   - system time and component ids;
   - **context** of the last function and the **call stack** (depth 4);
   - a configured callback;
   - the **dynamic additional info**: addresses set by calibration whose current values
     are copied into the log, then the calibration page.
4. Otherwise log only this core's context and call stack into per-core variables.
5. Clear the active bit and wait, for a bounded number of loops, for traps being logged
   on other cores.

The log lands in temporary variables of the `VAR_POWER_ON_CLEARED` kind
(`_neoout/neo_TrapLog_Cfg.c`), which the code calls "PORST RAM". That RAM class is cleared
only by a power-on or a simulated power-on (note 04), so a trap reset keeps it.

> [!TIP]
> Own reading: the calibrated addresses are read last, after everything important is
> saved; a calibrated address that is invalid could itself cause a fault.

##### First trap wins
If a trap is already registered and not yet written to NvM, the handler does **not**
overwrite the main log: the first trap is the root cause, later ones are often
consequences.

##### From RAM to NvM
- In `EcuM_AL_DriverInitOne`, after `NvM_ReadAll` and `Dcm_Init`,
  `neo_TrapLog_Update_RamMirror_Ini` treats the NvM data as a **ring buffer of 4 trap
  instances** (`NEO_TRAPLOG_INSTANCE_NB`). If a new trap is waiting, it shifts older
  entries by one and copies the new trap from the temporary variables to index 0 of the
  RAM mirror. The mirror arrays are `VAR_SAVED_ZONE` (the TrapRst class).
- `neo_TrapLog_Proc` in `NeoTask_C0_Q1_50ms` first checks the NvM flag against its
  complement (a mismatch requests the reset `NEO_TRAPLOG_COMPCHK`). If a trap is waiting
  and no handler is active, it calls `neo_TrapLog_Write_NvM`. That function writes the
  mirror into 24 NvM blocks, one block per call and only when that block is not still
  pending. After more than 3 failed write requests it moves on to the next block; no
  error is reported.
- When all blocks are written, the NvM flag goes back to "no core",
  `neo_TrapLog_ClrLog_PORST_RAM` clears the temporary log, and the next trap can be logged.
- The calibration value `neo_TrapLog_ResetLog_C` clears the whole log once
  (`neo_TrapLog_ClrLog`) when set to "reset"; setting it back to "no reset" re-arms it.
- Other services: `…_st_invalidateLog` and a handler for the fault collection unit.

#### 3. Worked Example
A null pointer is dereferenced on core 2 in a 10 ms task: the data abort enters
`neo_Reset`, `neo_TrapLog_Handler` logs core 2's registers, the faulting function's
context and 4 call-stack entries, and the trap reset follows. RAM init after a trap
clears the SwReset and TrapRst classes but keeps the PoRst class that holds the log. In the next
`DriverInitOne`, the mirror is updated; within the first seconds of the next drive the
50 ms task writes the log to NvM. A developer reads the 24 blocks with a diagnostic or
calibration tool and resolves the stored return addresses against the map file.

#### 4. Elsewhere

| Platform | Capture | Survives reset in | Persisted by |
|---|---|---|---|
| Reference package | `neo_Reset` → `neo_TrapLog_Handler` | Power-on-cleared RAM, then a saved-zone mirror | Ring buffer, 24 NvM blocks, 50 ms task |
| Cortex-M (typical) | HardFault handler stacks registers | `.noinit` RAM | Flash write after reboot |
| Zephyr | `k_sys_fatal_error_handler`, coredump | Retained memory | Coredump backend (flash, UART) |
| Linux | Kernel oops/panic | pstore / ramoops | pstore filesystem |

**Related**
- [04 RAM initialisation](04_ram_initialisation.md), [05 Reset reasons](05_reset_reasons.md), [11 Shutdown and after-run](11_shutdown_and_after_run.md)
- [Watchdog stack (general)](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- Package pages: [Infrastructure atlas (NeoBswLib)](../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
