---
id: ecu-compiler-and-linker-n-10-reading-the-map-file
title: Reading the map file
kind: recipe
packages: [generated_intermediates, binaries]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/relocatable.map" }
    - { package: binaries, path: "_bin/neobuild" }
status: reviewed
---

# Cornell Notes

## Topic: Reading the map file

### Cue Column
- Why does the reference package have two map files, and which question needs which?
- Which seven parts does the final map contain, and what are the columns of its symbol list?
- How do you find the free space of a memory region in one line of the map?
- Which regions are full, and which have room?
- How do you trace one variable from its source file to its address?
- Why is the map four times smaller than the relocatable map, and the ELF bigger than the hex?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    Q1["Where is symbol X?"] --> SYM["Symbol list<br/>address, size, region"]
    Q2["Which object brought X in?"] --> MOD["Module summary<br/>input section → module"]
    Q3["Who uses X?"] --> XREF["Cross reference<br/>referencing addresses"]
    Q4["How full is memory?"] --> IMG["Image summary<br/>output sections, sizes"]
    Q5["Why did X land here?"] --> SMAP["Section map<br/>rule → matched sections"]
```
*Five everyday questions and the part of a map that answers each.*

The map is the linker's report: every output section with its address and size, every input
section with the module it came from, every symbol with its address, and — if asked —
who references what. It is the cheapest tool for "where is it?", "why is it there?" and
"what grew?", and it is part of what the methodology's "Build Executable" step produces
(TR_Methodology 2.7.8). The general parts of a map and how it relates to ELF and hex are in
[Object, archive, ELF, map, hex](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md).

#### 2. In the Reference Package

##### Two maps
| | Relocatable map | Final map |
|---|---|---|
| File | `_neogen/neobuild/module/build/relocatable.map` | `_neogen/neobuild/module/build/<project>.map` |
| Written by | step 1 of the link ([note 09](09_three_step_link.md)) | step 3 |
| Size | 204 MB, 1.64 million lines | 68 MB, 535,000 lines |
| Addresses | Offsets inside groups (no real addresses yet) | Final addresses and regions |
| Module column | `archive(member.o)` — the real origin | always `reloc_vared.elf` (the only input) |

So: **origin** questions go to the relocatable map, **address** questions to the final map.

##### The parts of the final map
1. **Header** — linker release (2023.1.4) and build information.
2. **Image Summary** — 607 output sections: name, base address, size (hex and decimal), file
   offset. One line per section, ordered as placed.
3. **Module Summary** — about 230 entries, 189 of them a relocatable *group* and the output section it became
   (`.bss.SWRESET.SHRAM1_NEOAPP_1_Q_1_BSS_DATA.FIX -> .bss.SHRAM1_…_SWRESET`).
4. **Symbols sorted numerically** — about 127,200 symbols with the columns *name, global/local,
   start–end, size, memory region, output section, input section, module*.
5. **Symbols sorted alphabetically** — the same list by name.
6. **Global Cross Reference** — about 105,700 globals, each with the addresses of the
   instructions that reference it.
7. **Linker section map** — for each output section, the rule patterns, the input sections
   they matched and the symbols defined there (all the `__…_START`/`_END` markers of
   [note 07](07_linker_file_anatomy.md)).

The map options of the link command switch these parts on (Green Hills build manual for Arm,
linker output options): `-map` writes the map, `-Man` both symbol lists (by name and by
address), `-Ml` adds local symbols, `-Mx` the cross reference, `-Ms` the linker section map,
`-mapfile_type=3` the extended symbol columns (memory left out for symbols outside a region),
and `-keepmap` keeps the map even when the link fails.

##### Free space in one look
Because every region ends with a named `_free` section ([note 07](07_linker_file_anatomy.md)),
the Image Summary lists the free space directly — search for `_free`. The table shows the kind of
result. All numbers in it are invented, and the names `SHRAM<n>` are simplified:

| Region | Size | Free | Free % |
|---|---|---|---|
| `CORE1_TCMA` | 40 KiB | 0 B | 0 |
| `CORE3_TCMA` | 40 KiB | 1,024 B | 2.5 |
| `SHRAM1` | 200 KiB | 10,240 B | 5.0 |
| `SHRAM0` | 200 KiB | 163,840 B | 80.0 |
| `ASW3_Flash` | 500 KiB | 10,240 B | 2.0 |
| `ASW0_Flash` | 2,000 KiB | 245,760 B | 12.0 |
| `ASW4_Flash` | 1,000 KiB | 614,400 B | 60.0 |

In this example the fast TCM of core 1 is full, while shared RAM 0 is mostly empty. That is
no contradiction: the access-frequency placement list fills the fast memories first
([note 06](06_memory_layout_inventory_to_linker_file.md)), so a full TCM can be intended. But the
next variable placed there explicitly will not fit.

```mermaid
xychart-beta
    title "Free space per flash block, percent"
    x-axis ["ASW0", "ASW1", "ASW2", "ASW3", "ASW4", "ASW5"]
    y-axis "free %" 0 --> 100
    bar [12, 45, 30, 2, 60, 25]
