---
id: ecu-post-build-n-01-hex-generation-and-cross-check
title: Hex generation and cross-check
kind: flow
packages: [binaries, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.27" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/opt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build" }
    - { package: logs, path: "_neolog/neobuild/module/build" }
status: reviewed
---

# Cornell Notes

## Topic: Hex generation and cross-check

### Cue Column
- What does a hex file keep from the ELF, and what does it throw away?
- What do Intel HEX record types 00, 01 and 04 mean, and how is a record's checksum formed?
- Which two converters turn the reference package's ELF into hex, and why two?
- Why do the two hex files differ in size and line count but still "match"?
- Which later steps read the linker hex, and why is it never shipped as it is?
- Which log tells you that the cross-check passed?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    ELF["ELF<br/>sections + symbols + debug info"] --> SEL["Keep loadable sections<br/>with content"]
    SEL --> REC["Cut into records<br/>address + data + checksum"]
    REC --> HEX[("Hex file<br/>text, flasher input")]
    ELF -.->|"dropped"| DBG["symbols, DWARF,<br/>.bss, RAM-only sections"]
```
*A hex file is only the bytes that must sit in non-volatile memory, at their addresses; everything a debugger needs stays behind in the ELF.*

The linker writes an ELF file: sections, symbols, relocation leftovers and debug
information. A flasher or a bootloader needs much less: **which bytes go to which
address**. The AUTOSAR methodology stops at "Generate ECU Executable", whose output is
the executable and its map (TR_Methodology 3.6.1.27); turning that executable into a
programming file is a tool step outside the standard.

Two public text formats dominate:

| | Intel HEX | Motorola S-record |
|---|---|---|
| Record start | `:` | `S0` … `S9` |
| Address width | 16 bits per record, upper 16 bits from a type-04 record | 16, 24 or 32 bits by record type (S1, S2, S3) |
| Data per record | usually 16 or 32 bytes | usually 16 or 32 bytes |
| Checksum | two's complement of the byte sum | one's complement of the byte sum |
| End | type 01 | S7, S8 or S9 |

An Intel HEX line is `:` + byte count + 16-bit offset + record type + data + checksum.
Type `00` carries data, `01` ends the file and `04` sets the upper 16 address bits for
the data records that follow (a 64 KiB window). Only sections with content and the
"load" flag are written; `.bss`, stacks and other RAM-only sections have no bytes to
program. Initial values of RAM variables *are* in the hex, but at their load address
in flash, from where the startup code copies them (see
[Startup and Shutdown](../../08_Startup-and-Shutdown/README.md)).

The general compile-and-link background is in
[Compilers / GCC](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md);
the reference package's link itself is in
[Compiler and Linker](../../06_Compiler-and-Linker/README.md).

#### 2. In the Reference Package

```mermaid
flowchart LR
    ELF["_bin/neobuild/&lt;project&gt;.elf"] --> GS["Green Hills gsrec<br/>32 bytes per record,<br/>RAM sections skipped"]
    ELF --> OC["GNU objcopy -O ihex<br/>16 bytes per record"]
    GS --> LH[("&lt;project&gt;_linker.hex")]
    OC --> MH[("mingwCompareHexFile.hex")]
    LH --> CMP{"hex compare<br/>sort, check ranges,<br/>compare bytes"}
    MH --> CMP
    CMP -->|"both input hex files are same"| OK["hexcomparereport.log"]
    LH --> NEXT["calibration check, hex merge"]
