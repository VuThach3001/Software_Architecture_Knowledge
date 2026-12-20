---
id: ecu-compiler-and-linker-n-06-memory-layout-inventory-to-linker-file
title: Memory layout inventory to linker file
kind: flow
packages: [NeoBswLib, NeoConf, configuration_output, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.1.1, 7.2.1.3" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.7, 2.7.8" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/group.inv" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/locate.inv" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/neo_memlay_ecucvalues.arxml" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_MemLay" }
    - { package: configuration_output, path: "_neoout/neo_MemLay_Report.txt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/opt/preprocessor_absolute_inv.opt" }
    - { package: logs, path: "_neolog/neobuild/module/build/preprocessor_relocatable_inv.log" }
status: reviewed
---

# Cornell Notes

## Topic: Memory layout inventory to linker file

### Cue Column
- What is a memory-layout *inventory* file, and why are there two of them?
- Which generated headers does an inventory include, and who writes them?
- How can one header give an address to both the C code and the linker?
- What are the relocation headers, and which one is by far the largest?
- Which command turns an inventory into a linker file, and how long does it take?
- Why does a missing relocation list not break the preprocessing?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    CFG["Memory-layout configuration<br/>areas, blocks, rules"] --> GEN["Generator"]
    GEN --> H["Headers<br/>addresses + section templates"]
    H --> C["C code<br/>reads area bounds"]
    H --> INV["Linker-file template"]
    REL["Placement lists<br/>which object goes where"] --> INV
    INV --> PP["C preprocessor"]
    PP --> LCF["Linker command file"]
```
*One configuration, two consumers: the same generated headers give addresses to the C code and to the linker file, so they cannot drift apart.*

A hand-written linker script is fine for one board. A product line with many devices,
variants and safety partitions instead **generates** it: memory areas and placement rules
are configured once, a generator writes headers, and a template — written in linker syntax
with C preprocessor directives — is preprocessed into the real linker file. The general
mechanics of linker scripts are in
[Linker and linker scripts](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md).
AUTOSAR's memory mapping supplies the input side — every object sits in a named section,
and modules may be split into parts that can be placed close to the core that uses them
(SWS_MemoryMapping 7.2.1.1, 7.2.1.3) — while generating memory-mapping headers belongs to
the "Generate BSW and RTE" activity before "Build Executable" (TR_Methodology 2.7.7, 2.7.8).

#### 2. In the Reference Package

```mermaid
flowchart TB
    subgraph P1["Phase 1 · configuration"]
        ARX["NeoConf/NeoBswLib/neo_MemLay/<br/>neo_memlay_ecucvalues.arxml"] --> MLG["neo_MemLay generator"]
        MLG --> OUT["_neoout/neo_MemLay_*_Cfg.h<br/>+ report, export"]
    end
    subgraph PRJ["Project folder NeoConf/NeoBswLib/neo_MemLay"]
        GI["group.inv"]
        LI["locate.inv"]
        RL["neo_MemLay_Cfg_Relocation*.h<br/>placement lists"]
    end
    OUT -->|"copied to includes/corecfg"| PPR
    OUT --> PPA
    GI --> PPR["preprocess_relocatable_inv"]
    LI --> PPA["preprocess_absolute_inv"]
    RL --> PPR
    RL --> PPA
    PPR --> REL["rel_linker_cmd.lcf<br/>65,397 lines"]
    PPA --> ABS["prj_linker_cmd.lcf<br/>105,849 lines"]
