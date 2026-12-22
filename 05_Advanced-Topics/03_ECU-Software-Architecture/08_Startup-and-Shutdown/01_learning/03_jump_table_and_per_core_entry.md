---
id: ecu-startup-and-shutdown-n-03-jump-table-and-per-core-entry
title: Jump table and per-core entry
kind: flow
packages: [NeoBswLib, NeoConf, NeoOs, NeoESM]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.7.4, 7.9.4" }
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
- Why do the cores meet at two barriers, and what is different about the OS core gate?
- How does `neo_Main_SyncAllCores` work, and why does it use two variables?
- Why are the entry functions in their own code section and marked `noreturn`?
- Why must the privilege level be set before the OS starts?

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
  C0->>C0: early RAM, stacks, exception vectors
  Cn->>Cn: early RAM, stacks, exception vectors
  C0->>C0: evaluate the reset information
  C0-->>Cn: barrier 1 neo_Main_SyncAllCores
  C0->>C0: OS privilege level, RAM by reset type
  Cn->>Cn: OS privilege level, RAM by reset type
  C0-->>Cn: barrier 2 neo_MemLay_RamInitSync
  C0->>C0: core id, vector table, timers
  Cn->>Cn: core id, vector table, timers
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
table in the info table of the application block (note 01), and places it like any other
constant. The header `NeoBswLib/neo_Main/neo_Main.h` also declares
`neo_Main_EarlyCore<n>` and `neo_Main_AfterBootCore<n>` functions; this project's
configuration defines only the `neo_Main_Core<n>` entries (the others look like hooks for
other boot concepts, to verify).

The entry functions are compiled into their own code section (`.text.Main`, set with a
compiler section pragma), so the linker can place them deliberately. Cores 1 to 5 are
declared `noreturn` and 32-byte aligned.

##### What every core does
The table groups the steps in their rough order. Self-tests and protection checks also
belong to this phase (note 06); which ones run at which step is left out here on purpose.

| Group | What happens | Why here |
|---|---|---|
| Early RAM | Core-local RAM and the RAM that is initialised on every reset: `neo_MemLay_RamInit_Allways_Core<n>` | Everything after this step needs usable RAM (note 04) |
| Stacks and vectors | `NEO_MAIN_STACK_INIT(n)` sets one stack for each processor mode, then the exception vectors are set | Each mode (IRQ, FIQ, abort, supervisor …) has its own stack pointer |
| Barrier 1 | Wait for the master | The master has evaluated the reset information |
| Privilege | `neo_Main_SwitchToEL1` | From here the core runs on the privilege level of the OS |
| RAM by reset type | `neo_MemLay_RamInit_Core<n>`, then barrier 2 | The reset type is known now (note 04) |
| Core identity | `Os_CacheCoreID` | `GetCoreID` works only after caching |
| Interrupts | `Os_InitializeVectorTable` | Vector base and interrupt controller of this core |
| Time | OS timer on the core that owns the counter, runtime measurement | Counters must tick when the OS starts |
| OS core gate | `Os_StartCoreGate` | Slaves wait here for the master's `StartCore` |
| EcuM | `EcuM_Init` | `StartOS` runs inside it, so it does not return in normal operation |

The privilege step has a general background. AUTOSAR asks the OS to run privileged and
non-trusted applications to run non-privileged, where the hardware supports it
(SWS_OS 7.7.4). So the level must be right before the OS takes over.

##### What only the master core does
Some work exists once per ECU, not once per core. Core 0 does it for all:

- **Reset information.** `neo_Reset_Init` and `neo_Reset_Adapter` run before barrier 1,
  because every core needs the result for its own RAM initialisation (note 05).
- **Shared RAM and shared units**, for example the alarm timer.
- **Calibration support**: the first init of `neo_Etks` and `neo_Dme`.

The rule behind it holds for any multicore start-up: each resource has one owner. If two
cores initialise the same unit, the second one destroys the work of the first.

##### The OS core gate
`Os_StartCoreGate` is a macro for `Os_AwaitStartup` in the generated OS header
(`_neogen/neobuild/filegroup/includes/corepost/Os.h`); the OS source shown in
`_neogen/neobuild/filegroup/src_files/corepost/Os_StartCores.c` implements it. Core 0 returns at
once. Every other core waits until the master has called `StartCore` for it. The master does
that in `EcuM_Init` (`EcuM_Prv_StartSlaveCores`, note 07). This is the master–slave
emulation that SWS_OS 7.9.4 asks for on hardware that starts all cores at once (`SWS_Os_00578`).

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
> Every barrier needs all its cores. SWS_OS 7.9.4 describes the same risk for `StartOS`: a
> core that is activated but never calls it may let the system hang.

#### 3. Worked Example
Follow core 3 and core 0 through a start. **All times are invented**, counted from the
jump into the entry functions.

| Step | Core 0 | Core 3 |
|---|---|---|
| Early RAM, stacks, vectors | 0 to 2 ms | 0 to 1 ms |
| Evaluate the reset information | 2 to 3 ms | – |
| Barrier 1 | reached at 3 ms | waits from 1 to 3 ms |
| RAM by reset type | 3 to 7 ms | 3 to 5 ms |
| Barrier 2 | reached at 7 ms | waits from 5 to 7 ms |
| Core id, vectors, timers | 7 to 9 ms | 7 to 8 ms |
| OS core gate | passes at 9 ms | waits from 8 ms |
| `EcuM_Init` | starts at 9 ms, calls `StartCore` at 10 ms | starts at 10 ms |

Core 3 works for 1 + 2 + 1 = 4 ms and waits for 2 + 2 + 2 = 6 ms. Making its code faster
changes nothing, it would only wait longer. To shorten the start, look for the core that
arrives last at each barrier: 1 ms less for the RAM of core 0 brings every core to
`EcuM_Init` 1 ms earlier. There, core 3 runs its short part of the init list (note 07) and
calls `StartOS`.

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
