---
id: ecu-startup-and-shutdown-n-05-reset-reasons
title: Reset reasons
kind: concept
packages: [NeoBswLib, NeoBootCtrl, NeoESM, NeoSysB]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.2, 7.6.6, 7.7.2, 8.6.2.5" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset", symbols: [neo_ResetRequest, neo_Reset_GetResetReason, neo_Reset_GetResetClassification, neo_Reset_GetResetCounter] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset/neo_Reset_LoopHndl.c", symbols: [Reset_CheckForLoop] }
status: reviewed
---

# Cornell Notes

## Topic: Reset reasons

### Cue Column
- Into which five groups are reset ids split, and where does each group's list come from?
- How does a software reset carry its reason across the reset?
- What is a reset class, and who reads it?
- What is a reset loop, how is it detected, and what is the reaction?
- How does the reset reason reach the ECU State Manager?
- Why does a software reset store its id together with a complement?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  H["Hardware status flags"] --> E["Evaluate at start-up"]
  S["Software id saved before reset"] --> E
  T["Trap information"] --> E
  E --> R["Reset reason"]
  R --> U1["RAM init, wakeup, diagnostics"]
  R --> U2["Loop detection"]
  classDef lib fill:#d9f2d9
  class H,S,T,E,R,U1,U2 lib
```
*Three sources of truth are merged once at start-up into one reset reason that several users read.*

After every start the software must answer "why did we reset?". Hardware gives part of
the answer in status registers (power-on, external pin, watchdog, clock loss, a lockstep
or bus error). Software resets add their own reason: the code that requests the reset
writes an id to RAM that survives the reset, then triggers it. Traps are a third source.

AUTOSAR uses the reset reason mainly for wakeup handling: in the StartPreOS sequence the
EcuM reads `Mcu_GetResetReason` and maps it through the configured wakeup sources
(SWS_ECUStateManager 7.3.2, 7.6.6). It offers configurable **reset modes** as shutdown
targets, because a reset can be done by the MCU, the watchdog manager or an I/O pin, and
it can track time and cause of previous resets (7.7.2). A callout
`EcuM_LoopDetection` is called on every start-up when loop detection is enabled
(8.6.2.5) — but what counts as a loop is left to the integrator. The general topic is
`02_Software/19_AUTOSAR/07_Mode-Management`.

#### 2. In the Reference Package

```mermaid
flowchart LR
  subgraph Src["Sources of reset ids"]
    HW["Hardware flags"]
    SB["Boot stage resets"]
    TR["Traps"]
    SR["Soft resets of the application"]
    AR["Software resets of the application"]
  end
  BCJ["NeoBootCtrl JSON lists"] --> HW & SB & TR
  Src --> RR["neo_Reset_Init: evaluate flags and saved environment"]
  RR --> RI["Reset id, class, counter, history"]
  RI --> LD{"Loop condition met?"}
  LD -->|"no"| GO["Start the application"]
  LD -->|"yes"| CB["Stay in the bootloader"]
  RI --> RAM["RAM init type (note 04)"]
  RI --> EC["EcuM wakeup source from reset reason"]
