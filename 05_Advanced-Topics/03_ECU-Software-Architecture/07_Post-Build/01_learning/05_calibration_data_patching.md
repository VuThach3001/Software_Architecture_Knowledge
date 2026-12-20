---
id: ecu-post-build-n-05-calibration-data-patching
title: Calibration data patching
kind: flow
packages: [NeoTOOLCONF, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.9, 3.6.1.29" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2/opt" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/DamSev" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: Calibration data patching

### Cue Column
- Where can a calibration value in a flash image come from, and why patch instead of recompile?
- What does a patcher need from the A2L to write one value into a hex file?
- What does `exectarget.icecdp` read, and in which mode is it configured?
- What do the 32,076 and 504 messages of this step mean?
- Did this build change any byte of the hex? How can you tell?
- Why must every patch be followed by a checksum update?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    DS["Calibration dataset<br/>DCM, CDF or tool export"] --> P["Patcher"]
    A2L["A2L<br/>address, record layout,<br/>conversion, limits"] --> P
    HEX["Hex with initial values"] --> P
    P --> CHK{"limits ok?<br/>axes increasing?"}
    CHK -->|"yes"| W["write raw bytes<br/>at the A2L address"]
    CHK -->|"no"| REJ["value not written,<br/>message"]
    W --> OUT[("patched hex")]
    OUT --> CS["re-compute block checksums"]
```
*Patching writes values into the image after the build, guided entirely by the A2L; every rejected value stays at its compiled initial value.*

A calibration parameter has a value in the image from the start: the C initial value,
compiled and linked into a calibration data section. During development the
calibration engineer changes values in RAM through the calibration tool and saves them
as a **dataset**, for example in the public DCM text format or in ASAM CDF. Bringing a
dataset into a new software version by recompiling would mean editing C sources; instead
a patcher writes the values **into the hex file**, using only the A2L:
- the **address** of the object (from [address calculation](02_address_calculation.md));
- the **record layout**: how a curve or map is laid out (axis points first or values
  first, data types, byte order);
- the **conversion method** from physical to raw value;
- the **limits**, and for axes the rule that axis points rise strictly.

AUTOSAR's calibration overview describes the parameter side (TR_Methodology 2.9), and
the RTE chapter on calibration describes how the software accesses the values
(SWS_RTE 4.2.9.3). Patching the image is a tool step outside both.

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant B as build (exectarget)
    participant C as calibration data processor
    participant S as severity list
    participant A as _internal.a2l
    participant H as _linker.hex
    B->>C: start, mode "DCM to hex"
    C->>S: load severities
    C->>A: load: 118,484 parameters, 78,964 measurements (14 s)
    C->>H: load hex (1.5 s)
    C->>C: compare hex values with A2L (8 s)
    Note over C: 114,659 parameters valid in the hex<br/>32,076 axis messages, 504 limit messages
    C-->>B: error level 0, 57 s in total
```
*The step loads the internal A2L and the linker hex and checks every parameter's value in the hex against its A2L description.*

##### The action
`exectarget.icecdp` is the first action of the `exectarget` stage and takes 57 seconds.
Its options are in `_neogen/neobuild/module/asap2/opt/neoara2l_cdp.opt`:
- the A2L `_bin/neobuild/<project>_internal.a2l`, which still contains every object
  ([note 04](04_a2l_extension.md));
- the hex `_neogen/neobuild/module/build/<project>_linker.hex` ([note 01](01_hex_generation_and_cross_check.md));
- the mode **"DCM to hex"**;
- a severity list from `NeoTOOLCONF/ToolConfig/DamSev` that decides which message is an
  error and which a warning. The same list is signed, and its signature is verified
  when the data stage uses it (reports in `_neolog/neobuild/module/asap2`, see
  [note 08](08_signature.md));
- several features switched off: variant coding, dependent characteristics, patching in
  column direction for maps, project consistency validation.

##### What it found
| Check | Result |
|---|---|
| A2L objects loaded | 118,484 calibration parameters, 78,964 measurements, all valid in the A2L |
| Parameters valid in the hex | 114,659 |
| Axis points not strictly increasing | 32,076 messages (one per axis point) |
| Hex value outside the A2L limits, "not written" | 504 messages |
| Parameters with adaptive access, not written | 8 warnings |

The tool reports the axis and limit messages with error severity, yet it ends with error
level 0 and the build continues. The severity list is not what lets them pass: it has a
rule for only one other message of this tool, none for these two. Why the tool does not
turn them into a failing error level is not visible in the inputs (to verify). The
messages are in `_neolog/neobuild/module/asap2/neoara2l_cdp_tool.log` and `neoara2l_cdp_user.log`
(about 32,600 lines each); the counts and timings above are printed only to the build's
console log, `_neolog/silent_stdout.log`.

##### Was anything patched?
No dataset is passed to the tool in this build (the options name no DCM file), and the
evidence says the hex did not change:
- `_linker.hex` keeps the time stamp of the hex generation, more than two minutes
  before this step started;
- the hex merge copies it unchanged to `_src.hex`;
- the final hex differs from the linker hex only in the block header and trailer bytes
  that the hex merge writes ([note 06](06_hex_merge_and_checksums.md)).

So in this project the step works as a **consistency check of the compiled initial
values against the A2L**. Two small DCM files lie in `NeoTOOLCONF/NeoMake` (8 values and
1 value), but the build log never names them. The 8-value file is read by a helper
script in `NeoTOOLCONF/ToolConfig/NeoSwVerTools` that runs after the build: it does not patch
the hex but marks these parameters `READ_ONLY` in the final A2L, keeping a backup of the
unmarked file (no backup exists, so it was not run on this build). What uses the
1-value file is not visible (to verify). The build switch `GEN_DATA_HEX_FILE` is off as well, so no separate
data-only hex is produced.

> [!WARNING]
> "Not written" means the hex keeps its compiled value while the A2L says that value is
> illegal. A calibration tool will refuse to *store* that value again, and an engineer
> who reads it from the ECU sees a value outside the limits. Each of the 504 cases is a
> mismatch between the C initial value and the A2L limits worth fixing at the source.

#### 3. Worked Example
**Patch one value by hand.** A self-made parameter `Demo_fac_C`: `uint16`, little-endian,
at 0x2854_0410, conversion phys = raw / 16384, limits 0.0 … 1.0.

1. The dataset says 0.75. Raw value: 0.75 × 16384 = 12,288 = 0x3000. Within limits.
2. Little-endian bytes: `00 30`, at 0x2854_0410 and 0x2854_0411.
3. In the hex, the record covering 0x2854_0410 gets two new data bytes and a new record
   checksum ([note 01](01_hex_generation_and_cross_check.md)).
4. The block that contains the address now has a wrong block checksum: it must be
   re-computed ([note 06](06_hex_merge_and_checksums.md)), or the boot check fails.

**Reject one axis.** A curve's axis in the hex reads 0, 500, 500, 1,500. Point 2 is not
greater than point 1, so the axis is not strictly increasing; the tool reports it (one
message per offending point) and would not write a dataset curve onto that axis.

#### 4. Elsewhere

| Toolchain | Dataset format | Patch tool |
|---|---|---|
| Reference package | DCM | calibration data processor, mode "DCM to hex" |
| ETAS | DCM, CDF, PaCo | INCA: write a dataset into a hex and save as new hex |
| Vector | DCM, CDF, PAR | CANape: flash or save a hex with a dataset (to verify) |
| Open | DCM, CDF (ASAM) | own script: an A2L parser plus Python `intelhex` |

All of them depend on the same A2L facts, so an A2L that does not match the hex
byte-for-byte (see the EPK check in [note 09](09_final_deliverables.md)) makes patching
unsafe.

**Related**
- [A2L extension](04_a2l_extension.md) · [Hex merge and checksums](06_hex_merge_and_checksums.md) · [Final deliverables](09_final_deliverables.md)
- [Calibration and Measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md) · [Code Generation](../../05_Code-Generation/README.md) (calibration data code)
- General: [AUTOSAR measurement and calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md) · [XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
