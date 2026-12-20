---
id: compilers-gcc-n-04-object-archive-elf-map-hex
title: Object, archive, ELF, map, hex
kind: concept
packages: [generated_intermediates, binaries, NeoOs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/linker/libs" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build" }
    - { package: binaries, path: "_bin/neobuild" }
status: reviewed
---

# Cornell Notes

## Topic: Object, archive, ELF, map, hex

### Cue Column
- What is the difference between a relocatable ELF (`.o`) and an executable ELF?
- What does an archive add to a pile of object files?
- ELF *sections* versus ELF *segments*: who uses which?
- What can you read from a map file that you cannot easily read from the ELF?
- Why does a flasher want a hex file instead of the ELF?
- How do you decode one Intel HEX record by hand, checksum included?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C[".c"] -->|"compile"| O[".o<br/>relocatable ELF"]
    O -->|"ar"| A[".a<br/>archive + symbol index"]
    O -->|"link"| E[".elf<br/>executable, DWARF"]
    A -->|"link"| E
    E --> MAP[".map<br/>placement report"]
    E -->|"objcopy"| H[".hex / .s19<br/>bytes + addresses"]
    E -->|"addresses"| A2L[".a2l<br/>calibration description"]
```
*Each file is a view of the same program at a different stage: per unit, bundled, placed, reported, and reduced to bytes for flashing.*

**Object file (`.o`).** A *relocatable* ELF: sections with code and data, a symbol table and
relocations, but no final addresses (see [note 01](01_compile_pipeline_preprocess_to_object.md)).

**Archive (`.a`).** A container of object files made by `ar`, plus an index from symbol
names to members. It changes linking: an archive member is only pulled in when it defines
a symbol that is still undefined ([note 03](03_linker_and_linker_scripts.md)). That is how a
library can be large without bloating every program that uses it.

**Executable ELF.** The linked program. Two views of the same bytes, defined in the ELF
specification (System V ABI): **sections** (named, many, used by linkers and debuggers)
and **segments** or program headers (few, "load these bytes at this address", used by
loaders and flash tools). Most embedded ELFs also carry DWARF debug sections (`.debug_*`)
that map addresses back to source lines and types — often larger than the code itself.

**Map file.** A text report written by the linker (`-Map=` in GNU ld): which input section
from which object went into which output section at which address, the size of every
symbol, the fill of each memory region and, with some linkers, a cross reference of who
uses whom. It answers "why is this here?" and "what made the image grow?" without a
debugger.

**Hex file.** A flash programmer needs only bytes and addresses. Intel HEX encodes them as
text records `:LLAAAATT<data>CC` — byte count, 16-bit address, record type, data and a
checksum that makes all bytes of the record sum to zero modulo 256. Type `00` is data,
`01` end of file, `04` sets the upper 16 bits of the address (extended linear address).
Motorola S-records (`S1`/`S2`/`S3` data, `S7`/`S8`/`S9` end) do the same. Both drop
everything a flasher does not need: symbols, sections, debug information.

**A2L.** For calibration, an ASAM MCD-2 MC description lists measurable variables and
adjustable parameters with their addresses — taken from the ELF after linking. That is
why A2L generation always comes *after* the final link (TR_Methodology 2.7.8 places the
map next to the executable as an output of the build).

| File | Produced by | Read by | Addresses final? |
|------|-------------|---------|------------------|
| `.o` | Compiler / assembler | Linker, `nm`, `objdump` | No |
| `.a` | `ar` | Linker | No |
| `.elf` | Linker | Debugger, A2L tools, `objcopy` | Yes |
| `.map` | Linker | People, budget scripts | Yes |
| `.hex` / `.s19` | `objcopy` or vendor tool | Flasher, hex post-processing | Yes |

#### 2. In the Reference Package
One full build produces 6,575 objects in a single folder (`_neogen/neobuild/filegroup/objects`),
three archives in `_neogen/neobuild/filegroup/linker/libs` — one project archive of about 157 MB,
an OS archive and a reduced OS archive, built by the Green Hills archiver `ax` from MRI scripts — a relocatable
ELF of about 184 MB, the final ELF of about 121 MB (with DWARF), a map of about 68 MB, and
an Intel HEX file. The map has an image summary (base and size of 607 output sections), a
module summary, all symbols sorted by address and by name, a global cross reference and a
linker section map. The hex is generated twice — with the Green Hills converter `gsrec`,
called through the compiler-abstraction tool, and with a GNU `objcopy` — and the hex tool
compares the two (`hexcompare`), a cheap guard against a tool error. The hex in
`_bin/neobuild` (about 40 MB) is the result of later post-build steps that patch calibration
data, merge hex files and add checksums. Details:
[From sources to a flashable image](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)
and [Post-Build](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/README.md).

> [!TIP]
> For "what made the image grow?", diff the image summaries of two map files, then the
> module summaries — you will find the culprit object before opening any source file.

#### 3. Worked Example
**Decoding two Intel HEX records (self-made).**

```text
:020000042800D2
:0400100001020304E2
```

1. `:02 0000 04 2800 D2` — 2 data bytes, type `04` (extended linear address): upper
   address = `0x2800`. Check: `02+00+00+04+28+00 = 0x2E`; `0x100 − 0x2E = 0xD2` ✓.
2. `:04 0010 00 01020304 E2` — 4 data bytes at offset `0x0010`, type `00` (data). Full
   address = `0x2800_0000 + 0x0010 = 0x2800_0010`; bytes `01 02 03 04`. Check:
   `04+00+10+00+01+02+03+04 = 0x1E`; `0x100 − 0x1E = 0xE2` ✓.

So the flasher writes `01 02 03 04` to `0x2800_0010 … 0x2800_0013`. The same check, run on
every record, is how hex tools detect a corrupted file. With GNU tools the whole chain is
`arm-none-eabi-objcopy -O ihex app.elf app.hex`, and `objdump -h app.elf` shows the
sections that ended up in it.

#### 4. Elsewhere
| Job | GNU / LLVM | Commercial (examples) |
|-----|-----------|------------------------|
| Archive | `ar`, `llvm-ar` | Green Hills `ax`; Arm `armar` (to verify) |
| Inspect ELF | `readelf`, `objdump`, `nm`, `size` | Green Hills `gdump`, `gnm`, `gsize` |
| ELF → hex | `objcopy -O ihex`, `-O srec` | Green Hills `gsrec` |
| Hex merge, fill, checksum | `srec_cat` (SRecord) | Vendor or in-house hex tools |
| Map analysis | `--print-memory-usage`, map scripts | Linker map viewers in the IDE |

**Related**
- [The compile pipeline](01_compile_pipeline_preprocess_to_object.md) · [Linker and linker scripts](03_linker_and_linker_scripts.md) · [Commercial vs GCC/LLVM compilers](05_commercial_vs_gcc_llvm_compilers.md)
- Specific: [Workspace folders](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md) · [Post-Build](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
