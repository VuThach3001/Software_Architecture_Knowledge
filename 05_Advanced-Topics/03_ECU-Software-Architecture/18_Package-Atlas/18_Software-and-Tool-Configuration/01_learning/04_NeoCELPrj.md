---
id: atlas-software-and-tool-configuration-n-04-neocelprj
title: "NeoCELPrj — project elements and the old basic headers"
kind: package
packages: [NeoCELPrj, NeoCEL, NeoCel, NeoCELLCY, NeoConf, NeoGConf]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.5.1" }
  code:
    - { package: NeoCELPrj, path: "NeoCELPrj/NeoCELPrj_Hdr/std_type.h" }
    - { package: NeoCELPrj, path: "NeoCELPrj/CommonNeoCELPrj" }
    - { package: NeoCELPrj, path: "NeoCELPrj/Conversion_NeoCELPrj" }
    - { package: NeoConf, path: "NeoConf/Common" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCELPrj — project elements and the old basic headers

### Cue Column
- Which types does an older component know without an AUTOSAR include?
- A constant ends in `_RES`. Is it a build switch?
- In which order do I search for a conversion?
- Which header chain stands behind one `#include` of the common project header?

### Notes Section

#### 1. Essence
Software that is older than AUTOSAR has its own base types, limits and macros. When such code moves to an AUTOSAR platform, the project
rarely renames everything. It defines the old names on top of the standard ones. Shared constants and structure
types have the same history. General topic for the standard side:
[BSW General](../../../../../02_Software/19_AUTOSAR/05_BSW-General/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCELPrj` extends the common catalogue `NeoCEL` with elements that belong to a project or a family of projects. In
addition, it holds the basic headers that older components include. So it is part catalogue and part C headers.

##### Position
Cluster *Software and Tool Configuration*. It lies above `NeoCel` (base types) and beside `NeoCEL` (common conversions).

```mermaid
flowchart TB
  C["Older component"] --> P["common.h in<br/>NeoConf/Common"]
  P --> K["Common header in<br/>CommonNeoCELPrj"]
  K --> S["std_type.h in<br/>NeoCELPrj_Hdr"]
  K --> L["Lock names in<br/>NeoCELLCY"]
  K --> V["Structure types,<br/>constants"]
  S --> T["Std_Types.h<br/>from NeoCel"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef std fill:#d9f2d9,color:#193c2c
  class C app
  class P,K,S,L,V cfg
  class T std
```
*One include in an old component opens this whole chain. The AUTOSAR types are at the bottom.*

##### Folder tree
The package has 17 module folders. They form five groups:

| Group | Content | Form |
|---|---|---|
| Basic headers, `NeoCELPrj_Hdr` | Older type names and limits, compiler pragmas, bit macros | C headers |
| Common header, `CommonNeoCELPrj` | Collects types, structures, constants and lock names in one include | C header |
| Conversions, `Conversion_NeoCELPrj` and others | More conversions and units | NeoParVar |
| Fixed constants | Resolutions, their reciprocals, limits | NeoParVar |
| Structure types | Shared structures, for example the parameter sets of filters and controllers | NeoParVar |

Inside a group, the folders are sorted by the circle of users: everybody, several projects, or one group of projects.

##### Files by role
The end of a constant's name tells its role: `_RES` for a resolution, `_REV` for its reciprocal, `_MAX` and `_MIN` for limits. These
are **facts for calculations**, not switches. Constants that switch a function on or off at build time are in `NeoGConf`.

##### Configuration and generated output
- The package has no values in `NeoConf`. The project header `NeoConf/Common/common.h` is the usual entrance to it.
- A short build list inside the package tells the tools which files define constants, and which of them are global.
- The data stage writes headers for the constants and structure types. C code includes these generated headers.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Older components | Types, limits, macros through the common header |
| In | Component descriptions | Names of conversions, constants and structure types |
| Out | `NeoCel` | `Std_Types.h`, the real base types |
| Out | `NeoCELLCY` | Older lock names |

**Search order for a conversion:** first the description of the component itself, then `NeoCEL`, then `NeoCELPrj`.

> [!WARNING]
> The common header reaches almost all older components. One changed line in it means that nearly everything is compiled again.

##### Scheduling
Does not apply. The package has no processes.

##### AUTOSAR mapping
| Content | AUTOSAR counterpart |
|---|---|
| Older type names | Platform types and standard types |
| Conversions and units | CompuMethod and Unit (TPS_SoftwareComponentTemplate 5.5.1) |
| Structure types | Implementation data types |
| Fixed constants | System constants, or constants in a component description |

##### Related topics
- [NeoCEL](02_NeoCEL.md): the common catalogue, and the four similar names in one table
- [NeoGConf](06_NeoGConf.md): the constants that select variants
- [Infrastructure](../../12_Infrastructure/README.md): the cluster of `NeoCel`
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): catalogues of the platform

#### 4. Elsewhere
Many C projects from the time before C99 have a header with their own integer types. Today it maps them to `stdint.h`.

### Summary Section
<!-- Written by me, from memory, after practising. -->
