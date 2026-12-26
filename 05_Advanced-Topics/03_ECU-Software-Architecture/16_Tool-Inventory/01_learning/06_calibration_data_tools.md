---
id: ecu-tool-inventory-n-06-calibration-data-tools
title: Calibration data tools
kind: tool
packages: [NeoConf, NeoTOOLCONF, logs, binaries]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.9.1, 2.9.2" }
  code:
    - { package: NeoConf, path: "NeoConf/ApplDatSet" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/AGI" }
    - { package: logs, path: "_neolog/neobuild/All_Commands.log" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Calibration data tools

### Cue Column
- Which three files does a calibration engineer need from the build?
- Which file holds values by name and no addresses at all?
- At which point of a build can a data set come into the hex?
- How do you recognise a DCM file?
- Why can a data set survive a new software version?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["A2L<br/>names, addresses, scaling"] --> CT["Calibration tool"]
    H["Hex<br/>code and data"] --> CT
    CT <-->|"XCP"| E["ECU on the<br/>test bench"]
    CT --> D["Data set file<br/>values by name"]
    D --> P["Data set<br/>processor"]
    A --> P
    H --> P
    P --> N["Hex with<br/>new values"]
```
*The calibration tool works with the running ECU and saves a data set. A data set processor can write the same values into the hex of a build.*

**Calibration** means finding good values for the parameters of a finished program: factors,
curves and maps. The code does not change. Two kinds of tool take part.

| Tool | Where it runs | Goes in | Comes out |
|---|---|---|---|
| Calibration tool | At the test bench | A2L, hex, values from the running ECU | Measurements, a data set file |
| Data set processor | In the build | A2L, hex, data set files | A hex with the values of the data set |

Why does a build need the second one? The C code contains only start values. Values
from the test bench come later and more often than new code. A processor can put them into the
hex without a compiler run.

The methodology describes the activities from the creation of a calibration parameter to the
A2L file (TR_Methodology 2.9.1). It also asks for unique names, because the tools address each
parameter by its name (2.9.2). The transport to the ECU is covered in
[XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md).

#### 2. In the Reference Package

##### The chain around the data
| Step | Tool | When |
|---|---|---|
| Describe parameters | Editor of the workbench or the modelling tool | During function development |
| Check descriptions | Data validator, action `data.msrdatavalidate` | Data stage, before the compiler |
| Generate C data and the A2L template | Data generators, `data.data` and `data.msra2lgen` | Data stage |
| Add addresses, merge | Post-build tools, [note 07](07_post_build_tools.md) | After the link |
| Compare hex and A2L, or apply a data set | Data set processor, `exectarget.icecdp` | After the A2L is ready, 57 s |
| Calibrate | Calibration tool of the user, such as INCA | After delivery |

In the recorded build, the options of the data set processor name no data set. The step then only
compares the values in the hex with their description in the A2L. With a data set, the same tool
writes values. The last tool of the table is not part of the build. It uses what the build
delivers: the A2L and the hex.

##### The files that belong to calibration
- **DCM files.** They lie in `NeoConf/ApplDatSet` and `NeoTOOLCONF/NeoMake`, beside the other
  inputs of the project.
- **Interface templates.** `NeoTOOLCONF/AGI` has one folder for each way to reach the ECU's
  memory: XCP, the emulator interface ETK and two kinds of bypass. They end up in the A2L, so the
  calibration tool knows how to connect.

How the processor finds the bytes for a value is explained in
[Calibration data patching](../../07_Post-Build/01_learning/05_calibration_data_patching.md).

##### How to recognise the output
| File | Sign |
|---|---|
| DCM | Comment lines start with `*`. The first keyword line is `KONSERVIERUNG_FORMAT` with a version. Keywords are German |
| A2L | `ASAP2_VERSION` near the top, then `/begin PROJECT` |
| Patched hex | Not visible in the file itself. Compare it with the hex before the step |

The comment header of a DCM file is written by the calibration tool. It can name the tool, the
date, the project, the user and the source of the data.

> [!WARNING]
> A DCM file looks like a harmless text file, but its header can contain personal and project
> data. Clean the header before you share such a file outside the project.

##### Names instead of addresses
A DCM file has no addresses. This is its main strength. A new software version moves nearly
every parameter in memory, but the names stay. The processor looks up the new address in the new
A2L, and the old data set still fits. Values whose name has disappeared cannot be placed, so the
log of this step is worth reading after each software change.

#### 3. Worked Example
**From a text value to bytes.** The data set has one invented parameter, a gain without a unit:

```text
KONSERVIERUNG_FORMAT 2.0

FESTWERT MyFeat_facGain_C
   LANGNAME "Demo gain"
   EINHEIT_W "-"
   WERT 1.5
END
```

Assume that the A2L gives this information: address `0x00010040`, type unsigned 16 bit, little
endian, physical value = raw value × 0.001.

1. Raw value: 1.5 / 0.001 = 1,500.
2. In hexadecimal: 1,500 = `0x05DC`.
3. Little endian puts the low byte first: `DC` at `0x00010040` and `05` at `0x00010041`.
4. The next software version moves the parameter to `0x00010100`. The data set file stays the
   same. Only the A2L changes, and the same two bytes go to the new address.

A quick check in Python: `(1500).to_bytes(2, "little").hex()` returns `dc05`.

#### 4. Elsewhere
| Job | Commercial | Open | What is missing in the open choice |
|---|---|---|---|
| Measure and calibrate over XCP | ETAS INCA, Vector CANape | `pyXCP`, a Python XCP master (LGPL) | A library without the user interface of a calibration tool |
| Read and write DCM | the same tools | Python packages `dcmReader` and `python-dcm` | Tests with all object types are your task |
| Data set into hex | INCA | Own script with an A2L parser and `intelhex` | Maps, axes and all storage layouts must be coded |
| Edit A2L | ASAP2 editors of the vendors | `a2ltool`, `pya2l` | No graphical editor |

A good start for a hobby project is `a2ltool` for the description and `pyXCP` for the access.
Keep the values in a text file by name, exactly as DCM does.

**Related**
- [Post-build tools](07_post_build_tools.md) · [A2L](../../04_Description-Formats/01_learning/05_a2l.md) · [Address and value exchange files](../../04_Description-Formats/01_learning/08_address_and_value_exchange_files.md)
- General: [Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
