---
id: ecu-startup-and-shutdown-n-03-jump-table-and-per-core-entry
title: Jump table and per-core entry
kind: flow
packages: [NeoBswLib, NeoConf, NeoOs, NeoESM, NeoSftyHw]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.4" }
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.1, 7.9.1" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_Main/neo_Main_Cfg_<Device>.c", symbols: [neo_Main_JumpTable_cau32, neo_Main_Core0, neo_Main_Core1] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main", symbols: [neo_Main_SyncAllCores, NEO_MAIN_STACK_INIT, neo_Main_SwitchToEL1] }
status: reviewed
---

# Cornell Notes

## Topic: Jump table and per-core entry

### Cue Column
- What is in `neo_Main_JumpTable_cau32`, and who reads it?
- Which steps does every core run before `EcuM_Init`, and which only the master core?
- Why do the cores meet at three barriers before the OS starts?
- How does `neo_Main_SyncAllCores` work, and why does it use two variables?
- Why are the entry functions in their own code section and marked `noreturn`?
- What happens on a core whose `EcuM_Init` returns?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  BS["Boot stage knows one address"] --> JT["Jump table"]
  JT --> E0["Entry core 0 (master)"]
  JT --> E1["Entry core 1"]
  JT --> En["Entry core n"]
  E0 --> SC["StartCore for slaves"]
  E1 --> OS["StartOS on every core"]
  En --> OS
  SC --> OS
  classDef lib fill:#d9f2d9
  classDef os fill:#e0e0e0
  class BS,JT,E0,E1,En lib
  class SC,OS os
```
*One table, one entry per core; the master releases the slaves and every core ends in `StartOS`.*

On a multicore microcontroller each core needs its own first function: its own stack,
its own core-local RAM and its own core id. AUTOSAR OS expects master–slave start-up:
the master needs no software activation, every slave must be activated before it calls
`StartOS`, and if all cores run the same "main", they tell themselves apart by
`GetCoreID` (SWS_OS 7.9.4). Hardware that starts cores in parallel must emulate this
(`SWS_Os_00577`). The EcuM side matches: one master EcuM starts first, satellite EcuMs
run on the other cores (SWS_ECUStateManager 7.9.1), and all of them assume a stack and
initialised C data before `EcuM_Init` (7.3.1).

A **jump table** is the simple, robust link between a boot stage and such entry
functions: an array of code addresses at a known place, one per core. The boot stage
never needs to know symbol names, only where the table is.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant B as Boot chain
  participant C0 as Core 0 (master)
  participant Cn as Cores 1..5
  B->>C0: jump via table entry 0
  B->>Cn: jump via table entries 1..5
  C0->>C0: TCM clear, always-RAM init, stack init
  Cn->>Cn: TCM clear, always-RAM init, stack init
  C0->>C0: neo_Reset_Init, neo_Reset_Adapter
  C0-->>Cn: barrier 1 neo_Main_SyncAllCores
  C0->>C0: hypervisor MPU, firewall, switch to EL1
  Cn->>Cn: hypervisor MPU, switch to EL1
  C0-->>Cn: barrier 2 neo_MemLay_RamInitSync
  C0->>C0: RAM self-test, flash self-test
  C0->>C0: core MPU, vector table, timers
  Cn->>Cn: core MPU, vector table, timers
  C0->>C0: Os_StartCoreGate passes at once
  Cn->>Cn: Os_StartCoreGate: wait for release
  C0->>C0: EcuM_Init
  C0-->>Cn: StartCore for each core (inside EcuM_Init)
  Cn->>Cn: EcuM_Init
```
*Two dashed barriers make every core agree on reset information and RAM initialisation; the OS core gate is no barrier but a one-way release from the master.*

##### The jump table
`NeoConf/NeoBswLib/neo_Main/neo_Main_Cfg_<Device>.c` defines `neo_Main_JumpTable_cau32`: one 32-bit
address per available core, from `neo_Main_Core0` up to `neo_Main_Core5`, the size set
by the number of available cores (6 here, so 24 bytes). The memory layout publishes the
table in the application block's info table with tag `0xB` (note 01), and places it like
any other constant. The header `NeoBswLib/neo_Main/neo_Main.h` also declares
`neo_Main_EarlyCore<n>` and `neo_Main_AfterBootCore<n>` functions; this project's
configuration defines only the `neo_Main_Core<n>` entries (the others look like hooks for
other boot concepts, to verify).

The entry functions are compiled into their own code section (`.text.Main`, set with a
compiler section pragma), so the linker can place them deliberately. Cores 1 to 5 are
declared `noreturn` and 32-byte aligned.

