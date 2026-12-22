---
id: ecu-integration-recipes-n-08-add-a-calibration-parameter
title: Add a calibration parameter
kind: recipe
packages: [NeoElDev, NeoTOOLCONF, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "2.2" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3" }
  code:
    - { package: NeoElDev, path: "NeoElDev/NeoBattU_DD" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/axispoints.lst" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/data/_merged_dat.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
    - { package: logs, path: "_neolog/neobuild/module/data/ice_user.log" }
status: draft
---

# Cornell Notes

## Topic: Add a calibration parameter

### Cue Column
- Why is `const` in the C file not the right way to add a parameter?
- Which two parts of the data description belong to one parameter?
- Who decides how many support points a curve has in the image?
- Which file shows the start value that the compiler gets?
- What does the calibration tool need to show the parameter?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  D["Data description<br/>name, unit, limits, start value"] --> H["Header<br/>for the C code"]
  D --> C["Data in C<br/>for the flash"]
  D --> A["A2L entry<br/>for the tool"]
  H --> E["ECU"]
  C --> E
  A --> T["Calibration tool"]
  T -->|"reads and writes"| E
  classDef app fill:#cfe8ff,color:#17324d
  classDef drv fill:#fff3b0,color:#4a4010
  class D,H,C,E app
  class A,T drv
```
*One description feeds the code and the tool. So both always speak about the same bytes.*

A **calibration parameter** is a constant for the software and a variable for the engineer at the test bench. A **curve**
gives an output for one input, a **map** for two. AUTOSAR describes parameters
in the software component template (TPS_SoftwareComponentTemplate 2.2), and the RTE can create the memory for them
(SWS_RTE 4.2.9.3).

General topic: [Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md).

#### 2. In the Reference Package

The recipe follows a value and a curve of `NeoElDev/NeoBattU_DD` from the description to the A2L file. How parameters are
stored and changed at run time is in
[Calibration and Measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md).

##### What you need first

- The unit and the resolution. Look for a conversion method that already exists.
- Limits that make physical sense. The tool will use them to stop wrong inputs.
- A safe start value. The software runs with it until somebody calibrates it.
- For a curve: the input variable and the number of support points.

##### The steps

| # | File | Change | Check |
|---|---|---|---|
| 1 | `fandemo_neoparvar.xml` | Describe the parameter: name, description, category, type, conversion, limits. List it in the elements of the component. For a curve also describe the axis | No message for this name in the log of the data stage |
| 2 | Same file, *instance* part | Add the start value in physical units | The value is in `_merged_dat.c` |
| 3 | `fandemo.c` | Use the parameter by its name. For a curve, call the interpolation | It compiles, because `fandemo_dat.h` declares it |
| 4 | `NeoTOOLCONF/NeoMake/axispoints.lst` | Only for curves and maps: check if the project sets the number of support points | The message "axis points changed" in `ice_user.log`, or no message |
| 5 | – | Build | Header, data and A2L entry exist |
| 6 | Calibration data | Hand over name, meaning and start value to the calibration engineer | The parameter is in the data set |

**Step 1 and step 2 are separate parts of one file.** The first part says *what* the parameter is. The
second says *which value* the component suggests.

**Step 3 needs no address and no pointer.** The generated header turns the name into an access to a
structure. All parameters of the component are together in this structure.

**Step 4 has two levels.** The number of points in the description comes from a system constant of the component or of
the project. After this, one central list can change it for each curve (one number) and each map (two numbers), to save
memory. The list has about 11,000 entries. The data stage applies them and writes an information for each axis.

##### What is generated

| Output | Content |
|---|---|
| `fandemo_dat.h` | Structure type, access macros, and for a curve a macro with the interpolation call |
| `_merged_dat.c` | The start values of all components, as internal integers |
| Delivered A2L file | A `CHARACTERISTIC` with address, conversion and limits, and an entry in the `FUNCTION` of the component |

##### Verify from the end

1. **A2L.** Search the name. No entry means that the tool will never show the parameter.
2. **Function group.** Check that the A2L function `FanDemo` lists the parameter. Engineers search by function.
3. **Value.** Find the parameter in `_merged_dat.c` and convert the integer back to the physical value. This is the start
   value that the compiler gets. The component file shows only what the author suggested.
4. **Tool.** Change the value on the running ECU and watch a variable that depends on it.

In the example, the constants arrive unchanged, only converted. The curve has fewer support points in the image
than in its description, because the central list says so. The remaining points are a selection of the
described ones.

##### What to check

| Check | Why | Where |
|---|---|---|
| The value is described and not only a `const` in the C file | The tool knows only described parameters | A2L file |
| The number of support points | It decides the shape between the points | `ice_user.log`, and the first number of the curve in `_merged_dat.c` |
| Nobody edits `_merged_dat.c` | The next build writes it again | Change the start value in the description |

#### 3. Worked Example

`FanDemo` gets a curve for the fan duty in place of the fixed 100 % and 30 %. All names and numbers are
invented.

| Coolant temperature | 60 °C | 70 °C | 80 °C | 90 °C | 100 °C |
|---|---:|---:|---:|---:|---:|
| Duty, as described | 20 % | 22 % | 30 % | 70 % | 100 % |

Temperature has a resolution of 0.1 °C per bit, duty 0.5 % per bit.

**Raw values.** 90 °C becomes 90 / 0.1 = 900. A duty of 70 % becomes 70 / 0.5 = 140.

**Size.** The curve stores the number of points, the axis and the values, each with 2 bytes: 1 + 5 + 5 = 11 elements,
11 × 2 = **22 bytes**.

**The surprise.** At 90 °C, the measured duty is 65 %, not 70 %. The author checks the code and finds
nothing. The integer data shows the reason. The first number is 3, not 5:

| Coolant temperature | 60 °C | 80 °C | 100 °C |
|---|---:|---:|---:|
| Duty in the image | 20 % | 30 % | 100 % |

1. The central list contains the line `FanDemo_rDuty_CUR, 3`.
2. The data stage has kept three of the five points.
3. At 90 °C the software interpolates between 80 °C and 100 °C: 30 + (100 − 30) × 10 / 20 = **65 %**.

The software is correct, and the data is what the project asked for. The author now has two choices. Three
better points can describe the curve well enough. Or the project sets the number in the list back to 5. This
costs 4 more elements, which are 8 bytes.

#### 4. Elsewhere

| Question | Reference package | AUTOSAR component | Small project |
|---|---|---|---|
| Description | XML data description | Parameter interface or internal parameter | Comment or pragma in the C file |
| Access in C | Name, through a macro | `Rte_Prm` or `Rte_CData` | Variable name |
| A2L entry | From the same data model | From the support data of the RTE | A tool reads the ELF file |
| Memory | Structure per component | Structure or single objects from the RTE | One section |

A tool that builds the A2L from the ELF file needs almost no description. But an ELF file has no units and no
limits, so somebody must add them in another place.

**Related**
- [Parameter and variable description](../../04_Description-Formats/01_learning/02_parameter_variable_description.md) · [A2L](../../04_Description-Formats/01_learning/05_a2l.md)
- [Calibration and measurement data code](../../05_Code-Generation/01_learning/06_calibration_and_measurement_data_code.md) · [Calibration data patching](../../07_Post-Build/01_learning/05_calibration_data_patching.md)
- Next: [Add a task or raster](09_add_a_task_or_raster.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
