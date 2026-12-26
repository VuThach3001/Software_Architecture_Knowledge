---
id: ecu-startup-and-shutdown-n-12-trap-logging
title: Trap logging
kind: flow
packages: [NeoBswLib, Mem, NeoOs, NeoESM]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.7.2" }
    - { release: R19-11, document: SWS_OS, section: "7.7.4, 7.8" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler, neo_TrapLog_Update_RamMirror_Ini, neo_TrapLog_Proc] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset", symbols: [neo_Reset_Callback_Cfg] }
status: reviewed
---

# Cornell Notes

## Topic: Trap logging

### Cue Column
- What is a trap, and why log it before resetting?
- Which RAM can hold a log across the reset, and why only that RAM?
- What does `neo_TrapLog_Handler` save, and which question does each part answer?
- If a second trap follows the first, which one is worth more?
- How does the log get from RAM into non-volatile memory?
- How do you turn a stored return address into a function name?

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
write later in a normal task.

AUTOSAR covers only part of this. When the OS runs, it turns an instruction exception into
a call of the protection hook, with the error `E_OS_PROTECTION_EXCEPTION` (SWS_OS 7.7.4).
The hook chooses the reaction, from ending the faulty task to shutting down the OS (7.8).
Before the OS runs, the behaviour is not defined (7.8). The EcuM may track time and cause of
previous resets (SWS_ECUStateManager 7.7.2). Trap logging itself is platform-specific.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant CPU as Core with trap
  participant RR as neo_Reset exception handling
  participant TL as neo_TrapLog_Handler
  participant PR as Power-on-cleared RAM
  participant INI as DriverInitOne
  participant MR as RAM mirror (saved zone)
  participant T50 as Cyclic task
  participant NV as NvM
  CPU->>RR: exception vector
  RR->>TL: log callback
  TL->>PR: registers, call stack, time
  TL->>RR: return
  RR->>CPU: trap reset (boot chain runs again)
  INI->>INI: NvM_ReadAll, Dcm_Init
  INI->>MR: neo_TrapLog_Update_RamMirror_Ini
  PR-->>MR: shift ring buffer, newest trap at index 0
  T50->>NV: neo_TrapLog_Proc writes the blocks step by step
  T50->>PR: release the temporary log
```
*Read top to bottom: the trap is logged in the exception context, survives the trap reset in power-on-cleared RAM, is copied into the RAM mirror during the next start and reaches NvM from a cyclic task.*

##### Who calls the logger
The reset module owns the exception vectors. Its exception handling structure in
`_neoout/neo_Reset_Cfg.c` names `neo_TrapLog_Handler` as the log callback, so every trap
first enters `neo_Reset`, which saves a few registers itself, then calls the trap
logger, then performs the trap reset with one of the trap reset ids (note 05). After the
reset the whole chain of notes 01 to 03 runs again.

##### What `neo_TrapLog_Handler` saves
The handler (`NeoBswLib/neo_TrapLog/neo_TrapLog_<Device>.c`) collects what a developer needs
later. Each part answers one question:

| Part of the log | Question |
|---|---|
| Exception type and core id | What happened, and where? |
| Fault status and address registers | Which access was wrong? |
| Stack pointer and link register | Where was the core at that moment? |
| Context and call stack | How did it get there? |
| System time and component ids | When, and with which software and data? |
| Additional values that a project can configure | What was the state of my function? |

The order inside such a handler follows a general rule: the most important and safest data
first. A trap handler works in a damaged system. If it fails halfway, the part that is
already in RAM is still useful.

The log lands in temporary variables of the `VAR_POWER_ON_CLEARED` kind
(`_neoout/neo_TrapLog_Cfg.c`), which the code calls "PORST RAM". That RAM class is cleared
only by a power-on or a simulated power-on (note 04), so a trap reset keeps it.

##### First or last trap?
Several traps can follow each other, or two cores can trap at almost the same time. A log
with limited space must choose:

- Keep the **first** trap: it is often the root cause, and later ones are consequences.
- Keep the **last** trap: it shows the most recent state, but may hide the cause.
- Keep **several**: needs more memory and a rule for the order.

For the traps of several starts this package uses the third way, a ring buffer (see
below).

##### From RAM to NvM
- In `EcuM_AL_DriverInitOne`, after `NvM_ReadAll` and `Dcm_Init`,
  `neo_TrapLog_Update_RamMirror_Ini` treats the NvM data as a **ring buffer of trap
  instances**. Their number is a configuration value (`NEO_TRAPLOG_INSTANCE_NB`); with an invented value of 3,
  the fourth trap overwrites the oldest entry. If a new trap is waiting, it shifts older
  entries by one and copies the new trap from the temporary variables to index 0 of the
  RAM mirror. The mirror arrays are `VAR_SAVED_ZONE` (the TrapRst class).
- `neo_TrapLog_Proc` in a cyclic task looks for a new entry in the mirror and writes
  it to NvM. The log is larger than one block, so the function asks for one block per call.
- When the log is stored, the temporary log is released.

Why so slowly? The write is not urgent any more, because the mirror already holds the
data. Small steps keep the task short and leave room in the NvM queue for other blocks.
The remaining risk is a loss of supply before the last block is written. How the package
handles failed writes and damaged entries is left out here on purpose.

#### 3. Worked Example
A null pointer is dereferenced in a cyclic task. The data abort enters
`neo_Reset`, `neo_TrapLog_Handler` writes the log, and the trap reset follows. RAM init
after a trap keeps the PoRst class that holds the log. In the next `DriverInitOne` the
mirror is updated, and the cyclic task then writes it to NvM.

A developer has read the log and wants function names. **The addresses are invented.** The
map file of the same build says:

| Function | Start address | Size |
|---|---|---|
| `Heater_Read` | `0x00402000` | `0x180` |
| `Heater_Check` | `0x00402180` | `0x090` |
| `Heater_Step10ms` | `0x00402210` | `0x100` |

The log holds the program counter `0x004021C4` and one return address `0x00402254`.

1. `0x004021C4` lies between `0x00402180` and `0x0040220F`. So the fault happened in
   `Heater_Check`, `0x44` = 68 bytes behind its start.
2. `0x00402254` lies in `Heater_Step10ms`, `0x44` bytes behind its start as well. This function
   called `Heater_Check`.
3. The fault address register contains `0x00000008`. This is no valid variable, but it is
   typical for a null pointer: the code read a structure member with offset 8.

The map file must come from exactly this build. After one more line of code in
`Heater_Read` all later functions move, and the same address points to a wrong place. This
is why an id of the software belongs in the log.

#### 4. Elsewhere

| Platform | Capture | Survives reset in | Persisted by |
|---|---|---|---|
| Reference package | `neo_Reset` → `neo_TrapLog_Handler` | Power-on-cleared RAM, then a saved-zone mirror | Ring buffer in NvM, written from a cyclic task |
| Cortex-M (typical) | HardFault handler stacks registers | `.noinit` RAM | Flash write after reboot |
| Zephyr | `k_sys_fatal_error_handler`, coredump | Retained memory | Coredump backend (flash, UART) |
| Linux | Kernel oops/panic | pstore / ramoops | pstore filesystem |

**Related**
- [04 RAM initialisation](04_ram_initialisation.md), [05 Reset reasons](05_reset_reasons.md), [11 Shutdown and after-run](11_shutdown_and_after_run.md)
- [Watchdog stack (general)](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- Package pages: [Infrastructure atlas (NeoBswLib)](../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
