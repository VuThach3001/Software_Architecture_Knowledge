---
id: ecu-startup-and-shutdown-n-04-ram-initialisation
title: RAM initialisation
kind: concept
packages: [NeoBswLib, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.1" }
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
   "each reset" class and copies the init values of the "software reset" class. Its
   comment says that the core's TCM-B and TCM-C are always initialised.
2. `neo_MemLay_RamInit_Core<n>` after the reset information exists: asks
   `neo_Reset_RAMInitInfo()` for the RAM-init type and applies the class rules below.

##### The classes
| Class | Cleared after | Init values copied after | Survives |
|---|---|---|---|
| EachReset | every reset | (none: zero only) | nothing |
| SwReset | trap, destructive, simulated power-on, software reset | every reset | nothing |
| TrapRst | trap, destructive, simulated power-on | every reset except a plain software reset | software resets |
| PoRst | simulated power-on only | power-on, simulated power-on | everything except power-on |

On a real power-on or hardware reset the "clear" steps for SwReset, TrapRst and PoRst
are skipped. The code relies on that RAM already being zero after such a reset; who
clears it (the hardware's RAM initialisation or the boot stage) is not visible in the
application (to verify). A **simulated power-on** is a software reset that behaves like
a power-on, so it must clear those classes explicitly.

##### How the reset type is chosen
`neo_Reset` decides the RAM-init type from the hardware reset flags and the reset
environment saved before the reset: power-on, a hardware reset and an *unknown* reset
all count as power-on; a functional trap gives "trap reset"; a normal software reset gives
"software reset"; any destructive variant gives "destructive"; and if a software reset
id fails its stored complement check, it is treated like a trap (or destructive). The
enumeration has the values `RAMINIT_DONE`, `SWRESET`, `TRAPRST`, `PORST`,
`PORST_SIMU_AREA`, `DEST` and `STDBY` (the last for a standby mode some devices have).

> [!NOTE]
> The reset information is shared by all cores but cleared only in
> `neo_MemLay_RamInitSync`, after every core has set its "RAM init done" flag. Clearing
> it earlier would let a slow core misread the reset type and clear RAM it should keep.

##### Special RAM before the classes
- Each core first clears its TCM-A with a 64-bit memset (boot control left it non-zero).
- The core-barrier words live in an "early RAM, cleared" section, so they work before
  any table runs.
- A RAM area that is only present on some hardware variants is initialised only if
  the error-correction module reports it available; otherwise a reset is requested.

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

One safety module even keeps its execution checks in a custom section commented as "not
cleared for any reset".

#### 3. Worked Example
A counter of software resets since power-on: declare it in a power-on-cleared section.
- Power-on: PoRst class zeroed by hardware or boot stage (to verify), copy tables give
  initial values; the counter starts at 0.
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
