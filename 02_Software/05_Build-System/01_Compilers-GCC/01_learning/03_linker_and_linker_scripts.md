---
id: compilers-gcc-n-03-linker-and-linker-scripts
title: Linker and linker scripts
kind: concept
packages: [NeoBswLib, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.1, 7.2.1, 7.2.1.3" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build" }
status: reviewed
---

# Cornell Notes

## Topic: Linker and linker scripts

### Cue Column
- What two jobs does a linker do, and which one needs a linker script?
- What is the difference between an output section's load address (LMA) and its run address (VMA)?
- Why must start-up code run before `main` for `.data` and `.bss` to be correct?
- In which order does the linker search archives, and why can moving a library on the command line break a link?
- How do AUTOSAR initialisation policies (`INIT`, `CLEARED`, `NO_INIT`, …) map onto linker sections?
- Why might an ECU build link in more than one step?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    O1["app.o"] --> L["Linker"]
    O2["drv.o"] --> L
    A["libos.a<br/>only members that resolve<br/>an undefined symbol"] --> L
    S["Linker script<br/>MEMORY + SECTIONS"] --> L
    L --> E["app.elf<br/>absolute addresses"]
    L --> M["app.map<br/>where everything went"]
```
*The linker resolves symbols across objects and archives, then places every input section into an output section and every output section into a memory region — the script decides the second part.*

A linker does two jobs. **Symbol resolution:** every undefined reference in one object
(`U` in `nm`) must be defined exactly once somewhere — in another object or in an archive
member. Archives are searched in command-line order, and only members that resolve a
still-undefined symbol are pulled in, so a library listed *before* the objects that need
it may be skipped (GNU ld offers `--start-group … --end-group` for circular cases).
**Relocation and placement:** the linker gives every section an address and patches all
relocations with the final addresses.

Placement is described by the **linker script** (GNU ld manual, chapter 3 *Linker
Scripts*). Its `MEMORY` command (3.7) declares regions with an origin, a length and
attributes; its `SECTIONS` command (3.6) builds output sections from input sections
selected by name patterns and assigns them to regions. An output section has two
addresses: the **VMA**, where it lives when the program runs, and the **LMA**, where it is
stored in the image. For `.data` they differ — initial values are stored in flash (LMA)
but used in RAM (VMA) — so start-up code copies them before `main`, and zeroes `.bss`.
`KEEP()` protects sections that nothing references (vector tables, calibration blocks)
from `--gc-sections`; `ENTRY()` names the start symbol.

AUTOSAR connects to this through memory mapping: modules bracket code and data with
section keywords, the MemMap header turns them into compiler section pragmas, and the
linker control file places the resulting sections (SWS_MemoryMapping 7.1). The
initialisation policy in a keyword tells the linker script what to do with it
(SWS_MemoryMapping 7.2.1, 7.2.1.3):

| Policy | Meaning | Typical linker treatment |
|--------|---------|--------------------------|
| `INIT` | Initialised after every reset | Like `.data`: LMA in flash, VMA in RAM, copied at start-up |
| `CLEARED` | Zeroed after every reset | Like `.bss`: RAM only, zeroed at start-up |
| `POWER_ON_INIT` / `POWER_ON_CLEARED` | Only after a power-on reset | Separate RAM region, start-up skips it after a warm reset |
| `NO_INIT` | Never initialised or cleared | `NOLOAD` RAM region, start-up does not touch it |

```mermaid
sequenceDiagram
    participant R as Reset handler
    participant F as Flash (LMA)
    participant RAM as RAM (VMA)
    participant M as main
    R->>RAM: set stack pointer
    R->>F: read .data initial values
    F-->>RAM: copy to .data
    R->>RAM: zero .bss (CLEARED)
    Note over RAM: NO_INIT areas left as they are
    R->>M: call main()