```
*The same invented example for all program flash blocks: `ASW3` is practically full, more than half of `ASW4` is free. Free % is the `_free` section divided by the region size.*

##### What makes the files big
The Image Summary also lists sections that are not loaded: `.comment` (30.8 MB),
`.debug_info` (21.4 MB), `.debug_str` (7.0 MB), `.debug_line` (4.0 MB) and a 1.4 MB
`.VarEd_Info` from the reference editor. `.comment` is so large because `-version_info` makes
every object record the compiler version and its driver options there. That is why the ELF
(122 MB) is about five times the size of the hex file the link step writes
(`<project>_linker.hex`, 24.8 MB), which only holds loadable bytes.

#### 3. Worked Example
**Trace `BswM_Prv_DeferredRuleEvaluation_b` from object to address.** The addresses are invented.

1. **Relocatable map, Module Summary**: search the symbol. The line reads, in own words,
   "offset `0x1200`, size `0x24`, input section `.bss.a4..BswM_Prv_DeferredRuleEvaluation_b`
   → group `.bss.SWRESET.SHRAM0_NEOAPP_0_Q_1_BSS_DATA.LOCOMO`, from
   `_prj_link_archive.a(bswm_cfg_rl.o)`". So: a 36-byte, 4-byte aligned, zero-initialised
   variable of the BSW mode manager's generated rule file, moved by the access-frequency list
   into the partition `NEOAPP_0_Q_1` in shared RAM 0.
2. **Final map, symbols sorted numerically**: search the name. Start `0x20010628`, end
   `0x2001064b`, size `0x24`, memory `SHRAM0`, output section
   `.bss.SHRAM0_NEOAPP_0_Q_1_BSS_DATA_SWRESET`.
3. **Check**: `0x2001064b − 0x20010628 + 1 = 0x24` = 36 bytes. ✓
4. **Meaning**: cleared on every reset, inside the address range of `NEOAPP_0_Q_1`, in a RAM that is
   not local to one core.

> [!TIP]
> For "what grew?", diff the two builds' Image Summaries first (sizes per output section),
> then the relocatable maps' Module Summaries for that section — the culprit object appears
> before any source is opened.

#### 4. Elsewhere
| Need | Reference package (Green Hills map) | GNU ld | Tools |
|---|---|---|---|
| Section sizes | Image Summary | `-Map` "Memory Configuration" + section list | `size -A`, `readelf -S` |
| Symbol addresses | Symbols sorted numerically | Symbol lines in the map | `nm -n -S` |
| Origin of a section | Module Summary | "Linker script and memory map" lines | `readelf`, `--print-map` |
| Cross reference | Global Cross Reference | `--cref` | — |
| Region use | `_free` sections | `--print-memory-usage` | `puncover`, `bloaty` |

**Related**
- [Three-step link](09_three_step_link.md) · [Section naming](08_section_naming_core_partition_init_class.md) · [Linker file anatomy](07_linker_file_anatomy.md)
- [Post-Build](../../07_Post-Build/README.md) · [Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)
- General: [Object, archive, ELF, map, hex](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