```
*One ELF, two independent converters, one byte-wise comparison. Only the Green Hills output goes on.*

##### The action
Hex generation is the last action of the link stage, `build.link.hexgen`. It runs right
after `build.link.linker.absolute` and takes about 5.6 seconds. The build framework's
compiler-suite layer reads its task from
`_neogen/neobuild/module/build/opt/createhex.opt`: the absolute ELF, the two output names, the
report file and the tool roots. The exact commands land in
`_neolog/neobuild/module/build/build_cmds.log`, the step's messages in `createhex.log`.

##### Two converters
1. **Green Hills `gsrec`** writes `_neogen/neobuild/module/build/<project>_linker.hex` in Intel
   HEX with 32-byte records. Its options skip the RAM sections by name, so only flash
   content is written.
2. **GNU `objcopy -O ihex`** from a MinGW binutils installation writes
   `_neogen/neobuild/module/build/mingwCompareHexFile.hex` with the default 16-byte records.

| | Linker hex (`gsrec`) | Compare hex (`objcopy`) |
|---|---|---|
| File size | 24.8 MB | 29.0 MB |
| Lines | 322,521 | 644,834 |
| Data per record | 32 bytes | 16 bytes |
| Extended-address records | 186 | 172, plus one start-address record (type 05) |
| Data bytes | 10,314,310 bytes (about 10.3 MB) in 19 address ranges, 40 if every small alignment gap between sections counts | same content |

The files differ as text: record length, line count and record order. Their
**content** is the same. The hex tool's `hexcompare` command reads both, sorts the
addresses, validates the address ranges and compares byte by byte. Its report,
`_neolog/neobuild/module/build/hexcomparereport.log`, names both inputs and ends with the verdict
that the two files are the same (the tool prints the same verdict into `createhex.log`).
The action then analyses this report before it counts as passed.

##### Why compare at all?
A converter bug is silent: a section that is dropped, an address window that is set
wrong or a gap that is filled where it should not be gives a hex that looks fine and
flashes fine, but runs different code. Two tools from different vendors are unlikely to
make the *same* mistake. The cross-check therefore protects the one file that every
later step trusts. It costs a few seconds. It catches nothing that is wrong in the ELF
itself; that is the linker's and the tests' job.

##### Where the linker hex goes next
The linker hex is **not** a deliverable. It is the input of two later steps:
- the calibration check of `exectarget.icecdp` reads it against the A2L
  ([note 05](05_calibration_data_patching.md));
- the hex merge copies it to `_neogen/neobuild/module/hexmod/<project>_src.hex` and builds the
  final image around it ([note 06](06_hex_merge_and_checksums.md)).

It holds only the application: about 10.3 MB of the final image's 16.5 MB. The boot
pieces, the HSM firmware and the common-base block are added later.

> [!NOTE]
> `<project>` stands for the reference package's project name, which is masked here.
> Every deliverable in `_bin/neobuild` uses it as its file stem.

#### 3. Worked Example
**Read one record.** Take the self-made record `:04001000DEADBEEFB4`.

| Field | Value | Meaning |
|---|---|---|
| Byte count | `04` | four data bytes |
| Offset | `0010` | low 16 address bits |
| Type | `00` | data |
| Data | `DE AD BE EF` | the bytes |
| Checksum | `B4` | see below |

Add every byte before the checksum: 0x04 + 0x00 + 0x10 + 0x00 + 0xDE + 0xAD + 0xBE + 0xEF
= 0x34C. Keep the low byte, 0x4C. The checksum is its two's complement:
0x100 − 0x4C = **0xB4**. A reader adds all bytes of the line including the checksum and
expects 0x00 in the low byte. If the last type-04 record before this line set the upper
address bits to 0x2800, the four bytes belong at 0x2800_0010 … 0x2800_0013.

The same arithmetic explains the line counts above: 10.3 MB in 32-byte records is about
322,000 data lines; in 16-byte records it is about 645,000.

#### 4. Elsewhere

| Toolchain | ELF to hex | Cross-check idea |
|---|---|---|
| Reference package | Green Hills `gsrec` | GNU `objcopy` + byte compare |
| GCC / binutils | `objcopy -O ihex` or `-O srec` | `srec_cmp` from SRecord, or compare a hash of the binary |
| IAR | `ielftool --ihex` | second export with `objcopy` |
| Vector HexView, SRecord `srec_cat` | convert, fill, crop, re-record | built-in compare functions |

A cheap equivalent in an open toolchain: convert with `objcopy`, convert again with
`srec_cat`, then compare both with `srec_cmp`. Compare *content*, never text, because
record length and order may legally differ.

**Related**
- [From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md) · [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md)
- [Compiler and Linker](../../06_Compiler-and-Linker/README.md) (the absolute link) · [Hex merge and checksums](06_hex_merge_and_checksums.md) (what happens to the linker hex)
- General: [Compilers / GCC](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
