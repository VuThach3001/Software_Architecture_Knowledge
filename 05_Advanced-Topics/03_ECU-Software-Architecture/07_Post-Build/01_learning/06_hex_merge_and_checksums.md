---
id: ecu-post-build-n-06-hex-merge-and-checksums
title: Hex merge and checksums
kind: flow
packages: [NeoTOOLCONF, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_CRCLibrary, section: "7.2.3, 8.3.3" }
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.27" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/hexmod" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/swbuild_config.xml" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: logs, path: "_neolog/neobuild/module/hexmod" }
status: reviewed
---

# Cornell Notes

## Topic: Hex merge and checksums

### Cue Column
- Which pieces besides the application make up the final flash image?
- Why are gaps filled, and with what kind of value?
- What is a chain of linked blocks, and what does each link record?
- Which kinds of bytes does the merge write, and which must it leave alone?
- How do you find out what a post-build step really changed?
- Who re-computes the block checksums after a calibration change?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    APP["Application hex<br/>(linker output)"] --> M["Merge<br/>copy ranges, fill gaps"]
    BOOT["Boot pieces"] --> M
    OTH["Other separately<br/>built pieces"] --> M
    M --> IB["Per block: descriptive fields<br/>length, links, compatibility"]
    IB --> CS["Per block: checksum<br/>over the filled range"]
    CS --> FIN[("Flashable image")]
```
*A flash image is assembled from several independently built pieces; each logical block then gets its descriptive fields and a checksum over its exact range.*

The linker produces the application, but the flash of an ECU holds more: boot code,
boot configuration, firmware for other cores of the chip, and blocks built elsewhere. A
**merge** step copies each piece into the image at its address range and fills the gaps with
a defined value. Then every byte of a block is known, and a checksum over the block is
reproducible. The fill value should be the value of an erased flash cell. Then it makes no
difference whether the flash tool programs a gap or skips it.

The flash is divided into **logical blocks** that can be programmed and validated on
their own. Each block carries fields that the boot software reads: where it starts,
which block follows, which other block it is compatible with, and a **checksum** over its
content. With these fields the boot software can find out whether a block is complete and
fits the others. When it does this and how it reacts is a design decision of each project
([Startup and Shutdown](../../08_Startup-and-Shutdown/README.md)). A CRC is the usual choice:
AUTOSAR's CRC library specifies, for example, the 32-bit CRC of IEEE 802.3
(SWS_CRCLibrary 7.2.3) and its API (8.3.3). A checksum protects against incomplete or
corrupted programming, not against deliberate change; that is the job of a signature
([note 08](08_signature.md)).

#### 2. In the Reference Package

```mermaid
flowchart LR
    SRC["&lt;project&gt;_src.hex<br/>copy of the linker hex"] --> MERGE
    OTH["separately built<br/>hex pieces"] --> MERGE
    ADX["address table<br/>(note 02)"] --> MERGE
    TPL["XML configuration<br/>written from templates"] --> MERGE
    MERGE["exectarget.hexmod<br/>copy ranges, fill gaps,<br/>link blocks, set checksums"] --> TMP[("_tmp.hex")]
    TMP --> FINAL[("_bin/neobuild/&lt;project&gt;.hex")]
    MERGE --> CLEAN[("second variant in<br/>filegroup/results")]
