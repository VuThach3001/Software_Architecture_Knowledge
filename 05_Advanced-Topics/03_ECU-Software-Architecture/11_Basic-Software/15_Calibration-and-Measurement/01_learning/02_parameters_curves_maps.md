---
id: ecu-bsw-calibration-and-measurement-n-02-parameters-curves-maps
title: Parameters, curves and maps
kind: concept
packages: [NeoCalSup, generated_intermediates, NeoSrvLibs, NeoSrvPT, binaries]
sources:
  spec:
    - { release: R19-11, document: SWS_IFXLibrary, section: "8.5.2, 8.5.3.1, 8.5.3.2" }
    - { release: R19-11, document: TR_AIMeasurementCalibrationDiagnostics, section: "4, 6.2" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Redirect.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/data/_merged_dat.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX/neosrvx_autosar.h" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Ifx/Ifx_Ipo_Inl.h" }
    - { package: binaries, path: "_bin/neobuild" }
status: reviewed
---

# Cornell Notes

## Topic: Parameters, curves and maps

### Cue Column
- What lies in memory first: the values or the axes?
- How does the index of a map cell follow from x and y?
- Why can the pointer to a parameter group not redirect it here?
- When does a map store no axis of its own?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  V["Value<br/>one number"] --> A["Application code"]
  C["Curve<br/>one axis, one row"] -->|"interpolate in x"| A
  M["Map<br/>two axes, a grid"] -->|"interpolate in x and y"| A
  classDef app fill:#cfe8ff,color:#17324d
  classDef ecu fill:#d9f2d9,color:#193c2c
  class A app
  class V,C,M ecu
```
*A curve or a map stores a few points. The code calculates everything in between.*

A **value** is one constant. A **curve** gives an output for one input, a **map** for two. Both
store only support points. Interpolation fills the gaps, so changing one cell also changes the
results around it.

The A2L file tells the tool how to read the bytes. Its **record layout** lists the order of the
parts: number of points, axis points, values. Without the right record layout a tool would show
an axis point as a torque.

AUTOSAR defines the interpolation routines and matching layouts in the IFX library. A second AUTOSAR
document describes display names that are unique in the whole ECU, because some calibration tools and
exchange formats need one common name space.

#### 2. In the Reference Package

The delivered A2L file describes 113,534 characteristics. I counted the type of each one with a script:

| Type | Count | Meaning |
|---|---:|---|
| `VALUE` | 48,600 | one number |
| `VAL_BLK` | 41,256 | a row of numbers without an axis |
| `MAP` | 14,001 | two axes |
| `CURVE` | 9,654 | one axis |
| `ASCII` | 23 | text |

Curves and maps together need 9,654 + 2 × 14,001 = 37,656 axes. Most of them are part of the object
itself: 36,344 are standard axes. Another 944 refer to one of 217 **shared axis** objects. The last
368 are **fixed axes**: the points follow from a rule and need no memory.

##### Two layouts for the same kind of map

The build merges parts from several code generators. They do not agree on the order of the parts:

| Order in memory | Maps |
|---|---:|
| count x, count y, axis x, axis y, values | 7,494 |
| count x, axis x, count y, axis y, values | 5,962 |
| values only, axes stored elsewhere or fixed | 545 |

The first order is the one that the IFX library defines for its maps. The software never notices the
difference, because each generator also emits the matching access code. A tool must follow the record
layout of each single map. This is also true for the values: in 13,984 maps all values of one x point
lie side by side, in the other 17 all values of one y point do.

##### From the name to the bytes

```mermaid
flowchart LR
  N["Name of the map<br/>in the C code"] -->|"macro"| P["Pointer<br/>constant, in application flash"]
  P --> G["Parameter group<br/>in a data-set area of the flash"]
  G --> F["Interpolation routine"]
  F --> R["Result"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  class N,R app
  class F svc
  class P,G ecu
```
*The code reads a parameter through a pointer. The pointer itself is a constant.*

The parameters of a unit form one structure, the **group**. A header hides the access behind a macro
with the name of the parameter. A second macro with the ending `_Get` calls the interpolation with the right
addresses. So the application writes one short call and knows nothing about the layout.

A pointer between the code and the group looks like a door for calibration: change the pointer, and
the code reads a RAM copy. The RTE specification describes such pointer methods. The linked image shows
that the package works in another way (short version in the note on the
[data stage](../../../05_Code-Generation/01_learning/06_calibration_and_measurement_data_code.md)). I matched the
symbol names in the linker map with a script:

- There are 2,282 pairs of pointer and group.
- All 2,282 pointers lie in application flash. The software cannot change them at run time.
- All 2,282 groups lie in the data-set areas of the flash.
- The software redirection in `neo_Dme` has a place for a pointer method, but it is empty.

So the pointers only organise the access. The redirection happens later, in hardware, when the
address is already on its way to the memory. Note 04 shows it.

> [!NOTE]
> 1,351 of the pairs come from the merged data file. The others are in units with their own data code.

#### 3. Worked Example

All numbers are invented. `Demo_trqLim_MAP` uses the first layout with `sint16` elements.

- Speed axis: 0.5 rpm per bit. Points 1,000, 2,000, 3,000 and 4,000 rpm are stored as 2000, 4000, 6000 and 8000.
- Temperature axis: 0.1 °C per bit. Points 0, 40 and 90 °C are stored as 0, 400 and 900.
- Values: 0.1 Nm per bit.

| Nm | 0 °C | 40 °C | 90 °C |
|---|---:|---:|---:|
| 1,000 rpm | 100 | 110 | 105 |
| 2,000 rpm | 160 | 180 | 170 |
| 3,000 rpm | 200 | **220** | 210 |
| 4,000 rpm | 180 | 200 | 190 |

**Size.** 2 counts + 4 + 3 axis points + 12 values = 21 elements. 21 × 2 bytes = 42 bytes.

**Address of the bold cell.** The map starts at the invented address 0x9004_2A30.

1. Nine elements lie before the values: 9 × 2 = 18 bytes = 0x12. The values start at 0x9004_2A42.
2. The index is x index × number of y points + y index = 2 × 3 + 1 = 7.
3. The cell is at 0x9004_2A42 + 7 × 2 = 0x9004_2A50.

**Result at 2,500 rpm and 65 °C.** Both inputs lie in the middle between two points:
(2,500 − 2,000) / 1,000 = 0.5 and (65 − 40) / 50 = 0.5.

- At 2,000 rpm: 180 + 0.5 × (170 − 180) = 175 Nm.
- At 3,000 rpm: 220 + 0.5 × (210 − 220) = 215 Nm.
- Between them: 175 + 0.5 × (215 − 175) = **195 Nm**.

The bold cell has the weight 0.5 × 0.5 = 0.25. Raising it by 20 Nm therefore raises the result by
5 Nm, not by 20.

#### 4. Elsewhere

A desktop simulation uses the same idea under the name lookup table. It usually stores physical
values as floating point and needs no conversion. A neural network is another alternative: it
replaces the grid by weights. Then no single number has a meaning that an engineer can tune by hand.

**Related**

- [Data stage](../../../05_Code-Generation/01_learning/06_calibration_and_measurement_data_code.md): where the structures and headers come from.
- [A2L parts and merge](../../../07_Post-Build/01_learning/03_a2l_parts_and_merge.md): how the description grows.
- [Overlay RAM and data sets](04_overlay_ram_and_data_sets.md): what happens to the address 0x9004_2A50.
- [Measurement and Calibration](../../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md): parameters in AUTOSAR components.

### Summary Section

<!-- Written by me, from memory, after practising. -->
