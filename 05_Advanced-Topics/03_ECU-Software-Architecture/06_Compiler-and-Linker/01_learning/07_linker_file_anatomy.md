---
id: ecu-compiler-and-linker-n-07-linker-file-anatomy
title: Linker file anatomy
kind: concept
packages: [NeoConf, generated_intermediates, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.1.3" }
    - { release: R19-11, document: SWS_OS, section: "7.7.1" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/prj_linker_cmd.lcf" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/locate.inv" }
    - { package: configuration_output, path: "_neoout/neo_MemLay_Report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Linker file anatomy

### Cue Column
- What are the three top-level blocks of the absolute linker file?
- How many memory regions does it declare, and of which kinds?
- What does one RAM region contain, from its start marker to its end?
- Where does the initial value of an initialised variable live, and who copies it?
- Which symbols tell the MPU where an OS-Application's data begins and ends?
- What is `must_be_empty`, and why is its length zero?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    MEM["MEMORY<br/>named regions: origin + length"] --> SEC
    DEF["DEFAULTS<br/>default symbol values"] --> SEC
    subgraph SEC["SECTIONS"]
        direction LR
        SYM["Address symbols"] --> OUT["Output sections<br/>pattern of input sections"]
        OUT --> PLC["> region<br/>run address"]
        OUT --> LMA["ROM copy<br/>load address"]
        OUT --> MARK["Start / end / size symbols"]
    end
```
*A linker file declares where memory is, then lists output sections, each collecting input sections by name, placed in a region, often with a load copy and boundary symbols.*

A linker command file answers three questions: which memory exists (regions with origin and
length), which **output sections** are built from which **input sections** (matched by name
patterns), and where each output section runs and, if it has an initial value, where that value
is stored. Symbols defined in the file — start, end, size of a section — are how start-up code
finds what to clear and copy. The vocabulary (VMA/LMA, `NOLOAD`, archive search) is in
[Linker and linker scripts](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md).
For a safety ECU the file has one more job: OS memory protection needs each OS-Application's
data in a contiguous range the MPU can describe (SWS_OS 7.7.1), and AUTOSAR memory mapping
supplies the section names that make such ranges possible (SWS_MemoryMapping 7.2.1.3).

#### 2. In the Reference Package
`_neogen/neobuild/module/build/prj_linker_cmd.lcf` is the preprocessed `locate.inv`
([note 06](06_memory_layout_inventory_to_linker_file.md)), Green Hills syntax, 105,849 lines.
It has the three blocks `MEMORY`, `DEFAULTS` (empty) and `SECTIONS`.

##### MEMORY: 47 regions
| Kind | Regions | Size each |
|---|---|---|
| Reset vector | `Reset_Vector` | 4 KiB |
| Program flash blocks | `ASW0_Flash` … `ASW5_Flash` | 752 KiB to 3.7 MiB |
| Data-set flash blocks | `DS0_Flash` … `DS5_Flash` (`DS5` has length 0) | 128 KiB to 2.5 MiB |
| Protected flash, flash configuration | `CTPROT0_Flash`, `flashConfigArea` | 16 KiB, about 4 KiB |
| Overlay RAM (calibration) | `OVLRAM00`, `01`, `10`, `11`, `20`, `21` | 1 MiB or 512 KiB |
| Cluster RAM | `CLSTR00_RAM` … `CLSTR21_RAM` (two per cluster) | 256 or 128 KiB |
| Core-local TCM | `CORE<n>_TCMA` (64 KiB) and `CORE<n>_TCMC` (16 KiB) for cores 0–5 | — |
| Shared TCM-B | `RAM_ALL_TCMB` | 16 KiB |
| System RAM | `SYSRAM0`, `SYSRAM1` (minus a security-manager share) | 128 KiB, ~113 KiB |
| Special RAM | `NEOSECUMGR_SHRDRAM`, `NeoCB_FIXRAM`, `DFA_RAM`, `CALIBRATION_RAM` (length 0) | 12 KiB, 1 KiB, 4 MiB, 0 |
| Trap | `must_be_empty` | 0 |

Origins and lengths are written as expressions of the generated `NEO_MEMLAY_…` addresses,
so the file never hard-codes a size the configuration does not know.

##### SECTIONS, top to bottom
1. **Symbols.** A `start` address, then about 290 peripheral base addresses (CAN, firewalls,
   clock monitors per cluster and core) as plain linker symbols, from the register-address
   headers — C code can reference them as `extern` objects without a cast from an integer.
2. **Flash prologs.** A 512-byte `.asw<n>_prolog` / `.ds<n>_prolog` at the start of each flash
   block, with `__ASW<n>_START` and `__ASW<n>_DATASTART` symbols — header space that later
   build steps fill (to verify which).
3. **RAM regions**, one after another (see below).
4. **Code and constants** per flash block and OS-Application, e.g. `.text.ASW2.NEOAPP_2_Q_1_CODE`.
5. **Calibration data** per data-set block (`.rodata.caldata.DS<n>`) and the overlay RAM areas.
6. **Free space and epilogs.** Each flash block ends with `.<block>_free` and an epilog
   aligned to 32 and 64 bytes with `_DATAEND`, `_EPILOG_START` and `_EPILOG_END` symbols.
7. **Catch-alls.** `.unspecified_sections_bss`, `_data`, `_rodata` and `_text` collect any
   `.bss*`, `.data*`, `.rodata*` or `.text*` section that no earlier rule matched, and place it in
   `must_be_empty` — a region of length 0. One forgotten section therefore makes the link
   fail with an overflow instead of landing somewhere random.
8. **Project and customer parts**: epilog and checksum configuration, an MPU region-address
   check, and two customer-shared linker fragments, all included at the end.

The file defines about 3,000 distinct symbols. The map's Image Summary later lists 607 output
sections: 590 come from this file, the other 17 are debug and tool sections the linker adds
(`.debug_…`, `.comment`, `.VarEd_Info` and similar).

##### Inside one RAM region

```mermaid
flowchart LR
    S[".CORE2_TCMA_start<br/>__CORE2_TCMA_START"] --> B[".bss.CORE2_TCMA_SWRESET<br/>NOLOAD"]
    B --> D[".data.CORE2_TCMA_SWRESET<br/>load copy in ASW0_Flash"]
    D --> PS[".…NEOAPP_2_Q_1…_start<br/>64-byte aligned<br/>__CORE_PROTECTION_…_START"]
    PS --> PB["bss + data of<br/>NeoApp_2_Q_1"]
    PB --> PE[".…NEOAPP_2_Q_1…_end<br/>__CORE_PROTECTION_…_END"]
    PE --> F[".bss.CORE2_TCMA_free<br/>rest of the region"]
```
*Shared data first, then one protected block per OS-Application, then the unused rest as a named section.*

- **Zero-initialised data** is `NOLOAD` (97 such sections): nothing in flash, cleared by start-up
  code according to its reset class ([RAM initialisation](../../08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)).
- **Initialised data** has a `ROM(…)` twin — the load image — and all 77 such twins are placed
  in `ASW0_Flash`, with `…_DATA_FLASHSTART` and `…_FLASHEND` symbols for the copy loop.
- **Protection blocks**: an OS-Application's data is bracketed by `_start`/`_end` sections
  aligned to 64 bytes, with `__CORE_PROTECTION_<osapp>_<kind>_<region>_START/END` (102 pairs,
  63 of them also with `_SIZE` and `_NEXT`) and `__XBAR_PROTECTION_…` (63 sets), plus MPU
  padding symbols between regions. The generated configuration of the MPU module
  (`_neoout/neo_Mpu_Cfg_CoreMpu.c`, `…_CoreMpuSfgd.c`, `…_Firewall.c`) takes its region bounds
  from the `__CORE_PROTECTION_…` symbols, and a safety-hardware configuration check reads them
  too; no generated C file reads the `XBAR` symbols, which by name belong to the bus
  crossbar's protection (to verify).
- **Free space**: `.bss.<region>_free` fills the rest and defines `__<REGION>_FREE_START`,
  `_FREE_END` — the map then shows free space directly ([note 10](10_reading_the_map_file.md)).

> [!WARNING]
> Because every region ends in a `_free` section that takes *all* remaining space, an
> overflow shows up as a link error for the region, not as silently overlapping data. But
> `free = 0` in a region (core 0's TCM-A, `SYSRAM0`) means the next added variable breaks the
> build.

#### 3. Worked Example
**Self-written miniature of the same structure** (GNU syntax, 2 regions):

```text
MEMORY { FLASH : ORIGIN = 0x08000000, LENGTH = 512K
         TCM   : ORIGIN = 0x20000000, LENGTH = 64K
         TRAP  : ORIGIN = 0, LENGTH = 0 }
SECTIONS {
  .text : { *(.text*) } > FLASH
  .bss.TCM_SWRESET (NOLOAD) : { __TCM_BSS_START = .; *(.bss.TCM_SWRESET*) __TCM_BSS_END = .; } > TCM
  .data.TCM_SWRESET : { __TCM_DATA_START = .; *(.data.TCM_SWRESET*) __TCM_DATA_END = .; } > TCM AT > FLASH
  __TCM_DATA_LOAD = LOADADDR(.data.TCM_SWRESET);
  .TCM_free (NOLOAD) : { __TCM_FREE_START = .; . = ORIGIN(TCM) + LENGTH(TCM); } > TCM
  .unspecified : { *(.bss*) *(.data*) } > TRAP
}
```

Start-up code clears `__TCM_BSS_START…END`, copies from `__TCM_DATA_LOAD` to
`__TCM_DATA_START`, and the `TRAP` rule turns any unplaced section into a link error.

#### 4. Elsewhere
| Feature | Green Hills (reference package) | GNU ld |
|---|---|---|
| Load copy | `.x_LoadFlash ROM(.data.x) : > ASW0_Flash` | `> RAM AT > FLASH`, `LOADADDR()` |
| No load image | `(NOLOAD)` | `(NOLOAD)` |
| Alignment of the location counter | `ALIGN(n)`, `ABSALIGN(n)` | `ALIGN(n)` |
| Default values block | `DEFAULTS { }` | `PROVIDE()` per symbol |
| Size check | zero-length trap region, region overflow | `ASSERT()`, region overflow |

**Related**
- [Memory layout inventory to linker file](06_memory_layout_inventory_to_linker_file.md) · [Section naming](08_section_naming_core_partition_init_class.md) · [Reading the map file](10_reading_the_map_file.md)
- [OS-Applications per core](../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md) · [Multicore and Variants](../../14_Multicore-and-Variants/README.md)
- General: [Linker and linker scripts](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
