---
id: ecu-startup-and-shutdown-n-04-ram-initialisation
title: RAM initialisation
kind: concept
packages: [NeoBswLib, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.1" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.1" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_MemLay/neo_MemLay_RamInit.h", symbols: [neo_MemLay_RamInit_Allways_Core0, neo_MemLay_RamInit_Core0, neo_MemLay_RamInitSync] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset", symbols: [neo_Reset_RAMInitInfo, neo_Reset_ResetTypeForRamInit_te] }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay" }
status: reviewed
---

# Cornell Notes

## Topic: RAM initialisation

### Cue Column
- Who does the job of the C runtime's `.data` copy and `.bss` clear in the reference package?
- What are the four RAM init classes, and which resets clear or reload each?
- Which RAM survives a software reset, and which survives a trap?
- Why must the reset reason be known before most RAM is initialised?
- Why is the reset reason cleared only after all cores have finished?
- Where would you put a counter that must count resets until the next power-on?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  RS["Reset type"] --> D{"Which class?"}
  D -->|"cleared every reset"| A["Zero"]
  D -->|"initialised data"| B["Copy from flash"]
  D -->|"keep across this reset"| K["Leave as is"]
  classDef lib fill:#d9f2d9
  class RS,D,A,B,K lib
```
*RAM init is a per-class decision driven by the kind of reset, not one fixed copy-and-clear loop.*

Before C code can rely on its variables, start-up code must copy initial values of
initialised data from flash to RAM (`.data`) and clear zero-initialised data (`.bss`).
A desktop C runtime does this once, unconditionally. AUTOSAR only states the
precondition: when `EcuM_Init` runs, "C initialisation of variables" has been done
(SWS_ECUStateManager 7.3.1). How and when is left to the platform.

An ECU needs more than one kind of RAM, because not every reset should forget
everything. A watchdog reset after a software fault should keep the information *why*
it happened; a planned software reset should keep counters and learned values; a
power-on should start clean. The answer is **RAM init classes**: sections grouped by the
resets after which they are cleared or reloaded. The linker places each class in its
own range; start-up code decides per class, from the reset type, what to do. The
memory-mapping side (`START_SEC_VAR_<class>` sections) is the general topic
`02_Software/19_AUTOSAR/05_BSW-General` and `06_Compiler-and-Linker`.

AUTOSAR has names for such classes, called *initialization policies*
(SWS_MemoryMapping 7.2.1): `CLEARED` and `INIT` act after every reset,
`POWER_ON_CLEARED` and `POWER_ON_INIT` only after a power-on reset, and `NO_INIT` never.

#### 2. In the Reference Package

```mermaid
flowchart TD
  A["Every reset: clear EachReset, copy SwReset init values"] --> B["neo_Reset_RAMInitInfo"]
  B --> C{"Reset type"}
  C -->|"software reset"| S["clear SwReset only: TrapRst and PoRst kept"]
  C -->|"trap or destructive"| T["clear SwReset and TrapRst, copy TrapRst"]
  C -->|"power-on or hardware"| P["copy TrapRst and PoRst init values"]
  C -->|"power-on simulation"| Q["clear SwReset, TrapRst, PoRst; copy TrapRst, PoRst"]
  S --> Z["RamInitState of this core = 1"]
  T --> Z
  P --> Z
  Q --> Z
  Z --> Y["neo_MemLay_RamInitSync: wait for all cores, clear reset info"]