```
*Two inventories, two linker files: `group.inv` becomes the relocatable link's file, `locate.inv` the absolute link's file.*

##### Configuration and generated headers
The memory-layout module `neo_MemLay` (static code and generator in `NeoBswLib/neo_MemLay`)
is configured in `NeoConf/NeoBswLib/neo_MemLay/neo_memlay_ecucvalues.arxml`. In the configuration
phase its generator writes, among others, into `_neoout` (and the build copies them into
`_neogen/neobuild/filegroup/includes/corecfg`):

| Header | Content |
|---|---|
| `neo_MemLay_Linker_Cfg.h` (325 lines) | Start and end address of every area and block |
| `neo_MemLay_LinkerMacro_Cfg.h` (2,775 lines) | Section templates: one macro per kind of output section |
| `neo_MemLay_Linker_Safeguard_Cfg.h` | Guard areas between partitions |
| `neo_MemLay_Linker_DefReloc_Cfg.h` | Default placement lists |
| `neo_MemLay_Epilog_Linker_Cfg.h` | End blocks of the flash areas |
| `neo_MemLay_RamInit_Cfg.h` / `.c` | Tables the start-up code uses to clear and copy RAM |

`_neoout/neo_MemLay_Report.txt` lists the configured **info blocks** — the flash areas `ASW0` …
`ASW5` (program code) and `DS0` … `DS5` (data sets) with start, end, memory type and
programming type — which is the easiest way to read the layout without the linker file.

> [!NOTE]
> `neo_MemLay_Linker_Cfg.h` defines addresses through a macro that appends `uL` in C but
> nothing when the inventory sets `LINK_RUN` first. The same file is therefore included by the
> start-up code *and* by the linker file: one source of truth for every address.

##### Placement lists
Next to the inventories, the project folder holds the **relocation headers**: macros that
list objects, by archive, member and section, for a given output group. There are five
sources, and their names reappear as the last part of section names ([note 08](08_section_naming_core_partition_init_class.md)):

| Header | Lines | Purpose (own reading) |
|---|---|---|
| `neo_MemLay_Cfg_Relocation.h` | 814 | Project-wide relocations, e.g. into a particular partition |
| `neo_MemLay_Cfg_Relocation_Fix.h` | 598 | Fixed placements that must never move |
| `neo_MemLay_Cfg_Relocation_LoCoMo.h` | 112,214 | About 112,000 objects with measured accesses per second, sorted into the fastest memory of the core that uses them |
| `neo_MemLay_Cfg_Relocation_OEM.h` | 238 | Placements for customer software |
| `neo_MemLay_Cfg_Relocation_Sfty.h` | 136 | Placements for safety software |

The large list is generated by a memory-layout optimisation tool from runtime access counts,
with constraints from `NeoTOOLCONF/ToolConfig/NeoSwVerTools/constraints.ini`; each line carries a
comment like "21 Acc/s, 168 Byte" (what the abbreviation LoCoMo stands for: to verify).
`empty_defines.h` (62,290 lines) then gives an empty fallback for 15,573 list macros, so every
template expands even when no object is listed for its group.

##### The two inventories
- `group.inv` (347 lines) groups input sections into named output sections without any
  address: per memory area, kind (code, constants, cleared data, initialised data) and reset
  class. It drives the **relocatable** link.
- `locate.inv` (787 lines) has the `MEMORY` block and places those groups — and the
  flash prologs and epilogs, the protection boundaries and the load copies of initialised data
  — into regions. It drives the **absolute** link ([note 07](07_linker_file_anatomy.md)).

Both start by defining `LINK_RUN` and `LINK_RUN_GHS`, then include the generated and
project headers.

##### The preprocessing step
`build.link.linkerpreproc` (15 s) runs two tasks of the abstraction tool. Each calls the
compiler driver as a pure preprocessor on the inventory — C language, keep comments, no
predefined macros, the nine generated include folders, a mode that preserves linker
directives, and `-D__ghs__` from the build parameters `LINKER_INV_REL_ADD_FLAGS` and
`LINKER_INV_ABS_ADD_FLAGS`. Outputs: `_neogen/neobuild/module/build/rel_linker_cmd.lcf` (65,397 lines,
10.7 MB, but only 372 lines carry text — one of them a single 10 MB line, the expanded
placement lists) and `prj_linker_cmd.lcf` (105,849 lines, 0.9 MB, about 2,750 lines with
text; the rest are empty or whitespace-only lines left by the preprocessor), plus a
dependency makefile each. The logs show a handful of preprocessor warnings —
redefined template macros in `big_align_locomo_macros.h`, a header without a final newline —
and the unauthorised `-D__ghs__` ([note 03](03_compile_groups_and_flag_authorisation.md)).

#### 3. Worked Example
**Moving one variable to core 2's TCM.** A self-written placement line:

```c
/* in a project relocation header (illustrative) */
#define RELOCATION_CORE2_TCMA_SWRESET_BSS \
  "_prj_link_archive.a(myfilter.o(.bss.a4..MyFilter_state_st))"
```

1. `group.inv` expands the cleared-data template for `CORE2_TCMA` with reset class
   `SWRESET`; the template places this list first, then everything else of that area.
2. Preprocessing writes the quoted pattern into `rel_linker_cmd.lcf`; the relocatable link
   moves the input section into the group `.bss.SWRESET.CORE2_TCMA`.
3. `locate.inv` places that group in the region `CORE2_TCMA`; the start-up code clears it
   after every reset because of its reset class.
4. The map shows the variable at a `0x69…` address with memory `CORE2_TCMA`.

If the object is also in the access-frequency list for another group, the two lists compete;
which one wins depends on the order of the templates (to verify).

#### 4. Elsewhere
| Approach | Where the layout lives | Generated? |
|---|---|---|
| Reference package | `neo_MemLay` configuration + two inventories + placement lists | Yes, preprocessed |
| GNU ld | Hand-written `.ld` with `MEMORY`/`SECTIONS`, often `INCLUDE`d parts | Often `cpp -P` over a `.ld.S` template |
| Zephyr RTOS | Devicetree memory nodes + `linker.ld` templates | Yes, from devicetree at build time |
| Vendor IDEs | Graphical memory configurator | Yes, from the project file |

**Related**
- [Linker file anatomy](07_linker_file_anatomy.md) · [Section naming](08_section_naming_core_partition_init_class.md) · [Three-step link](09_three_step_link.md)
- [RAM initialisation](../../08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md) · [Code generation](../../05_Code-Generation/README.md)
- General: [Linker and linker scripts](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md) · [Memory mapping](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
