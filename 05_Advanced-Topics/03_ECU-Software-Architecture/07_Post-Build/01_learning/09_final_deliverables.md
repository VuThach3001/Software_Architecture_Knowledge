---
id: ecu-post-build-n-09-final-deliverables
title: Final deliverables
kind: concept
packages: [binaries, generated_intermediates, logs, NeoTOOLCONF]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.27, 3.6.1.29, 3.6.2.2" }
  code:
    - { package: binaries, path: "_bin/neobuild" }
    - { package: binaries, path: "_bin/neobuild/filegroup" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/swbuild_config.xml" }
status: reviewed
---

# Cornell Notes

## Topic: Final deliverables

### Cue Column
- Which files leave a build, and who uses each one?
- Why are there four A2L files in `_bin/neobuild`, and which one is the deliverable?
- How does a calibration tool know that an A2L belongs to the software in the ECU?
- What does `writeback.write_build_results` do, and what is under `_bin/neobuild/filegroup`?
- How long do the post-link actions take, and which one dominates?
- What must a hand-over of the files check, and who gets which file?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    HEX[("Flashable image<br/>hex")] --> FL["Flash tool, bootloader"]
    HEX --> CAL["Calibration tool:<br/>reference image"]
    A2L[("A2L")] --> CAL
    ELF[("ELF + map")] --> DBG["Debugger, analysis,<br/>timing and memory tools"]
    A2L -.->|"EPK must match"| HEX
```
*Three deliverables that must come from the same build: the image to flash, the A2L to look inside it, and the ELF to debug and analyse it.*

AUTOSAR ends ECU integration with the work product "ECU Software Delivered"
(TR_Methodology 3.6.2.2): one or more ECU executables, A2L files and loadable BSW
configuration data, per processor, in a format AUTOSAR leaves open. The executable and the
A2L come from the tasks "Generate ECU Executable" (3.6.1.27) and "Generate A2L"
(3.6.1.29). In practice a delivery is a set of files that only make sense
together:
- the **flashable image** (Intel HEX or S-record) for the flash tool and the bootloader;
- the **A2L** that describes the image's measurements and calibration parameters,
  byte-for-byte matching it;
- the **ELF** with debug information and the **map**, for debuggers and analysis tools.

Matching is checked, not assumed. The A2L names an **EPK** (an identification string)
and the address where the same string sits in the image; the calibration tool reads that
address from the ECU and refuses to work if the strings differ. A memory segment may
also declare an XCP checksum type, so the tool can compare a whole page of ECU memory
with the hex without reading it byte by byte
([XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md)).

#### 2. In the Reference Package

![The post-build chain of the reference package: ten numbered steps in a hex lane and an A2L lane, ending in the write-back, with a to-scale timeline of the post-link actions](assets/09_final_deliverables-post-build-chain.svg)

*Animated: the steps light up in build order, with their timeline segment. As a still
picture: follow the numbers 1 to 10; the hooks preparation (9) takes more than half of
the post-link time.*

##### The write-back
The last stage, `writeback`, has two actions: an initialiser (0 s) and
`writeback.write_build_results` (34 s), which copies the results into `_bin/neobuild` because
`WRITE_BACK_ARTIFACTS = y` in `NeoTOOLCONF/NeoMake/swbuild_config.xml`. The build summary
at the end of `build.log` then lists all 47 actions with "Success" and the total of
56 min 40 s.

##### What is in `_bin/neobuild`

| File | Size | What it is | Who uses it |
|---|---|---|---|
| `<project>.hex` | 39.7 MB | final image: application, separately built pieces, block checksums ([note 06](06_hex_merge_and_checksums.md)) | flash tool; calibration tool as reference |
| `<project>.a2l` | 95.0 MB | final A2L, with an extra block for hook tools ([note 07](07_hooks_preparation.md)) | calibration and measurement, bypass tools |
| A2L without hook data | a little smaller | same objects, without the extra block ([note 04](04_a2l_extension.md)) | tools without hook support |
| `<project>_internal.a2l` | 93.7 MB | after the first extension run ([note 04](04_a2l_extension.md)) | the build's own checks |
| `<project>_internal_org.a2l` | 76.5 MB | template with addresses, before the merge ([note 03](03_a2l_parts_and_merge.md)) | diagnosis of merge problems |
| `<project>.elf` | 121.6 MB | absolute ELF with debug information | debugger, hooks preparation, resource models |
| `<project>.dla`, `<project>.dnm` | 12.0 MB, 27.8 MB | debugger files of the Green Hills tools: `.dla` archives the per-object debug files, `.dnm` is the debug symbol table that tells the debugger what to load from it (Green Hills build manual for ARM, debugging information) | Green Hills debugger |

Under `_bin/neobuild/filegroup`:
- `interfaces/`: the ELF again, its map (68.4 MB), the relocatable ELF and map of the
  first link (184 MB, 204 MB), `reloc_vared.elf` (187 MB: the relocatable ELF after the
  Green Hills `gvared` utility redirected selected variable references for the message
  copies), the list of
  object files and the object linker command file — the link's intermediate products,
  kept for analysis (see [Compiler and Linker](../../06_Compiler-and-Linker/README.md));
- `results/`: a second variant of the image ([note 06](06_hex_merge_and_checksums.md)).

`_bin/neobuild/module/coreproc/merged_corecfg_export.xml` carries the merged core
configuration export that the hex merge and the hooks preparation read. Together,
`_bin/neobuild` holds about 0.56 GB in its top folder and about 1.4 GB with `filegroup`.

##### Consistency between hex and A2L
- The A2L's module parameters carry the **EPK** string and its address (`ADDR_EPK`). The
  map shows that this address is the symbol `MemLay_EpkData`, 100 bytes near the start of
  the first dataset block; a twin, `MemLay_EpkCode`, sits in the application code flash.
  The build switch `EPROM_ID` (value `epk_section`) points the same way by name, but no
  section of that name is in the map, so how it is used is open (to verify).
- The A2L has 73 memory segments. They describe code, data, reserved flash and RAM; the five data
  flash segments declare XCP's CRC-32 as their checksum type.
- The hex and the A2L of one build are a pair: patching values into the hex
  ([note 05](05_calibration_data_patching.md)) keeps the pair valid; rebuilding only
  one of them does not.

##### Timing of the post-link part

```mermaid
gantt
    title Post-link actions, wall clock from the performance log
    dateFormat HH:mm:ss
    axisFormat %H:%M
    section Hex
    hexgen 6 s            :h1, 14:58:01, 14:58:06
    section A2L
    ara2lgen 21 s         :a1, 14:58:06, 14:58:27
    adc 13 s              :a2, 14:58:27, 14:58:40
    a2lmerge 64 s         :a3, 14:58:40, 14:59:44
    a2lext1 and 2 38 s    :a4, 14:59:44, 15:00:22
    section exectarget
    icecdp 57 s           :e1, 15:00:22, 15:01:19
    hexmod 10 s           :e2, 15:01:19, 15:01:29
    hooks prep 5.8 min    :crit, e3, 15:01:29, 15:07:15
    section writeback
    write results 34 s    :w1, 15:07:15, 15:07:49
```
*Strictly sequential, about 9.8 minutes; the hooks preparation alone is 59 % of it.*

> [!WARNING]
> The end of the build is not the end of the release. A delivery usually needs more steps, for
> example a release test and a container for the flash tool. Which steps a project has, and in
> which order, is part of its release process.

#### 3. Worked Example
**Hand out a delivery.** Three people ask for files of the same build:

| Who | Gets | Check before handing out |
|---|---|---|
| Flash and vehicle team | `<project>.hex` | it is the released file; the block checksums are correct |
| Calibration engineer | `<project>.a2l` + `<project>.hex` | the EPK string in the A2L equals the one at `ADDR_EPK` in the hex |
| Developer debugging a reset | `<project>.elf` + map | same build: compare the ELF's EPK section with the hex |

A quick EPK check needs no tool: find the A2L's `ADDR_EPK`, read that many bytes at that
address from the hex (as in [note 01](01_hex_generation_and_cross_check.md)), compare with
the A2L's `EPK` string.

#### 4. Elsewhere

| Deliverable | Reference package | Open toolchain |
|---|---|---|
| Image | Intel HEX, merged and checksummed | `objcopy` + `srec_cat`; or a raw `.bin` with an MCUboot header |
| Description | A2L in four stages, final with hooks | A2L from `a2ltool` or a generator; one stage |
| Debug | ELF + map + Green Hills debugger files | ELF + map; DWARF for GDB |
| Container | not covered here | ASAM ODX-F flash container, or a vendor-specific package |
| Resource reports | separate models ([note 10](10_resource_model.md)) | `size`, map analysers, `bloaty`, `puncover` |

**Related**
- [Hex merge and checksums](06_hex_merge_and_checksums.md) · [Hooks preparation](07_hooks_preparation.md) · [Signature](08_signature.md) · [Resource model](10_resource_model.md)
- [From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md) · [Workspace folders](../../18_Package-Atlas/21_Workspace-Folders/README.md) (`_bin`)
- General: [XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md) · [Secure boot and firmware update](../../../../02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
