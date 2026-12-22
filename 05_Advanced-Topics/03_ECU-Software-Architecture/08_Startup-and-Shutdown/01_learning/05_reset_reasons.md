---
id: ecu-startup-and-shutdown-n-05-reset-reasons
title: Reset reasons
kind: concept
packages: [NeoBswLib, NeoBootCtrl, NeoESM, NeoSysB]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.2, 7.6.6, 7.7.2, 8.6.2.5" }
    - { release: R19-11, document: SWS_MCUDriver, section: "8.2.4" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset", symbols: [neo_ResetRequest, neo_Reset_GetResetReason, neo_Reset_GetResetClassification, neo_Reset_GetResetCounter] }
status: reviewed
---

# Cornell Notes

## Topic: Reset reasons

### Cue Column
- Into which five groups are reset ids split, and where does each group's list come from?
- How does a software reset carry its reason across the reset?
- What is a reset class, and who reads it?
- What is a reset loop, and how can software recognise one?
- How does the reset reason reach the ECU State Manager?
- Why should a reason that is kept in RAM be stored in a form that can be checked?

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
(8.6.2.5) — but what counts as a loop is left to the integrator. The driver's own list of
reasons is short: power-on, watchdog, software, undefined, plus values that a device may
add (SWS_MCUDriver 8.2.4). The general topic is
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
  LD -->|"yes"| CB["Reaction chosen by the project"]
  RI --> RAM["RAM init type (note 04)"]
  RI --> EC["EcuM wakeup source from reset reason"]
```
*Five id groups feed one evaluation at start-up; its result drives RAM init, EcuM and the loop check.*

##### One numbering, five groups
`neo_Reset` (`NeoBswLib/neo_Reset`) owns all reset ids. Each id is a 16-bit value, and its
upper digits name the group:

| Group | Source of the list |
|---|---|
| Hardware resets | Boot control JSON for the device |
| Boot-stage resets ("SB") | Boot control JSON plus common list |
| Traps | Boot control JSON |
| Application soft resets | Project configuration |
| Application software resets | Project configuration |

One numbering for all has a practical benefit. A tester reads a single number and knows at
once which part of the system to ask. A reset raised in the boot stage, before the
application existed, is reported with the same service as a reset that the application
requested itself. The trap group has entries for the exception types of the core, such as
a data abort or an undefined instruction (note 12).

##### Asking for a reset
Code calls `neo_ResetRequest(id, userValue)`, or the adapter
`neo_Reset_Request(group, id, userValue)` from `NeoBswLib/neo_BswLibAdapt/reset.h`; the 32-bit
user value is stored with the id for later analysis. Before resetting, `neo_Reset` saves this
**environment** in RAM that survives the reset. At the next start `neo_Reset_Init` reads the
hardware flags and combines them with the saved environment.

Any such design must solve one problem. RAM is not a safe messenger: after a power-on it
holds random data, and a write can be interrupted. So a stored reason needs redundancy. A
common method is to store the value twice, the second time with all bits inverted
(section 3). What happens when a stored reason cannot be trusted is decided by the project
and left out here on purpose.

##### Classes and per-id configuration
Each id has a small configuration record in its group's table (`_neoout/neo_Reset_Cfg.c`):
a reset **class**, the link to a loop condition, and settings for the history. Applications
read the class through `neo_Reset_GetResetClassification()`. A class lets the application
react to a group of resets without knowing every single id. What each class means for the
reaction is project policy.

Other services are `neo_Reset_GetResetReason()` (current id), `neo_Reset_GetResetCounter()`
and `neo_Reset_SoftResetDetected()`.

##### Reset loops
A software fault that hits early in every start would reset the ECU forever. Such an ECU
is of no use to the driver, and a workshop may not even be able to reprogram it. To
recognise the situation, software needs a memory of earlier starts: a history of recent
reset ids and the time between them. `neo_Reset` keeps such a history and compares it with
configurable **loop conditions** of the form "so many resets within so much time".

Two limits pull in opposite directions. A strict limit reacts quickly but may also hit a
driver who turns the key several times. A generous limit avoids that and lets a real loop
run longer. Common reactions in the industry are to wait before the next start, to start
with fewer functions, or to stay in a small program that can receive new software.

##### Hand-over to EcuM
After `EcuM_AL_DriverInitOne`, the EcuM gets the MCU reset reason and, if it maps to a
configured wakeup source, records it (`EcuM_Prv_SetDefinedMcuWakeupSource`). With no
sleep modes configured in this project (`ECUM_CFG_NUM_SLEEP_MODES` is 0), the EcuM part
is small; the reference package's own reset logic lives in `neo_Reset`, not in
`EcuM_LoopDetection`. The EcuM still has 4 reset modes and 4 shutdown causes configured.

#### 3. Worked Example
**All ids, times and limits are invented.**

*Part 1: is the stored reason valid?* Software requests a reset with id `0x1234`. It stores
the id and its complement `0xEDCB`. At the next start the code combines both with
exclusive-or:

| Stored id | Stored complement | id XOR complement | Result |
|---|---|---|---|
| `0x1234` | `0xEDCB` | `0xFFFF` | valid |
| `0x1235` (one bit changed) | `0xEDCB` | `0xFFFE` | not valid |
| `0x0000` (RAM was cleared) | `0x0000` | `0x0000` | not valid |

The last row shows why the second copy is inverted. Two equal copies of a cleared RAM
would look like a valid id 0.

*Part 2: is it a loop?* The loop condition is "4 resets within 10 s". The history holds
these times:

| Reset | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Time in s | 0 | 7 | 12 | 14 | 16 |

- At reset 4 (14 s) the window reaches back to 4 s. It contains resets 2, 3 and 4. That is
  3 resets, so no loop yet.
- At reset 5 (16 s) the window reaches back to 6 s. It contains resets 2, 3, 4 and 5. That
  is 4 resets, so the condition is met.

Reset 1 does not count in either case, because it is too old. A plain counter without the
time could not make this difference.

#### 4. Elsewhere

| Platform | Reset reason | Loop protection |
|---|---|---|
| AUTOSAR (standard) | `Mcu_GetResetReason`, mapped to wakeup sources | `EcuM_LoopDetection` callout, integrator-defined |
| Typical MCU SDK | Read and clear the reset status register in startup code | Usually none, or a no-init counter |
| Reference package | Five id groups, saved environment, classes, history | Configurable loop conditions over a time window |
| Linux | `last_reset` from firmware, pstore for crash logs | Boot counters in the bootloader (bootcount) |

**Related**
- [AUTOSAR mode management (general)](../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md)
- [02 Boot control blocks](02_boot_control_blocks.md), [04 RAM initialisation](04_ram_initialisation.md), [12 Trap logging](12_trap_logging.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
