---
id: ecu-post-build-n-05-calibration-data-patching
title: Calibration data patching
kind: flow
packages: [generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.9, 3.6.1.29" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2/opt" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: Calibration data patching

### Cue Column
- Where can a calibration value in a flash image come from, and why patch instead of recompile?
- What does a patcher need from the A2L to write one value into a hex file?
- What does `exectarget.icecdp` read, and in which mode is it configured?
- Which two properties of a value can be checked with the A2L alone?
- How can you tell whether a step changed any byte of the hex?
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
    participant A as _internal.a2l
    participant H as _linker.hex
    B->>C: start, mode "DCM to hex"
    C->>A: load: 118,484 parameters, 78,964 measurements (14 s)
    C->>H: load hex (1.5 s)
    C->>C: compare hex values with A2L (8 s)
    Note over C: value inside the limits?<br/>axis points in rising order?
    C-->>B: messages in the log, 57 s in total
```
*The step loads the internal A2L and the linker hex and compares the values in the hex with their A2L description.*

##### The action
`exectarget.icecdp` is the first action of the `exectarget` stage and takes 57 seconds.
Its options are in `_neogen/neobuild/module/asap2/opt/neoara2l_cdp.opt`:
- the A2L `_bin/neobuild/<project>_internal.a2l` from the first extension run
  ([note 04](04_a2l_extension.md));
- the hex `_neogen/neobuild/module/build/<project>_linker.hex` ([note 01](01_hex_generation_and_cross_check.md));
- the mode **"DCM to hex"**;
- settings for special cases (such as variant coding) and a rule file that gives a weight to
  each kind of message.

##### Which questions the check can answer
The A2L alone is enough for two questions about a value:

| Question | A2L information | What a "no" usually means |
|---|---|---|
| Is the value inside its limits? | lower and upper limit | the C initial value and the limits come from different sources, or one was changed alone |
| Do the axis points rise? | record layout, number of points | a placeholder axis (all points equal) was never filled, or two points were swapped |

It cannot answer whether a value is *good*. A torque limit of 0 Nm is inside its limits and
still useless. This needs a person who knows the function.

Each message belongs to one of three groups: harmless (an unused placeholder), wrong
description (correct the limits), or wrong value (correct the value). It helps to sort them at
the source, because the same message returns with every build. The project decides which
messages count as errors. The messages are in `_neolog/neobuild/module/asap2`.

##### Is anything patched?
The options of this build name no dataset, so there is nothing to write. The content agrees
with this:
- `_linker.hex` keeps the time stamp of the hex generation, more than two minutes
  before this step started;
- the hex merge copies it unchanged to `_src.hex`.

So in this build the step works as a **consistency check of the compiled initial values
against the A2L**. The mode name shows its other use: with a dataset, the tool writes values
into the hex.

> [!TIP]
> The time stamp is a hint, the content is the proof. A tool can rewrite a file with the same
> bytes. Compare the bytes per address, as in [note 01](01_hex_generation_and_cross_check.md).

#### 3. Worked Example
**Patch one value by hand.** All values are invented. A parameter `Demo_fac_C`: `uint16`, little-endian,
at 0x0004_0410, conversion phys = raw / 16384, limits 0.0 … 1.0.

1. The dataset says 0.75. Raw value: 0.75 × 16384 = 12,288 = 0x3000. Within limits.
2. Little-endian bytes: `00 30`, at 0x0004_0410 and 0x0004_0411.
3. In the hex, the record covering 0x0004_0410 gets two new data bytes and a new record
   checksum ([note 01](01_hex_generation_and_cross_check.md)).
4. The block that contains the address now has a wrong block checksum: it must be
   re-computed ([note 06](06_hex_merge_and_checksums.md)), or block and checksum no
   longer match.

**Reject one axis.** A curve's axis in the hex reads 0, 500, 500, 1,500. The third point
is not greater than the second, so the axis is not strictly increasing. This matters at run time: the
interpolation divides by the distance of two neighbouring points, and here the distance is 0.
A patcher should reject such an axis as a whole, because its points only make sense together.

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