```
*One decision per core: the reset type picks which classes are cleared or reloaded; everything not touched keeps its old value.*

##### Who does the work
There is no generic crt0 copy loop. The memory-layout module `neo_MemLay`
(`NeoBswLib/neo_MemLay`, configured in `NeoConf/NeoBswLib/neo_MemLay`) generates **init tables per
core and per class**: "set" tables (address ranges to fill with zero) and "copy" tables
(ranges to copy from flash), named like `neo_MemLay_RamSet_Core0_TrapRst_cas` or
`neo_MemLay_RamCopy_Core0_PoRst_cas` in the generated `_neoout/neo_MemLay_RamInit_Cfg.c`. The
inline functions in `NeoBswLib/neo_MemLay/neo_MemLay_RamInit.h` walk these tables. Each
core calls them itself from its `neo_Main_Core<n>` (note 03), in two steps:

1. `neo_MemLay_RamInit_Allways_Core<n>` very early, before reset handling: clears the
   "each reset" class and copies the init values of the "software reset" class.
2. `neo_MemLay_RamInit_Core<n>` after the reset information exists: asks
   `neo_Reset_RAMInitInfo()` for the RAM-init type and applies the class rules below.

##### The classes
| Class | Starts clean after | Init values copied after | Survives |
|---|---|---|---|
| EachReset | every reset | (none: zero only) | nothing |
| SwReset | every reset | every reset | nothing |
| TrapRst | every reset except a plain software reset | every reset except a plain software reset | software resets |
| PoRst | power-on, simulated power-on | power-on, simulated power-on | everything except power-on |

A **simulated power-on** is a software reset that shall behave like a power-on. The supply
never went away, so the RAM still holds its old content. The start-up code must therefore
clear those classes explicitly.

A real power-on is different for a second reason. RAM with an error-correction code (ECC)
holds random data and random check bits after the supply was missing. Reading it would
raise an error, so it has to be written once before the first use. The standard mentions
this (SWS_MemoryMapping 7.2.1, note on ECC): such RAM is initialised by the hardware after
a cold power-on and cannot hold `NO_INIT` data across it.

##### How the reset type is chosen
`neo_Reset` derives the RAM-init type from the hardware reset flags and from the
information saved before the reset (note 05). The two clear cases are easy:

- a power-on gives "start clean";
- a planned software reset gives "keep as much as possible".

The other types lie in between: trap, destructive reset, simulated power-on, and a standby
type for devices that have such a mode. Every project also needs an answer for a reset
whose reason is not known. This answer belongs to the safety concept and is left out here
on purpose.

> [!NOTE]
> The reset information is shared by all cores but cleared only in
> `neo_MemLay_RamInitSync`, after every core has set its "RAM init done" flag. Clearing
> it earlier would let a slow core misread the reset type and clear RAM it should keep.

##### Special RAM before the classes
- Each core first initialises its core-local RAM. The stacks and the first functions need
  it before any table can run (note 03).
- The core-barrier words live in an "early RAM, cleared" section, so they work before
  any table runs.
- Optional RAM needs care. If a memory exists only on some hardware variants, generated
  tables must not touch it on the others.

##### How sections map to classes
Modules declare variables in classes through their MemMap sections. In the startup and
shutdown modules seen here the kinds are `VAR_CLEARED`, `VAR_INIT`,
`VAR_POWER_ON_CLEARED` and `VAR_SAVED_ZONE`. The generated MemMap headers
(`_neogen/neobuild/filegroup/includes/armemmap/`) map them to linker sections:
- `VAR_POWER_ON_CLEARED` goes to `.bss.PORST.*`, the PoRst class.
- `VAR_SAVED_ZONE` (EcuM, the trap log mirror, `neo_Reset`) goes to `.bss.TRAPRST.*`, the
  TrapRst class: it survives software resets but is cleared after a trap, destructive or
  simulated power-on reset.
- `neo_Reset`'s early RAM goes to a SYSRAM0 software-reset section.
- `VAR_CLEARED` and `VAR_INIT` of EcuM use the compiler's default sections; which class
  those end up in is not settled here (to verify in the linker file).

#### 3. Worked Example
A counter of software resets since power-on: declare it in a power-on-cleared section.
- Power-on: the PoRst class starts clean, the copy tables give initial values; the counter
  starts at 0.
- Software reset: PoRst is neither cleared nor copied; the counter keeps its value and
  the reset module can increment it.
- Trap: only SwReset and TrapRst are cleared; the counter survives.
- Simulated power-on: PoRst is cleared explicitly; the counter is 0 again.
A normal `VAR_CLEARED` variable instead is zero after every kind of reset.

#### 4. Elsewhere

| Toolchain or platform | Mechanism | Classes |
|---|---|---|
| GCC newlib crt0 | Copy `.data` from load address, zero `.bss` | One class |
| GCC with `.noinit` section | Section excluded from crt0 loops | "keep across resets" by hand |
| AUTOSAR MemMap | `VAR_CLEARED`, `VAR_INIT`, `VAR_POWER_ON_CLEARED`, `VAR_NO_INIT` … | Declared per variable, init left to the platform |
| Reference package | Generated set/copy tables per core and class, chosen by reset type | Four classes plus special early areas |

**Related**
- [Compiler and linker](../../06_Compiler-and-Linker/README.md), [BSW general (MemMap)](../../../../02_Software/19_AUTOSAR/05_BSW-General/README.md)
- [03 Jump table and per-core entry](03_jump_table_and_per_core_entry.md), [05 Reset reasons](05_reset_reasons.md), [12 Trap logging](12_trap_logging.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
