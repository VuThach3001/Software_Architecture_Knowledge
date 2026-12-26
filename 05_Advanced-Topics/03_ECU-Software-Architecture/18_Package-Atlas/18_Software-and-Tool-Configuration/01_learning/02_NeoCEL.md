---
id: atlas-software-and-tool-configuration-n-02-neocel
title: "NeoCEL — shared conversions, units and constants"
kind: package
packages: [NeoCEL, NeoCel, NeoCELPrj, NeoCELLCY]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.5.1" }
  code:
    - { package: NeoCEL, path: "NeoCEL/NeoCEL_Compu" }
    - { package: NeoCEL, path: "NeoCEL/NeoCEL_ArCompu" }
    - { package: NeoCEL, path: "NeoCEL/NeoCEL_Const" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCEL — shared conversions, units and constants

### Cue Column
- What turns a raw integer into a value with a unit?
- Why does the package hold the same conversions twice?
- Four packages have almost the same name. Which one do I open?
- Does a change here change the C code?

### Notes Section

#### 1. Essence
An ECU stores a physical value as a raw number. A **conversion method** says how to calculate the physical value: a factor, an
offset and a **unit**, or a table that gives each number a text. AUTOSAR calls it *CompuMethod*
(TPS_SoftwareComponentTemplate 5.5.1). If all components share one list, two components never use two names for the same resolution. General topic:
[Software Components and VFB](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCEL` is the common catalogue of conversions, units and a few shared constants. It holds descriptions only and no C code.

##### Position
Cluster *Software and Tool Configuration*. Component descriptions refer to it by name, and the tools read it in the build.

```mermaid
flowchart LR
  L["NeoCEL<br/>NeoParVar files"] --> D["Data stage"]
  R["NeoCEL<br/>ARXML files"] --> T["RTE generation"]
  C1["Legacy component<br/>description"] -->|"refers to a name"| L
  C2["AUTOSAR component<br/>description"] -->|"refers to a name"| R
  D --> A["A2L file"]
  T --> A
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class L,R cfg
  class C1,C2 app
  class D,T,A oth
```
*Two description formats, two copies of the catalogue. Both lead to the same readable value in the calibration tool.*

##### Folder tree
| Module folder | Content | Format |
|---|---|---|
| `NeoCEL_Compu` | Conversions with factor and offset, and the units | NeoParVar |
| `NeoCEL_CompuTxt` | Conversions from a number to a text | NeoParVar |
| `NeoCEL_ArCompu` | The conversions again, for AUTOSAR components | ARXML |
| `NeoCEL_ArCompuTxt` | The text conversions again | ARXML |
| `NeoCEL_Const` | Shared named constants | NeoParVar |

##### Files by role
Each folder holds one large description file, and no file has a second role. Open them with a search, not by scrolling. You need
the name of the conversion, and you find it in the description of the variable that uses it.

##### Configuration and generated output
There is no project value to set. The catalogue is a delivery from outside the project. Treat it as **read only**: a project adds its own
conversions in `NeoCELPrj` or in the component. The conversions produce no C code.
Those in use end up in the A2L file. The shared constants become macros in a header that the data stage writes into `_neogen`.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Out | Component descriptions | Names of conversions, units and constants |
| Out | Data stage and RTE generation | The definition behind each name |
| Out | Calibration tool, through the A2L file | Factor, offset, unit or text table |

**Four packages with a similar name**

| Package | Holds | Example of a question |
|---|---|---|
| `NeoCel` (cluster *Infrastructure*) | Base types, compiler keywords, MemMap | Which header defines `uint16`? |
| `NeoCEL` | Common conversions and units | What is the resolution of this temperature? |
| `NeoCELPrj` | The same for the project, with fixed constants, structure types and old basic headers | Where is this resolution constant defined? |
| `NeoCELLCY` | A small supplement | Where is this old lock name mapped? |

##### Scheduling
Does not apply. The package has no code.

##### AUTOSAR mapping
| AUTOSAR element | In the package |
|---|---|
| CompuMethod with a linear scale | `NeoCEL_ArCompu` |
| CompuMethod with a text table | `NeoCEL_ArCompuTxt` |
| Unit | in the conversion files. AUTOSAR also publishes its own list, see `NeoCel` |

> [!WARNING]
> A conversion does more than change how a value is **shown**. The data stage also uses it to turn physical constants and calibration
> values into raw numbers. So a changed factor can change data in the image, although nobody touched the C code of the component. The
> hand-written calculation in the component still expects the old resolution.

##### Related topics
- [Description Formats](../../../04_Description-Formats/README.md): NeoParVar and ARXML side by side
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): how large the catalogue is and how much of it is used
- [Post-Build](../../../07_Post-Build/README.md): the A2L file

#### 4. Elsewhere
On a CAN bus, a DBC file holds factor, offset and unit for each signal. It has the same idea, without a shared catalogue.

### Summary Section
<!-- Written by me, from memory, after practising. -->
