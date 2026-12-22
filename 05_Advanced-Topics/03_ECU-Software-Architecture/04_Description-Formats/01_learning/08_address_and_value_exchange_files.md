---
id: ecu-description-formats-n-08-address-and-value-exchange-files
title: Address and value exchange files
kind: concept
packages: [NeoConf, NeoTOOLCONF, NeoBootCtrl, configuration_output, generated_intermediates, binaries, root_files]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.4" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.7.4" }
  code:
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data/mapping_h_c.adx" }
    - { package: NeoConf, path: "NeoConf/ApplDatSet" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: root_files, path: "build.log" }
status: reviewed
---

# Cornell Notes

## Topic: Address and value exchange files

### Cue Column
- Why can an A2L generator not simply use the C symbol name to find an address?
- What are the three shapes of an `.adx` file, and which build step reads them?
- How many memory elements does the ELF-derived ADX hold, and of which categories?
- What is a DCM file, what do its German keywords mean, and what does the build do with one?
- How is an Intel HEX record built, and how do you find one calibration value in a 40 MB hex?
- Which public formats do the same jobs?

### Notes Section

#### 1. Essence
After the link, three questions remain for the calibration side. **Where** is each label in
memory? **Which values** should the flashed image hold? **What bytes** go to the flasher? Each
has its exchange format:

| Question | Package format | Public equivalent |
|---|---|---|
| Label → address | `.adx` (XML, vendor format) | ELF symbol table + DWARF, read by an A2L updater |
| Label → value | `.dcm` (DAMOS conservation format) | ASAM CDF 2.0 (`.cdfx`, XML) |
| Address → bytes | Intel HEX (`.hex`) | Intel HEX, Motorola S-record, raw binary |

The values of calibration parameters start as initial values in the descriptions
(TPS_SoftwareComponentTemplate 5.7.4 for the AUTOSAR side) and end up in the hex; a value file
lets a calibration engineer override them without touching the descriptions. AUTOSAR leaves all
three formats to the measurement and calibration domain (SWS_RTE 4.2.9.4).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant G as Generators (phase 1, data)
    participant L as Linker
    participant A as asap2.adc.greenhills
    participant M as asap2 merge / extension
    participant X as exectarget.icecdp
    G->>M: label maps (.adx: label → symbol)
    L->>A: ELF with symbols and debug info
    A->>A: ELF-derived _adc.adx (symbol → address, size, category)
    A->>M: addresses per symbol
    M->>M: join label → symbol → address, merge A2L parts
    M->>X: internal A2L
    L->>X: raw hex
    X->>X: check initial values against A2L limits, then patch values if a data set is named
