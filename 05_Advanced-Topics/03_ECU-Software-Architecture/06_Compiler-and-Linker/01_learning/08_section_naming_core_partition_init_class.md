---
id: ecu-compiler-and-linker-n-08-section-naming-core-partition-init-class
title: "Section naming: core, partition, init class"
kind: concept
packages: [NeoBswLib, NeoConf, NeoOs, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.1.1, 7.2.1.3" }
    - { release: R19-11, document: SWS_OS, section: "7.6, 7.7.1" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/rel_linker_cmd.lcf" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/relocatable.map" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/neo_MemLay_Cfg_Relocation_LoCoMo.h" }
    - { package: NeoOs, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Section naming: core, partition, init class

### Cue Column
- Which three names does one variable's section get on its way from the compiler to the ELF?
- What do the parts `SWRESET`, `SHRAM0`, `NEOAPP_0_Q_1`, `BSS_DATA` and `LOCOMO` each say?
- Which AUTOSAR object does the partition part of a name, such as `NEOAPP_0_Q_1`, point to?
- Why do most MemMap keywords of the reference package map to the compiler's *default* section?
- How can a placement list move a variable into a different region than its MemMap header chose?
- Why are input sections sorted by alignment, largest first?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    K["MemMap keyword<br/>VAR_CLEARED_32<br/>+ safety, core scope"] --> N["Section name"]
    N --> R["Region<br/>which memory"]
    N --> P["Partition<br/>which MPU range"]
    N --> I["Init class<br/>which reset clears it"]
```
*A section name is a placement contract: from the name alone the linker file decides memory, protection range and initialisation.*

AUTOSAR memory mapping gives every global object a memory-allocation keyword: its kind
(`CODE`, `CONST`, `VAR`), initialisation policy (`CLEARED`, `INIT`, `POWER_ON_CLEARED`,
`NO_INIT`, …), alignment, and optionally a safety level (`QM`, `ASIL_A` … `ASIL_D`) and a core
scope (`GLOBAL`, `LOCAL`) (SWS_MemoryMapping 7.2.1.3). A module may also be split into parts
that can be placed near the core that uses them (7.2.1.1). The MemMap header turns the
keyword into a compiler section, and the linker file decides by section name. On a multicore
ECU with memory protection three facts must survive into that name: **which memory**
(core-local or shared), **which OS-Application** owns the data — an MPU range per
OS-Application (SWS_OS 7.6, 7.7.1) — and **which reset** clears or initialises it. The
general mechanism is in [Memory mapping](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md).

#### 2. In the Reference Package

```mermaid
flowchart LR
    C1[".bss.a4..BswM_Prv_DeferredRuleEvaluation_b<br/>compiler output"] -->|"relocatable link<br/>placement list LOCOMO"| C2[".bss.SWRESET.SHRAM0_NEOAPP_0_Q_1_BSS_DATA.LOCOMO<br/>group"]
    C2 -->|"absolute link<br/>locate.inv"| C3[".bss.SHRAM0_NEOAPP_0_Q_1_BSS_DATA_SWRESET<br/>output section in SHRAM0"]
```
*One real variable, three names: the default section of the compiler, the group of the relocatable link, the output section of the final ELF at `0x6001b628` (region name simplified).*

##### Three names per object
1. **Compiler section.** Most MemMap keywords of the reference package map to the compiler's
   *default* section: in the 269 generated BSW headers (`_neogen/neobuild/filegroup/includes/armemmap`),
   `CODE`, `CONST`, `VAR_CLEARED`, `VAR_INIT` and post-build configuration data almost all
   say `default`. With the flags of [note 02](02_compiler_flags_explained.md) the object gets
   `.bss.a4..<symbol>` or `.text..<symbol>`. Only special cases get a real name:
   `.bss.PORST.a4` for power-on-cleared data, `.bss.TRAPRST.a4` for the saved zone,
   `.rodata.caldata.a4` for calibration data, or a fully qualified name such as
   `.bss.CORE1_TCMA_NEOAPP_1_Q_1_BSS_DATA_SWRESET.ax` where a module pins itself.
2. **Group name.** The relocatable link collects input sections into groups named
   `.<type>.<class>.<region>[_<partition>_<kind>][.<origin>]`, e.g.
   `.bss.SWRESET.SHRAM0_NEOAPP_0_Q_1_BSS_DATA.LOCOMO`.
3. **Output section.** The absolute link turns each group into
   `.<type>.<region>[_<partition>_<kind>]_<class>` and places it in `<region>`.

So the placement decision for default sections is not made in the source at all but in the
placement lists ([note 06](06_memory_layout_inventory_to_linker_file.md)), by object name.

##### The parts
| Part | Values seen | Meaning |
|---|---|---|
| Type | `.text`, `.rodata`, `.data`, `.bss` | Code, constants, initialised, zero-initialised |
| Init class | `SWRESET`, `TRAPRST`, `PORST` | Cleared on every reset / on trap and stronger resets / on power-on only ([RAM initialisation](../../08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)) |
| Region | `CORE<n>_TCMA`, `CORE<n>_TCMC`, `SHRAM<n>`, `SYSRAM0/1`, `RAM_ALL_TCMB`; flash `ASW<n>`, `DS<n>` | Physical memory; core-local, shared or global |
| Partition | `NEOAPP_<core>_<Q, C or A>_1` | OS-Application `NeoApp_<core>_<…>_1` of `Os_EcucValues.arxml` |
| Kind | `BSS_DATA`, `CODE`, `CONST`, `CALDATA`, `RAM_ALL`, `PRAM_ALL`, `STACK…` | What the partition block holds |
| Origin | `FIX`, `SFTY`, `OEM`, `ACCPR`, `LOCOMO` | Which placement list put the object here |
| Alignment | `a1`, `a2`, `a4`, `a8`, `ax`; `a16` … `a32768` in `_big` groups | Natural alignment of the object |
| Symbol | after `..` | The object itself |

The first digit of the partition is the core (0–5). The letter tells the two OS-Applications of
that core apart
([OS-Applications per core](../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)).
So the name `NEOAPP_0_Q_1` alone answers two questions: which core works with the data, and which
OS-Application owns it.

##### Order inside a group
The group templates list subsections by falling alignment — `a8`, `a4`, `a2`, `a1`, then `ax` —
and objects larger than 8-byte alignment in separate `_big` groups from `a32768` down. Placing
the most-aligned objects first means almost no padding is needed between them.

#### 3. Worked Example
**A placement list overrides the MemMap region.** `neo_Main_SyncCoreA_u64`, a core
synchronisation word:

| Stage | Name | Where it comes from |
|---|---|---|
| Compile | `.bss.SYSRAM0_SWRESET.a8..neo_Main_SyncCoreA_u64` | Its MemMap block asks for `SYSRAM0`, every reset, 8-byte aligned |
| Relocatable link | `.bss.SWRESET.SYSRAM1_NEOAPP_1_Q_1_BSS_DATA.FIX` | A `FIX` placement list moves it to `SYSRAM1`, into the partition `NEOAPP_1_Q_1` |
| Absolute link | `.bss.SYSRAM1_NEOAPP_1_Q_1_BSS_DATA_SWRESET` | Placed in region `SYSRAM1` |

The relocatable map shows the first two names side by side (`… -> …`), the absolute map the
last two. Reading only the source, one would look for the variable in the wrong RAM.

> [!TIP]
> To find where *any* object ended up, search its symbol name in the relocatable map's module
> summary (input section → group) and then in the absolute map's symbol list (group → address).

#### 4. Elsewhere
| Information | AUTOSAR keyword (7.2.1.3) | Reference package | Typical GCC project |
|---|---|---|---|
| Init policy | `_CLEARED`, `_POWER_ON_CLEARED` … | Reset class `SWRESET`/`TRAPRST`/`PORST` | `.bss` vs `.noinit` |
| Protection | `_QM`, `_ASIL_x` | Partition part `NEOAPP_<core>_<letter>_1` | Separate sections per MPU region |
| Core scope | `_GLOBAL`, `_LOCAL` | Region name (`CORE<n>_…`, `SHRAM…`) | `.dtcm` / `.sram<n>` sections |
| Who decides | The keyword in the source | Mostly placement lists at link time | Attributes in the source |

**Related**
- [Memory layout inventory to linker file](06_memory_layout_inventory_to_linker_file.md) · [Linker file anatomy](07_linker_file_anatomy.md) · [Reading the map file](10_reading_the_map_file.md)
- [Task naming: core, partition, raster](../../09_OS-and-Scheduling/01_learning/04_task_naming_core_partition_raster.md) · [Multicore and Variants](../../14_Multicore-and-Variants/README.md)
- General: [Memory mapping](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