```
*Five id groups feed one evaluation at start-up; its result drives RAM init, EcuM and the loop check.*

##### One numbering, five groups
`neo_Reset` (`NeoBswLib/neo_Reset`) owns all reset ids. Each id carries its group in the
upper digits of a 16-bit value:

| Group | Id offset | Entries | Source of the list |
|---|---|---|---|
| Hardware resets | `0x0000` | 53 | Boot control JSON for the device |
| Boot-stage resets ("SB") | `0x1000` | 34 | Boot control JSON plus common list |
| Traps | `0x3000` | 7 | Boot control JSON |
| Application soft resets | `0x5000` | 6 | Project configuration |
| Application software resets | `0x6000` | 141 | Project configuration |

The boot-stage group shows what can go wrong *before* the application: reprogramming
resets, an illegal path in programming, exit of the plant software, a trap inside the
boot stage, PLL loss of lock before safety monitoring is active, and the reset after a
diagnostic "ECU reset" service. The trap group has entries for data abort, prefetch
(program fetch) abort, undefined instruction, supervisor call, NMI, a user-mode trap
and an unknown trap (note 12). Application ids include `NEO_MAIN_OS_RETURN_E` (the OS
returned to `neo_Main_Core<n>`) and resets that system control requests (note 10).

##### Asking for a reset
Code calls `neo_ResetRequest(id, userValue)`, or the adapter
`neo_Reset_Request(group, id, userValue)` from `NeoBswLib/neo_BswLibAdapt/reset.h`; the 32-bit
user value is stored with the id for later analysis. Before resetting, `neo_Reset` saves an **environment** in RAM
that survives the reset: the id, its bitwise **complement** and the user value. At the
next start `neo_Reset_Init` reads the hardware flags in a fixed order — power-on first,
then destructive, then functional events — and, for a software reset, checks that id
and complement match. A mismatch means the RAM was corrupt or the reset came
unexpectedly; it is then handled like a trap (note 04).

##### Classes and per-id configuration
Each id has a 16-bit configuration word in its group's table (`_neoout/neo_Reset_Cfg.c`).
It packs a **loop condition** index (bits 0–4), a **reset class** 0, 1 or 2 (bits 5–6),
history-buffer visibility (bit 7) and a destructive flag (bit 8)
(`NeoBswLib/neo_Reset/neo_Reset_DefinesPrv.h`; the report prints the same four fields per id). In this build 180 entries are class 0, 35 class 1 and
26 class 2; all boot-stage entries are class 1. Applications read the class through
`neo_Reset_GetResetClassification()`; what each class means for the reaction is
project policy (to verify).

Other services: `neo_Reset_GetResetReason()` (current id), `neo_Reset_GetResetCounter()`,
`neo_Reset_SoftResetDetected()`, `neo_Reset_isSystemRecoveryRst()`, and a reset
monitor started in the init list (`neo_Reset_Monitor_Ini`) and stopped at shutdown.

##### Reset loops
A software fault that hits early in every start would reset the ECU forever, and a
looping ECU cannot be reprogrammed. `Reset_CheckForLoop` (`neo_Reset_LoopHndl.c`) keeps
a history buffer of recent reset ids with the time between them. It counts equal and
different ids against a **loop condition**: a minimum cycle time and a maximum number of
software resets within it. The table in this build has five conditions, for example
"8 resets within 6,000,000 µs" (the default) and "3 within 2,000,000 µs" (special), that is
6 s and 2 s (`_neoout/neo_Reset_Report.txt`). A per-id special condition is checked first,
then the default.

> [!WARNING]
> When a loop is detected, the reset configuration is switched to the boot-stage table
> and the software **stays in the customer bootloader**, so the ECU can still be
> reprogrammed. The comment in the loop handler explains why the switch matters: after
> reprogramming, the old application's callbacks no longer exist and calling them would trap.

##### Hand-over to EcuM
After `EcuM_AL_DriverInitOne`, the EcuM gets the MCU reset reason and, if it maps to a
configured wakeup source, records it (`EcuM_Prv_SetDefinedMcuWakeupSource`). With no
sleep modes configured in this project (`ECUM_CFG_NUM_SLEEP_MODES` is 0), the EcuM part
is small; the reference package's own reset logic lives in `neo_Reset`, not in
`EcuM_LoopDetection`. The EcuM still has 4 reset modes and 4 shutdown causes configured.

#### 3. Worked Example
Terminal 15 comes back during after-run. This project sets the system-control option
`…AFTERRUN_SOFTWARERESET_ON_T15`, so leaving POSTDRIVE with T15 on restarts the ECU
(`NeoSysB/neo_SyC_States/neo_SyC_States.c`, the leave-POSTDRIVE hook):
1. System control calls `neo_SyC_PrepareEcuReset()`, which enters the EEPROM adapter's
   exclusive area so that no EEPROM RAM write is in progress, then
   `neo_Reset_Request(NEO_SYC, NEO_SYC_RESET_T15, 42)`.
2. `neo_Reset` stores id `0x6000`, its complement and 42, then resets.
3. On restart the flags say "software reset"; id and complement match. The id is not
   destructive, so the RAM-init type is "software reset" and TrapRst and PoRst RAM survive.
4. The id goes into the history; its loop condition is `NEO_RESET_NO_LOOPCOND` and its
   class is 0 (`_neoout/neo_Reset_Report.txt`).
5. Later, diagnostics read the reason and the user value.

#### 4. Elsewhere

| Platform | Reset reason | Loop protection |
|---|---|---|
| AUTOSAR (standard) | `Mcu_GetResetReason`, mapped to wakeup sources | `EcuM_LoopDetection` callout, integrator-defined |
| Typical MCU SDK | Read and clear the reset status register in startup code | Usually none, or a no-init counter |
| Reference package | Five id groups, complement-checked environment, classes, history | Time-window loop conditions; stay in bootloader |
| Linux | `last_reset` from firmware, pstore for crash logs | Boot counters in the bootloader (bootcount) |

**Related**
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)
- [02 Boot control blocks](02_boot_control_blocks.md), [04 RAM initialisation](04_ram_initialisation.md), [12 Trap logging](12_trap_logging.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