```
*Several input hex files, one merge, two outputs: the final image and a second variant.*

##### The action
`exectarget.hexmod` runs after the calibration check. The build
switch `HEX_TREATMENT` in `NeoTOOLCONF/NeoMake/swbuild_config.xml`
selects the treatments, for example merge, info blocks, checksums and cleaning in one call. The hex tool is driven by
an options file in `_neogen/neobuild/module/hexmod/opt`, which the build writes from small
templates (`INPUT.XT`, `OUTPUT.XT`, `INFOBLOCK.XT`, `CLEANUP.XT`, `RULES.XT`, …) into
XML configurations: input, output, info block, checksum, clean and rules. It also gets
the final ADX ([note 02](02_address_calculation.md)) and the core configuration exports.
The log is `_neolog/neobuild/module/hexmod/hexmod_merge.log`.

##### Inputs
The linker hex comes first ([note 01](01_hex_generation_and_cross_check.md)). The build copies it
to `<project>_src.hex`, so the original stays untouched. A list file, `all_hex_files.lst`, names
the other hex files. They come from packages that build or deliver their part on their own,
for example the boot control and the customer boot block. All files are Intel HEX.

The input configuration names the address ranges to copy and the value that fills the gaps
inside them. Two properties of a merge deserve attention:
- **Order.** Every merge tool needs a rule for two pieces that overlap: stop with an error, or let
  one of them win. With the second kind of rule the order of the inputs decides the result.
- **Ranges.** A piece outside the copied ranges does not reach the image. After a change of the
  memory layout, the ranges must change too.

##### Linked blocks and checksums
The info block configuration describes the logical blocks as a chain. Each entry names the
start of a block and the start of the next one. The last entry has no successor. Other
entries record which blocks fit together. When all fields are written, a checksum function
stores one value per block. The positions and sizes of these fields are project data and are
left out here.

The order of the work matters: copy, fill, write the descriptive fields, then compute the
checksum. A checksum that is computed too early does not cover the final bytes.

##### What the merge changes in the application
The merge writes only into fields that are reserved for it. Code, constants and calibration
data of the application stay as the linker wrote them. The image grows because of the other
pieces and the filled gaps. All sizes in this table are invented:

| | Linker hex | Final hex |
|---|---|---|
| File | 2.4 MB | 4.8 MB |
| Data | 1.0 MB in many separate ranges | 2.0 MB in a few filled regions |

With 32-byte records, a hex file is about 2.4 times as large as its data, because each byte needs two
characters and each line carries its address and a checksum.

##### The second variant
The same call writes a second hex file into `_bin/neobuild/filegroup/results`. It is a cleaned
copy of the final image: a part that is not needed for every use is blanked, and the
descriptive fields are computed again. The lesson is general: a variant made after the merge
is a new image. It needs its own checksums, and it must never be confused with the final hex.

> [!TIP]
> To see what a post-build step changed, compare *content*, not files: load both hex
> files into address-to-byte maps and list the differing runs. A few dozen lines of
> Python are enough.

#### 3. Worked Example
**A block checksum, reproducibly.** All values are invented. A block has 8 bytes. The code
fills four of them, `DE AD BE EF`; the rest is a gap. The checksum is a CRC-32 with the
parameters of SWS_CRCLibrary 7.2.3.1:

```python
import zlib
def block_crc(mem, start, length, fill=0xFF):
    data = bytes(mem.get(a, fill) for a in range(start, start + length))
    return zlib.crc32(data) & 0xFFFFFFFF
```

| Gap filled with | Bytes under the checksum | CRC-32 |
|---|---|---|
| 0xFF | `DE AD BE EF FF FF FF FF` | 0x04360B01 |
| 0x00 | `DE AD BE EF 00 00 00 00` | 0xDA8D2BE2 |

The code is the same, the checksum is not. If the build assumes 0xFF and a flash tool writes
0x00 into the gap, the stored and the computed value differ although nothing is broken. That
is why the merge fills the gaps itself.

**A chain of three blocks.** Block A starts at 0x0001_0000, B at 0x0002_0000 and C at
0x0004_0000. The links are A → B, B → C, C → end, and
the checksum of a block covers its link. Software that knows only the start of A
finds all three. Now C moves to 0x0005_0000. The link inside B changes, so the checksum of B
changes too, although no line of code in B is different. A tool that updates only C leaves a
wrong checksum in B.

The same holds for calibration: a tool that writes a new value must compute the checksum of
this block again ([note 05](05_calibration_data_patching.md)).

#### 4. Elsewhere

| Task | Reference package | Open alternatives |
|---|---|---|
| Merge, fill, crop | hex tool with XML configuration | `srec_cat a.hex -intel b.hex -intel -fill 0xFF 0x0 0x40000 -o out.hex -intel` |
| Checksum into the image | checksum function of the hex tool | `srec_cat … -crc32-l-e <addr>`; `objcopy --gap-fill`; IAR `ielftool --checksum` |
| Linked block descriptors | info block configuration | MCUboot image header and trailer; own linker-placed structs filled by a script |
| Commercial | | Vector HexView (merge, fill, checksum, signature hooks) |

**Related**
- [Hex generation and cross-check](01_hex_generation_and_cross_check.md) · [Signature](08_signature.md) · [Final deliverables](09_final_deliverables.md)
- [Startup and Shutdown](../../08_Startup-and-Shutdown/README.md) (what happens before the application runs) · [Infrastructure packages](../../18_Package-Atlas/12_Infrastructure/README.md) (`NeoBootCtrl`, `NeoCB`)
- General: [Secure boot and firmware update](../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
