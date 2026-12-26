---
id: ecu-end-to-end-flows-n-07-calibration-parameter-to-a2l-and-hex
title: Calibration parameter to A2L and hex
kind: flow
packages: [NeoInjSet, NeoTOOLCONF, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3" }
    - { release: R19-11, document: TR_Methodology, section: "2.9" }
  code:
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjSys_CorLib" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/data/_merged_dat.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/hexmod" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: Calibration parameter to A2L and hex

### Cue Column
- One parameter goes two ways through the build. Which way carries the value, and which one the meaning?
- Where do the two ways meet for the first time?
- Why does the A2L need the ELF file?
- The tool shows ten times too much, but the engine runs well. Which file is wrong?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  D["Description files<br/>name, type, value, limits"] --> C["C data<br/>raw numbers"]
  D --> T["A2L template<br/>meaning, no address"]
  C --> E["ELF<br/>address known"]
  E --> H["Hex<br/>bytes at addresses"]
  E --> A["A2L<br/>meaning and address"]
  T --> A
  A --> P["Tool shows<br/>a physical value"]
  H --> P
  classDef app fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class D app
  class C,T,E,H,A,P oth
```
*The value goes left, the meaning goes right. The address from the linker joins them.*

A calibration parameter starts as a description with a physical number. It ends as a few bytes in the hex file and as a text block
in the A2L file. The bytes alone mean nothing. The text alone has no value. Only the **pair** is useful.

AUTOSAR describes the same idea in its calibration overview (TR Methodology 2.9) and in the RTE support for
calibration (SWS RTE 4.2.9.3). The general note is
[measurement and calibration support](../../../../02_Software/19_AUTOSAR/04_RTE/01_learning/08_measurement_and_calibration_support.md).
The parts are in [description formats](../../04_Description-Formats/README.md) and
[post-build](../../07_Post-Build/README.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
  participant D as Description files
  participant G as Data generator
  participant L as Compiler and linker
  participant A as A2L steps
  participant X as Hex steps
  participant T as Tool
  D->>G: name, type, scaling, start value
  G->>L: C data and header
  G->>A: A2L template without addresses
  L->>A: ELF with the address of the symbol
  L->>X: ELF with the bytes
  A->>A: put the address into the template, merge
  X->>X: check or patch data, merge the parts
  A->>T: A2L file
  X->>T: hex file
```
*Two files leave the build. They fit together only if they come from the same ELF.*

##### The step table

"Task and core" have no meaning here, because all this happens in the build. The table names the build stage instead.

| # | Stage | File | The parameter here | What starts the next step |
|---|---|---|---|---|
| 1 | Component | `..._neoparvar.xml` | Name, type, size, scaling, limits, link to the text | Build |
| 2 | Component or project | `..._confdata.xml` | Start value as a physical number | Build |
| 3 | Data preparation | One data model of all parameters | Name with value, checked | Same step |
| 4 | C generation | `<component>_dat.h`, `_merged_dat.c` | Raw numbers in a structure, one structure per group | Compiler |
| 5 | A2L generation | A2L template | Text block with a **placeholder** for the address | ELF is ready |
| 6 | Link | `.elf` in `_bin/neobuild` | Bytes at a fixed address, and a symbol | Two readers |
| 7 | A2L address step | Address table, then merged A2L | Text block with the address | A2L extensions |
| 8 | Hex generation | Hex file of the linker | The same bytes as text records | Data patching |
| 9 | Data step | Checked hex, or changed hex if a dataset is given | The same bytes, or those of the dataset | Hex merge |
| 10 | Delivery | `.hex` and `.a2l` in `_bin/neobuild` | The pair | Flash and tool |

##### Hand-over 1: one description, two generators

Steps 4 and 5 read the same prepared data. This is the reason why the structure in C and the text in the A2L agree. A person who edits only one of
the outputs breaks this. The next build repairs it and removes the change.

##### Hand-over 2: physical to raw

Step 4 uses the scaling. From here on, the number in C has no unit. The code of the function works with raw numbers, so it must
know the same scaling. The generated header helps with macros and types.

##### Hand-over 3: the address

Before the link nobody knows the address. The template has a gap there. After the link a tool reads the symbols from the ELF and
writes an address table. A second step fills the gaps. The template file (`*.a2ltpl`) of this build has 94,877
`CHARACTERISTIC` blocks.

A parameter in a group has no symbol of its own. Its address is the address of the structure plus an offset. The generator knows the
structure, so it can write this down.

##### Hand-over 4: the dataset

The start value from step 2 is only the first proposal. With a dataset, step 9 writes other values into the finished hex, without
a new compiler run. It uses the A2L to find the address and the scaling. Then **the value in the C file and the value in the
delivered hex differ**, and both are correct. If a build names no dataset, step 9 only checks the values and changes nothing.

##### In the ECU

The function reads the parameter through a pointer to its group. How an engineer works with such values is in
[calibration and measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md).

##### Where would I look?

| Symptom | First place |
|---|---|
| Name is missing in the tool | Description file, then the template, then the log of the merge |
| Value wrong by a fixed factor | Scaling: is the A2L from the same build? |
| Value looks random | Address: hex and A2L are not a pair |
| Value is the old one | Order: description, then dataset. The later one wins |
| Tool right, function wrong | Does the function use this parameter? Check the configuration of the component |
| C file and hex differ | Normal if step 9 had a dataset |

#### 3. Worked Example

The curve is the temperature correction of [note 01](01_sensor_to_actuator.md). The name `Demo_facEng_CUR`, the scaling and the address
are **invented**.

| Point | Temperature | Factor |
|---|---|---|
| 0 | 20 °C | 1 |
| 1 | 100 °C | 0 |

**Physical to raw.** The axis has 0.1 °C per bit, the values have 0.001 per bit.

- axis: 20 ÷ 0.1 = 200, 100 ÷ 0.1 = 1,000
- values: 1 ÷ 0.001 = 1,000, 0 ÷ 0.001 = 0

**Raw to bytes.** The structure holds the number of points, the axis and the values, each as a 16-bit number. The low byte comes first.

| Offset | Content | Raw | Bytes |
|---|---|---|---|
| 0 | Number of points | 2 | `02 00` |
| 2 | Axis | 200, 1000 | `C8 00 E8 03` |
| 6 | Values | 1000, 0 | `E8 03 00 00` |

The sum is 2 + 4 + 4 = 10 bytes. The linker puts them at `0x90042B00`. In the hex file they are one line of data, and the A2L says
"a curve at `0x90042B00`, with this layout and this scaling".

**The way back in the tool.** The tool reads the last value at offset 8, that is `0x90042B08`. It gets 0 and shows 0 × 0.001 = 0.

**Use in the function.** At 80 °C the raw input is 800.

$$1000 + \frac{800 - 200}{1000 - 200} \times (0 - 1000) = 250 \quad\Rightarrow\quad 250 \times 0.001 = 0.25$$

The pilot quantity is 3 + 0.25 × 4 = 4 mg, as in note 01.

**A new dataset.** The engineer changes the last value from 0 to 0.2. The raw value is 0.2 ÷ 0.001 = 200. Exactly one byte changes: at `0x90042B08` the
hex has `C8 00` instead of `00 00`. At 80 °C the result is 1000 + 0.75 × (200 − 1000) = 400, so 0.4. The pilot quantity becomes 3 + 0.4 × 4 = 4.6 mg.
The C file still says 0.

**The wrong A2L.** An older A2L has the scaling 0.01 per bit. The tool shows 250 × 0.01 = 2.5 for the same bytes, ten times too much. The
hex is right, and the ECU works correctly. Only the display is wrong. If the engineer now "corrects" the value, the ECU becomes wrong too.

#### 4. Elsewhere

In an AUTOSAR component a parameter is a port or an internal parameter of the component. The RTE generator writes a description for the A2L tool
(McSupportData), and a separate tool makes the A2L. A small project may write the A2L by hand and let a tool update only the addresses after each link.

**Related**
- [A2L parts and merge](../../07_Post-Build/01_learning/03_a2l_parts_and_merge.md)
- [Calibration data patching](../../07_Post-Build/01_learning/05_calibration_data_patching.md)
- [Final deliverables](../../07_Post-Build/01_learning/09_final_deliverables.md)
- [Calibration and measurement data code](../../05_Code-Generation/01_learning/06_calibration_and_measurement_data_code.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