```
*Start-up turns the linker's address plan into a valid C memory state before `main` runs.*

#### 2. In the Reference Package
The linker files are **generated**: `build.link.linkerpreproc` runs the C preprocessor
twice over inventories that include the memory-layout configuration headers.
`NeoConf/NeoBswLib/neo_MemLay/group.inv` becomes `rel_linker_cmd.lcf` for the relocatable link,
and `locate.inv` becomes `_neogen/neobuild/module/build/prj_linker_cmd.lcf` for the absolute link
(about 106,000 lines, but only about 2,750 of them with text; Green Hills syntax with `MEMORY`, `DEFAULTS` and `SECTIONS` blocks). It declares 47 memory
regions — application flash blocks, data-set flash blocks, overlay RAM for calibration,
cluster RAM, tightly coupled memory per core, system RAM, a flash configuration area and a
region called `must_be_empty` that catches anything placed by mistake — and the map
reports 607 output sections. Section names carry the target region and the OS
application, so the MemMap section of a variable decides its memory and its partition at
once.

Linking runs in three steps — relocatable link of the project archives (every compiled
object is a member of `_prj_link_archive.a`, listed with the OS archives in
`obj_linker_cmd_ghs_mode.lcf`), a step that redirects variable references in that
relocatable ELF to their message copies (the Green Hills tool `gvared`, driven by a
generated list of references), then the absolute link with the full linker file. Both links
pass `-u neo_Main_Core0`, which marks core 0's start function as undefined from the outset
so that the archive member defining it is pulled in. Details:
[Compiler and Linker](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/README.md)
and [Build stages in order](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md).

> [!NOTE]
> The build asks to *remove* the linker's delete-unused-functions and delete-unused-data
> flags, but the link log reports that neither flag was on the command line, so the
> request changes nothing: the absolute link does not delete unreferenced functions or
> data. That suits calibration and measurement objects that must exist even if no code
> reads them.

#### 3. Worked Example
A self-written GNU ld script for a small Cortex-R target, with one `NO_INIT` area:

```ld
MEMORY {
  FLASH (rx)  : ORIGIN = 0x00000000, LENGTH = 512K
  RAM   (rwx) : ORIGIN = 0x20000000, LENGTH = 64K
  NOINIT (rw) : ORIGIN = 0x20010000, LENGTH = 1K
}
ENTRY(Reset_Handler)
SECTIONS {
  .vectors : { KEEP(*(.vectors)) } > FLASH
  .text    : { *(.text*) *(.rodata*) } > FLASH
  .data    : { _sdata = .; *(.data*) _edata = .; } > RAM AT > FLASH
  _sidata  = LOADADDR(.data);
  .bss (NOLOAD)    : { _sbss = .; *(.bss*) _ebss = .; } > RAM
  .noinit (NOLOAD) : { *(.noinit*) } > NOINIT
}
```

`> RAM AT > FLASH` gives `.data` its VMA in RAM and LMA in flash; the start-up code copies
from `_sidata` to `_sdata … _edata` and zeroes `_sbss … _ebss`, and never touches
`.noinit`. Linking with `-Wl,--gc-sections -Wl,-Map=app.map -Wl,--print-memory-usage`
drops unused sections, writes the map and prints how full each region is.

#### 4. Elsewhere
| Toolchain | Script language | Notes |
|-----------|-----------------|-------|
| GNU ld, LLVM lld | GNU ld script (`MEMORY`, `SECTIONS`) | lld implements most of the GNU syntax |
| Green Hills elxr | Linker directives file (`MEMORY`, `SECTIONS`, `DEFAULTS`) | As in the reference package |
| Arm Compiler 6 (armlink) | Scatter file (load and execution regions) | Also accepts a subset of GNU scripts (to verify) |
| IAR ILINK | `.icf` configuration (`define region`, `place in`) | Declarative placement rules |
| TASKING | LSL (linker script language) | Describes the derivative and the board separately |

Whatever the language, the same three decisions recur: which regions exist, which sections
go where, and which addresses start-up code must know.

**Related**
- [The compile pipeline](01_compile_pipeline_preprocess_to_object.md) · [Object, archive, ELF, map, hex](04_object_archive_elf_map_hex.md) · [Compiler flags that matter](02_compiler_flags_that_matter.md)
- Specific: [Compiler and Linker](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/README.md) · [Startup and Shutdown](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
