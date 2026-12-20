---
id: ecu-post-build-n-06-hex-merge-and-checksums
title: Hex merge and checksums
kind: flow
packages: [NeoBootCtrl, NeoCB, NeoSecuMgr, NeoTOOLCONF, configuration_output, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_CRCLibrary, section: "7.2.3, 8.3.3" }
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.27" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/hexmod" }
    - { package: configuration_output, path: "_neoout" }
    - { package: NeoCB, path: "NeoCB/NEOCBGEN" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/swbuild_config.xml" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: logs, path: "_neolog/neobuild/module/hexmod" }
status: reviewed
---

# Cornell Notes

## Topic: Hex merge and checksums

### Cue Column
- Which pieces besides the application make up the final flash image?
- Why are gaps filled, and with what kind of value?
- What is an info block chain, and what does each link record?
- Which bytes of the linker hex does the merge change, and how many?
- What is the "cleaned" hex, and how does it differ from the final hex?
- Who re-computes the block checksums after a calibration change?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    APP["Application hex<br/>(linker output)"] --> M["Merge<br/>copy ranges, fill gaps"]
    BOOT["Boot pieces"] --> M
    HSM["HSM firmware"] --> M
    OTH["Other blocks"] --> M
    M --> IB["Per block: header and trailer<br/>length, links, compatibility"]
    IB --> CS["Per block: checksum<br/>over the filled range"]
    CS --> FIN[("Flashable image")]
```
*A flash image is assembled from several independently built pieces; each logical block then gets its descriptive fields and a checksum over its exact range.*

The linker produces the application, but the flash of an ECU holds more: boot code,
boot configuration, the firmware of a hardware security module (HSM), and blocks built
elsewhere. A **merge** step copies each piece into the image at its address range and
fills the gaps with a defined value, so that every byte of a block is known and a
checksum over the block is reproducible (an erased flash cell reads as a fixed value,
and a gap filled with anything else would make the checksum depend on the flasher).

The flash is divided into **logical blocks** that can be programmed and validated on
their own. Each block carries fields that the boot software reads: where it starts,
which block follows, which other block it is compatible with, and a **checksum** over its
content. At start-up or after reprogramming, the boot software re-computes the checksum
and only jumps into a block that is complete and consistent. A CRC is the usual choice:
AUTOSAR's CRC library specifies, for example, the 32-bit CRC of IEEE 802.3
(SWS_CRCLibrary 7.2.3) and its API (8.3.3). A checksum protects against incomplete or
corrupted programming, not against deliberate change; that is the job of a signature
([note 08](08_signature.md)).

#### 2. In the Reference Package

```mermaid
flowchart LR
    SRC["&lt;project&gt;_src.hex<br/>copy of the linker hex, 10.3 MB data"] --> MERGE
    CBH["common-base block hex<br/>NeoCB/NEOCBGEN, 252 KiB"] --> MERGE
    HSMH["HSM firmware hex<br/>_neoout, 256 KiB"] --> MERGE
    BC["7 boot-control pieces<br/>_neoout/neo_NeoBootCtrl_*.hex, 64 KiB"] --> MERGE
    MERGE["exectarget.hexmod, 9.7 s<br/>28 copy ranges, gap fill,<br/>14 linked blocks, checksums set"] --> TMP[("_tmp.hex")]
    TMP --> FINAL[("_bin/neobuild/&lt;project&gt;.hex<br/>16.5 MB data")]
    MERGE --> CLEAN[("filegroup/results/<br/>&lt;project&gt;_cleaned_chksum.hex")]
```
*Ten input hex files, one merge, two outputs: the final image and a cleaned variant.*

##### The action
`exectarget.hexmod` runs after the calibration check and takes 9.7 seconds. The build
switch `HEX_TREATMENT = merge_and_clean` in `NeoTOOLCONF/NeoMake/swbuild_config.xml`
selects merge, info blocks, checksums and cleaning in one call. The hex tool is driven by
an options file in `_neogen/neobuild/module/hexmod/opt`, which the build writes from small
templates (`INPUT.XT`, `OUTPUT.XT`, `INFOBLOCK.XT`, `CLEANUP.XT`, `RULES.XT`, …) into
XML configurations: input, output, info block, checksum, clean and rules. It also gets
the final ADX ([note 02](02_address_calculation.md)) and the core configuration exports.
The log is `_neolog/neobuild/module/hexmod/hexmod_merge.log`.

##### Inputs
`all_hex_files.lst` lists nine hex files; with the project hex that makes ten, all in
Intel HEX, little-endian, later inputs allowed to overwrite earlier ones:

| Input | From | Data |
|---|---|---|
| `<project>_src.hex` | the linker hex ([note 01](01_hex_generation_and_cross_check.md)) | 10.3 MB in 19 ranges |
| common-base block | `NeoCB/NEOCBGEN` | 252 KiB |
| HSM firmware `ecy_hsm.hex` | `_neoout`, written by the `Ecy_HSM` part of `NeoSecuMgr` (its build-action manifest declares the hex) | 256 KiB, in the HSM's own address range |
| `neo_NeoBootCtrl_HwBase`, `_BootMgr`, `_Cfg`, `_Secu`, `_SysChip`, `_Tsw`, `_Epilogue` | `_neoout`, generated by `NeoBootCtrl` | 31.7, 3.5, 1.3, 10.6, 1.6, 15.4 and 1.3 KB |

The input configuration copies **28 address ranges** and fills every gap inside them with
a fixed fill byte. The output is written with 32-byte records (layout option `0x20`).

##### Info blocks and checksums
The info block configuration links **14 blocks** into a chain: each entry names a block's
start and the start of the next one; the first link starts in the boot block and also
names the address of the boot epilogue, the last link points to 0 (end). A checksum
function "set" writes each block's checksum, and 11 **compatibility** entries record for
each block which other block it depends on. The algorithm of the block checksum is not
visible in the configuration (to verify; the boot epilogue's own check value is a CRC-32).

Comparing the linker hex with the final hex shows exactly what was written into the
application: **573 bytes in 70 short runs**. Per block, three fields in the block header
(22, 4 and 16 bytes, a few hundred bytes after the block start) and two 8-byte fields in
a 480-byte trailer at the block end. Everything else of the application is unchanged;
the other 6.2 MB of the final image are boot pieces, HSM firmware, the common-base block
and gap fill.

| | Linker hex | Final hex |
|---|---|---|
| File | 24.8 MB | 39.7 MB |
| Data | 10.3 MB in 19 ranges | 16.5 MB in 7 filled regions + 64 bytes |
| Data records | 322,334 | 516,098 |

##### The cleaned variant
The same call writes `_bin/neobuild/filegroup/results/<project>_cleaned_chksum.hex`. It equals
the final hex except for one 16 KiB block whose content is blanked (15,458 bytes differ,
including that block's re-computed header and trailer fields); the removed content is
kept apart as `_neogen/neobuild/module/hexmod/<project>_cleaned_otp.hex`. The name suggests data
that is programmed once and must not be overwritten by a normal reflash (to verify). A
helper script in `NeoTOOLCONF/ToolConfig/NeoSwVerTools` can produce a cleaned hex by hand,
filling the HSM range with the erased value instead (not run in this build).

> [!TIP]
> To see what a post-build step changed, compare *content*, not files: load both hex
> files into address-to-byte maps and list the differing runs. A few dozen lines of
> Python gave every byte count in this note.

#### 3. Worked Example
**A block checksum, reproducibly.** A self-made 4 KiB block at 0x0001_0000 holds 3,000
bytes of code; the rest is a gap. Filled with 0xFF, its CRC-32 (IEEE 802.3, the
parameters of SWS_CRCLibrary 7.2.3.1) is well defined:

```python
import zlib
def block_crc(mem, start, length, fill=0xFF):
    data = bytes(mem.get(a, fill) for a in range(start, start + length))
    return zlib.crc32(data) & 0xFFFFFFFF
```

If a flasher left the gap as 0x00 instead, the same code would give a different CRC and
the boot check would fail. That is why the merge fills gaps, and why a calibration tool
that writes a new value must re-compute the checksum: the A2L of this project carries
two system constants that name a hex post-treatment module for exactly that
([note 04](04_a2l_extension.md)).

#### 4. Elsewhere

| Task | Reference package | Open alternatives |
|---|---|---|
| Merge, fill, crop | hex tool with XML configuration | `srec_cat a.hex -intel b.hex -intel -fill 0xFF 0x0 0x40000 -o out.hex -intel` |
| Checksum into the image | info block "set" | `srec_cat … -crc32-l-e <addr>`; `objcopy --gap-fill`; IAR `ielftool --checksum` |
| Linked block descriptors | info block chain | MCUboot image header and trailer; own linker-placed structs filled by a script |
| Commercial | | Vector HexView (merge, fill, checksum, signature hooks) |

**Related**
- [Hex generation and cross-check](01_hex_generation_and_cross_check.md) · [Signature](08_signature.md) · [Final deliverables](09_final_deliverables.md)
- [Startup and Shutdown](../../08_Startup-and-Shutdown/README.md) (who checks the blocks) · [Infrastructure packages](../../18_Package-Atlas/12_Infrastructure/README.md) (`NeoBootCtrl`, `NeoCB`, `NeoSecuMgr`)
- General: [Secure boot and firmware update](../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