##### What every core does
| # | Step | Why here |
|---|---|---|
| 1 | `neo_Main_DeactivateCorexySwt0`: clear the enable bit of the core-local software watchdog SWT0 | Early, before the long start-up work (the source gives no further reason) |
| 2 | Clear the core's TCM-A with a 64-bit memset | Boot control leaves it non-zero; avoids ECC errors in gaps |
| 3 | `neo_MemLay_RamInit_Allways_Core<n>` | RAM cleared or reloaded on every reset, before reset handling |
| 4 | `NEO_MAIN_STACK_INIT(n)` | Stacks for every processor mode (undefined, abort, IRQ, FIQ, supervisor, hypervisor) |
| 5 | Set the hypervisor-level vector table | Traps must be catchable from now on (note 12) |
| 6 | Barrier 1 | Wait until the master has initialised the reset information |
| 7 | Hypervisor-level MPU and its configuration check | Protection before leaving the privileged level |
| 8 | `neo_Main_SwitchToEL1` | Drop to the OS privilege level |
| 9 | `neo_MemLay_RamInit_Core<n>` then barrier 2 | RAM init by reset type (note 04) |
| 10 | `Os_CacheCoreID`, stack-trace init, core MPU, ECC init | `GetCoreID` works only after caching |
| 11 | `Os_InitializeVectorTable` | Vector base and interrupt controller per core |
| 12 | OS timer init on the core that owns the counter, runtime measurement init | Counters must tick when the OS starts |
| 13 | `Os_StartCoreGate` (defined as the OS function `Os_AwaitStartup`) | Core 0 passes at once; each other core waits here until the master starts it with `StartCore` |
| 14 | `EcuM_Init` | Then `StartOS` inside it; never returns |
| 15 | `neo_ResetRequest(NEO_MAIN_OS_RETURN_E, 0)` | Only reached if the OS returned |

##### What only the master core does
Core 0 adds the platform-wide work: early calibration-interface and error-management
set-up, a clear of a shared cluster RAM area, `neo_Reset_Init` and `neo_Reset_Adapter`
(the reset reason must exist before other cores read it), triggering a hardware logic
self-test, the firewall and its check, the RAM self-test result check and the flash
self-test (note 06), first inits of the calibration-support modules `neo_Etks` and `neo_Dme`,
the alarm timer init, a second hardware self-test trigger and an error-path check, and
the early RAM part of a calibration bypass module. Only two calls in the entry functions
go through the MPU context wrapper of `NeoSftyHw` (`…_neof_NeoSftyHw_MpuCntxtWrpr_Wrapped`), which
runs the call in the right protection context: `neo_Eec_CoreX_Init` on every core and
the bypass module's RAM init on core 0.

##### The OS core gate
`Os_StartCoreGate` is a macro for `Os_AwaitStartup` in the generated OS header
(`_neogen/neobuild/filegroup/includes/corepost/Os.h`); the OS source shown in
`_neogen/neobuild/filegroup/src_files/corepost/Os_StartCores.c` implements it. Core 0 returns at
once. Every other core spins until its start word is set to a magic value, which happens
when the master calls `StartCore` for it. The master does that in `EcuM_Init`
(`EcuM_Prv_StartSlaveCores`, note 07). This is the master–slave emulation that SWS_OS
7.9.4 asks for on hardware that starts all cores at once (`SWS_Os_00578`).

##### How a barrier works
`neo_Main_SyncAllCores` (in the private header for the core architecture) uses a 64-bit
word with one byte per core. Each core first sets the whole word to zero, then writes `1`
into its own byte, waits 16 no-ops to keep bus load low and reads the word again; it
writes its byte again whenever a later core's zeroing has wiped it, until the word equals
the mask of all active cores. A second word repeats the same handshake, so two barriers can be used back to
back without a fast core racing into the next one while a slow core still reads the
first. Memory barriers order the writes. Both words live in an "early RAM, cleared"
section so they are valid before the normal RAM init.

> [!WARNING]
> Every barrier needs *all* configured cores. A core that is enabled in the barrier mask
> but never started hangs the whole start-up: the same risk SWS_OS 7.9.4 notes for cores
> that are activated but never call `StartOS`.

#### 3. Worked Example
Core 3 after a power-on: the boot chain jumps through entry 3 to `neo_Main_Core3`. It
clears its TCM-A, runs its always-RAM init and stack init, then spins at barrier 1
until core 0 has finished `neo_Reset_Init`. It sets up its hypervisor MPU, drops to EL1,
initialises its RAM by reset type and waits at barrier 2 for all cores. After caching
its core id it sets up the core MPU, ECC and its vector table, then waits in the OS core
gate until core 0's `EcuM_Init` starts it with `StartCore`. It then calls `EcuM_Init`, where it runs its short part of the init list (note 07) and
finally `StartOS`.

#### 4. Elsewhere

| Platform | Per-core entry | Core release |
|---|---|---|
| AUTOSAR OS example (SWS_OS 7.9.4) | One `main` with `switch (GetCoreID())` | `StartCore` from the master |
| Typical multicore MCU SDK | Vendor startup file per core, then `main` | Master writes a core's boot address register |
| Reference package | `neo_Main_Core<n>` via jump table | All cores run up to `Os_StartCoreGate`; the master's `StartCore` (inside `EcuM_Init`) releases each one |
| SMP Linux | One kernel entry | Secondary CPUs started by firmware calls (e.g. PSCI) |

**Related**
- [Timing and multicore (general)](../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md)
- [Multicore and variants](../../14_Multicore-and-Variants/README.md), [OS and scheduling](../../09_OS-and-Scheduling/README.md)
- [01 Reset vector to boot control](01_reset_vector_to_boot_control.md), [04 RAM initialisation](04_ram_initialisation.md), [06 Early self-tests](06_early_self_tests.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
