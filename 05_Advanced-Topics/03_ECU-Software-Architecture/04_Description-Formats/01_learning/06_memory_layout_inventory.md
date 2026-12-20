---
id: ecu-description-formats-n-06-memory-layout-inventory
title: Memory layout inventory
kind: concept
packages: [NeoBswLib, NeoConf, NeoOs, NeoVBsw, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "8.8, 9.3.2" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/group.inv" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/locate.inv" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_MemLay" }
    - { package: configuration_output, path: "_neoout/neo_MemLay_LinkerMacro_Cfg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build" }
    - { package: NeoConf, path: "NeoConf/NeoVBsw/vBSWconf/lnkcmd.inv" }
status: reviewed
---

# Cornell Notes

## Topic: Memory layout inventory

### Cue Column
- What is an inventory (`.inv`) file, and why is it not a linker file yet?
- Which two inventories describe the memory layout, and which linker run uses each?
- Where do the macros that an inventory calls come from?
- What turns an inventory into a linker command file, and with which include paths?
- Which other `.inv` files exist, and why do they not belong to the memory layout?
- How does a memory section name in C reach a place in the memory map?

### Notes Section

#### 1. Essence
A linker needs a script: which input sections go into which output sections, in which order,
with which alignment, at which addresses. Writing that by hand for thousands of modules does
not scale, and the layout differs per device and variant. The usual answer is to *generate*
the script: keep a short template, and let the C preprocessor expand macros and `#ifdef`s into
the final text.

AUTOSAR covers only the input side. SWS_MemoryMapping 7.2 says how code and data are placed in
named memory sections through `MemMap.h` start/stop keywords; TPS_BSWModuleDescriptionTemplate
9.3.2 lets a module declare its memory sections, and 8.8 has a hook for linker information of an
implementation. The linker script itself is the integrator's business. The general mechanics
of sections and scripts are in
[Compilers / GCC](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant P1 as Phase 1 · neo_MemLay generator
    participant LP as build.link.linkerpreproc
    participant LK as build.link (linker runs)
    P1->>P1: values → _neoout/neo_MemLay_LinkerMacro_Cfg.h
    LP->>LP: preprocess group.inv → rel_linker_cmd.lcf
    LP->>LP: preprocess locate.inv → prj_linker_cmd.lcf
    LK->>LK: relocatable link with rel_linker_cmd.lcf
    LK->>LK: variable reduction → reloc_vared.elf
    LK->>LK: absolute link with prj_linker_cmd.lcf → ELF + map
    Note over LP,LK: 15 s preprocessing, then three linker runs (about 1 min)
```
*Two inventories, two linker command files, two of the three linker runs: grouping first, placing last.*

##### The two inventories
The memory layout is described by **two inventory files** in `NeoConf/NeoBswLib/neo_MemLay`, the
project configuration of the memory-layout module `NeoBswLib/neo_MemLay`:

| File | Lines | Made of | Becomes | Used by |
|---|---|---|---|---|
| `group.inv` | 347 | `TEMPLATE_GROUP_SECTION_CODE/CONST/DATA/BSS`, prolog/epilog, alignment macros, `#ifdef` | `rel_linker_cmd.lcf` (65,397 lines) | relocatable link |
| `locate.inv` | 787 | `TEMPLATE_LOCATE_*` macros (data, RAM start, free RAM, large RAM areas), `#ifdef` | `prj_linker_cmd.lcf` (105,849 lines) | absolute link |

An inventory is therefore neither C nor linker syntax: it is a list of macro calls, one per
group of sections or per placement, with conditional blocks for variants. Next to it the project
keeps hand-maintained relocation headers (`neo_MemLay_Cfg_Relocation*.h`, with `_Fix`, `_LoCoMo`,
`_OEM` and `_Sfty` variants) that move individual objects into other sections, and the module's
values in `neo_memlay_ecucvalues.arxml`.

##### Where the macros come from
The configuration process runs the module's generator, which writes
`_neoout/neo_MemLay_LinkerMacro_Cfg.h`: the definitions of the `TEMPLATE_*` macros in the
compiler's linker syntax. So the inventory says *what* goes where; the generated macro header
says *how to write it* for this linker. A change of device or compiler changes the header, not
the inventory.

##### Preprocessing
`build.link.linkerpreproc` (15 s) runs the compiler suite's C preprocessor once per inventory,
driven by two option files in `_neogen/neobuild/module/build/opt`:
`preprocessor_relocatable_inv.opt` (input `group.inv`, output `rel_linker_cmd.lcf`) and
`preprocessor_absolute_inv.opt` (input `locate.inv`, output `prj_linker_cmd.lcf`). Their include
path lists the header folders of every generation stage — `project`, `corecfg`, `rtegen`, `data`,
`neomsgcp`, `corepost`, `armemmap`, `neortecfggen`, `swtrace` — so any generated header may contribute
macros or switches. The build log shows the preprocessor's warnings for these runs (redefined
macros in the relocation headers); they are harmless as long as the last definition is the
intended one (to verify per warning).

> [!NOTE]
> `coreproc.process_core_invfiles` sounds like the inventory step, but in this build it only
> creates folders: its list `_neogen/neobuild/filegroup/includes/includes-corecfg_inv_files.txt` is
> empty. The real work happens at link time.

##### Other `.inv` files
The extension is reused. `NeoConf/NeoOs/neo_SwTrace` holds three `.inv` files that configure a
timing-analysis tool (command-line options and trace configuration, not memory), and
`NeoConf/NeoVBsw/vBSWconf/lnkcmd.inv` (647 lines) is a GNU-style linker script template
(`SORT`, `PROVIDE`, `INCLUDE`) for the virtual-ECU build. Six `.inv` files in total; only two
describe the target's memory layout.

#### 3. Worked Example
A self-written miniature in the same spirit — an inventory and the macros it relies on:

```c
/* demo_group.inv: what goes where */
#include "Demo_LinkerMacros.h"
DEMO_GROUP_CODE(FastCode, .text.fast)
DEMO_GROUP_BSS(Core0Ram, .bss.core0)
#ifdef DEMO_HAS_CORE1
DEMO_GROUP_BSS(Core1Ram, .bss.core1)
#endif

/* Demo_LinkerMacros.h (generated): how to write it for this linker */
#define DEMO_GROUP_CODE(grp, sec)  grp : { *(sec) *(sec.*) }
#define DEMO_GROUP_BSS(grp, sec)   grp (NOLOAD) : { *(sec) *(sec.*) }
```

Preprocessed with `DEMO_HAS_CORE1` undefined, the output has two output sections: `FastCode`
collecting every `.text.fast*` input section and `Core0Ram` for `.bss.core0*`. A C variable
placed with the memory-mapping keywords into `.bss.core0` (via `MemMap.h`) lands in `Core0Ram`;
the second inventory then gives `Core0Ram` its address range. Read the map file to confirm:
the variable appears under the output section with an address inside that range.

#### 4. Elsewhere

| | Reference package | GCC / Zephyr style |
|---|---|---|
| Template | `group.inv`, `locate.inv` (macro calls) | `linker.ld.S` or `linker.cmd` templates |
| Expansion | compiler suite preprocessor, option files | `cpp -P -x assembler-with-cpp` or CMake custom command |
| Device specifics | generated `neo_MemLay_LinkerMacro_Cfg.h` | per-SoC include files and devicetree-derived macros |
| Placement of one object | relocation headers + MemMap sections | `__attribute__((section(...)))` + script rules |
| Check the result | map file (about 535,000 lines) | `.map`, `nm`, `objdump -h` |

Zephyr is the best-known open example of the same idea: its linker scripts are C-preprocessed
templates fed with generated headers (to verify the exact mechanism per version).

**Related**
- General: [Compilers / GCC](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md)
- Specific: [Compiler and Linker](../../06_Compiler-and-Linker/README.md) (inventory to linker file, linker file anatomy, three-step link) · [Code Generation](../../05_Code-Generation/README.md) (memory-map headers)
- This topic: [ARXML kinds](01_arxml_kinds_in_the_package.md) · [Templates and module metadata](07_templates_and_module_metadata.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