```
*Label maps come from the generators, addresses from the ELF; the two meet in the merge. The patch step then works on A2L and hex together.*

##### ADX: three shapes
All `.adx` files have the root `ADDRESS-CALCULATOR`; the content differs:

- **Label → symbol** (`LABEL-NAME`, `MAP-LABEL-NAME`): which linker symbol holds an A2L label.
  The diagnostic generators write 15 of them into `_neoout` (for example `neodfc_auto.adx`, 4,197
  entries; `neodinh_fidview_auto.adx`, 69,494 entries; two are empty); the data stage writes
  `_neogen/neobuild/module/data/mapping_h_c.adx` (93,155 entries); the AUTOSAR side
  `_neogen/neobuild/module/asap2/ar_a2lgen_mapping.adx` (463). The A2L step's list `customer_adl.lst`
  names 16 such files. In an entry, `LABEL-NAME` is the name that the linker knows and
  `MAP-LABEL-NAME` the one that the A2L shows
  ([worked example](03_component_config_data_and_labels.md)).
- **Label → root symbol + offset** (`ROOT-OFFSET`): a label that is a member inside a larger
  structure. One customer file of this kind sits in the customer package
  (`NeoSwSCust/NeoSwSCust_Common/addressoffset_*.adx`, about 12 MB).
- **Symbol → address**: written from the ELF in `_neogen/neobuild/module/asap2`. `asap2.adc.greenhills`
  (13 s) writes `<project>_adc.adx`: 1,081,344 memory elements, each with `ABSOLUTE-ADDRESS`,
  `SIZE`, section-header index and a `CATEGORY` — data 854,714, arrays 70,128, structures 41,338,
  functions 30,517, plus 67,636 compiler-generated symbols. `asap2.a2lmerge` reads it with the
  label maps and writes `<project>.adx` (1,164,077 elements, 221,357 of them with a
  `MAP-LABEL-NAME`), which `exectarget.hexmod` reads later (stage file lists in `_neolog/neofw/debug`).

`asap2.a2lmerge` joins them: label → symbol → address. A label whose symbol was
removed by the linker or renamed by a generator has no address — a typical source of A2L
warnings.

##### DCM: values by name
Three `.dcm` files exist: `NeoConf/ApplDatSet/` holds a project data set (62 single values, 11
value blocks, 3 curves, 3 group curves, 2 axis distributions), and `NeoTOOLCONF/NeoMake` holds
two small ones. DCM keywords are
German: `FESTWERT` value, `FESTWERTEBLOCK` value block, `KENNLINIE` curve, `KENNFELD` map,
`GRUPPENKENNLINIE` curve with a shared axis, `STUETZSTELLENVERTEILUNG` axis points; each block
ends with `END`.

The consumer is `exectarget.icecdp` (57 s): `build.log` shows it loading the internal A2L (118,484
calibration parameters, 78,964 measurements) and the hex, checking every initial value in the
hex against the parameter's limits, and offering DCM patching options. A value outside its
limits gives a message in the log. The options of this build name no data set, so the step
compares and patches nothing ([Calibration data
patching](../../07_Post-Build/01_learning/05_calibration_data_patching.md)).

##### Intel HEX
The deliverable `_bin/neobuild/<project>.hex` (about 40 MB) has 516,352 records: 516,098 data records,
253 extended-linear-address records (type `04`: each sets the upper 16 bits of the address,
so the image touches 253 windows of 64 KiB) and one end-of-file record. Some packages build or
deliver a hex file of their own. `exectarget.hexmod` merges these pieces with the application
before checksums are added; `.hxt` files are templates for such pieces
([note 07](07_templates_and_module_metadata.md)). The Green Hills debugger
files next to the ELF (`.dla`, an archive of 6,576 members, and `.dnm`) are not exchange
formats for calibration (to verify their exact role).

#### 3. Worked Example
**Find a calibration value in the hex.** The A2L of [note 05](05_a2l.md) says `Demo_facGain` is a
`FLOAT32_IEEE` at `0x80001000`. A self-made hex excerpt:

```text
:0200000480007A
:081000000000A03F55030000B1
:00000001FF
```

1. `:02 0000 04 8000 7A` — type `04`, upper address `0x8000`. Checksum: the bytes 02+00+00+04+80+00
   sum to `0x86`; `0x100 − 0x86 = 0x7A`.
2. `:08 1000 00 …` — eight data bytes at `0x8000_1000`. Bytes `00 00 A0 3F` read little-endian
   are `0x3FA00000`, the float **1.25**. Bytes `55 03` at `0x8000_1004` are `0x0355` = 853; with a
   0.1-per-bit conversion that is 85.3.
3. `:00000001FF` ends the file.

The same value as a DCM entry (self-written):

```text
KONSERVIERUNG_FORMAT 2.0
FESTWERT Demo_facGain
   WERT 1.25
END
KENNLINIE Demo_facCor_CUR 3
   ST/X  -40.0  20.0  90.0
   WERT    1.10  1.00  0.95
END
```

A patch step reads the DCM, finds `Demo_facGain` in the A2L (address, record layout,
conversion), converts 1.25 into four bytes and writes them at `0x8000_1000` — then the checksums
must be recomputed, which is why patching comes before `hexmod`.

#### 4. Elsewhere

| Job | Reference package | Open tools |
|---|---|---|
| Addresses into A2L | `.adx` + `adc.greenhills` | `nm`/`pyelftools` + script, `a2ltool` (to verify) |
| Values by name | `.dcm` | ASAM CDF (`.cdfx`); DCM readers in calibration tools |
| Hex handling | `hexmod`, `.hxt` | `srec_cat`, `objcopy -O ihex`, Python `intelhex` |
| Checksums | build step | `srec_cat -crc32`, linker-generated CRC sections |

**Related**
- General: [XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md) · [Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)
- Specific: [Post-Build](../../07_Post-Build/README.md) (address calculation, calibration data patching, hex merge and checksums)
- This topic: [A2L](05_a2l.md) · [Component config data and labels](03_component_config_data_and_labels.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
