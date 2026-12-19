---
id: ecu-startup-and-shutdown-n-12-trap-logging
title: Trap logging
kind: flow
packages: [BswLib, Mem, EbOs, ESM, SftyHw]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.7.2" }
  code:
    - { package: BswLib, path: "BswLib/rba_TrapLog", symbols: [rba_TrapLog_Handler, rba_TrapLog_Update_RamMirror_Ini, rba_TrapLog_Proc, rba_TrapLog_Write_NvM, rba_TrapLog_ClrLog] }
    - { package: BswLib, path: "BswLib/rba_Reset", symbols: [rba_Reset_Callback_Cfg] }
status: draft
---

# Cornell Notes

## Topic: Trap logging

### Cue Column
- What is a trap, and why log it before resetting?
- Which RAM can hold a log across the reset, and why only that RAM?
- What does `rba_TrapLog_Handler` save, and in which order?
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
  participant RR as rba_Reset exception handling
  participant TL as rba_TrapLog_Handler
  participant SZ as Saved-zone RAM
  participant INI as DriverInitOne
  participant T50 as OS_0Q1_50ms_Task
  participant NV as NvM
  CPU->>RR: exception vector
  RR->>TL: log callback
  TL->>SZ: registers, context, call stack, time
  TL->>RR: return
  RR->>CPU: trap reset (boot chain runs again)
  INI->>INI: NvM_ReadAll
  INI->>SZ: rba_TrapLog_Update_RamMirror_Ini
  SZ-->>INI: shift ring buffer, newest trap at index 0
  T50->>NV: rba_TrapLog_Proc writes 24 blocks step by step
  T50->>SZ: clear saved-zone log when all written
```
*Read top to bottom: the trap is logged in the exception context, survives a trap reset in saved-zone RAM, and reaches NvM from a 50 ms task on the next drive.*

##### Who calls the logger
The reset module owns the exception vectors. Its exception handling structure in
`_out/rba_Reset_Cfg.c` names `rba_TrapLog_Handler` as the log callback, so every trap
first enters `rba_Reset`, which saves a few registers itself, then calls the trap
logger, then performs the trap reset with one of the 7 trap reset ids (note 05). After
the reset "the boot block is executed", in the words of the handler's description: the
whole chain of notes 01 to 03 runs again.

##### What `rba_TrapLog_Handler` saves
In order (`BswLib/rba_TrapLog/rba_TrapLog_<Device>.c`):
1. If an over-the-air update is in progress, check first whether the exception belongs
   to it.
2. Take the logger semaphore, set this core's "active" bit and an NvM flag.
3. **Main core registers**: system registers, exception type from the processor mode,
   stack pointer and link register (also of the hypervisor level), plus extra
   registers: interconnect error and firewall error registers.
4. System time and component id.
5. **Context** of the last function and the **call stack** (depth 4).
6. A configured callback.
7. The **dynamic additional info**: addresses set by calibration whose current values
   are copied into the log.
8. Per-core registers for multicore logging, then clear the active bit and wait for
   traps being logged on other cores.

The data lands in "PORST RAM": sections of the saved-zone and power-on-cleared kinds
(`VAR_SAVED_ZONE`, `VAR_POWER_ON_CLEARED`) that a trap reset does not clear.

> [!TIP]
> Steps 7 and the last register reads are placed at the end on purpose: reading a
> calibrated, possibly invalid address can itself trap. Everything important is already
> saved by then.

##### First trap wins
If a trap is already registered in the saved-zone RAM, the handler does **not**
overwrite it: the first trap is the root cause, later ones are often consequences. A
calibration switch selects "log with reset" or "log without reset".

##### From RAM to NvM
- In `EcuM_AL_DriverInitOne`, right after `NvM_ReadAll`,
  `rba_TrapLog_Update_RamMirror_Ini` treats the NvM data as a **ring buffer of 4 trap
  instances** (`RBA_TRAPLOG_INSTANCE_NB`): it shifts older entries by one and copies the
  new trap from saved-zone RAM to index 0 of the RAM mirror.
- `rba_TrapLog_Proc` in `OS_0Q1_50ms_Task` calls `rba_TrapLog_Write_NvM`, which writes
  the mirror into 24 NvM blocks one step at a time, waiting for each block to finish.
  Up to 3 write errors are tolerated; then it reports a development error.
- When all blocks are written, the saved-zone log is cleared, ready for the next trap.
- Services: `rba_TrapLog_ClrLog`, `…_ClrLog_PORST_RAM`, `…_st_invalidateLog`, and a
  handler for the fault collection unit.

#### 3. Worked Example
A null pointer is dereferenced on core 2 in a 10 ms task: the data abort enters
`rba_Reset`, `rba_TrapLog_Handler` logs core 2's registers, the faulting function's
context and 4 call-stack entries, and the trap reset follows. RAM init after a trap
clears the SwReset and TrapRst classes but keeps the log's sections. In the next
`DriverInitOne`, the mirror is updated; within the first seconds of the next drive the
50 ms task writes the log to NvM. A developer reads the 24 blocks with a diagnostic or
calibration tool and resolves the stored return addresses against the map file.

#### 4. Elsewhere

| Platform | Capture | Survives reset in | Persisted by |
|---|---|---|---|
| Reference package | `rba_Reset` → `rba_TrapLog_Handler` | Saved-zone RAM | Ring buffer, 24 NvM blocks, 50 ms task |
| Cortex-M (typical) | HardFault handler stacks registers | `.noinit` RAM | Flash write after reboot |
| Zephyr | `k_sys_fatal_error_handler`, coredump | Retained memory | Coredump backend (flash, UART) |
| Linux | Kernel oops/panic | pstore / ramoops | pstore filesystem |

**Related**
- [04 RAM initialisation](04_ram_initialisation.md), [05 Reset reasons](05_reset_reasons.md), [11 Shutdown and after-run](11_shutdown_and_after_run.md)
- [Watchdog stack (general)](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- Package pages: [Infrastructure atlas (BswLib)](../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
