---
id: atlas-infrastructure-n-05-neocel
title: "NeoCel — base types, compiler abstraction and memory mapping"
kind: package
packages: [NeoCel, NeoCEL, NeoCELPrj, NeoConf, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_PlatformTypes, section: "8.2" }
    - { release: R19-11, document: SWS_StandardTypes, section: "8.1.1, 8.2" }
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "8.2" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.2" }
  code:
    - { package: NeoCel, path: "NeoCel/Platform", symbols: [Platform_AddOn_Types.h] }
    - { package: NeoCel, path: "NeoCel/Compiler" }
    - { package: NeoCel, path: "NeoCel/MemMap" }
    - { package: NeoCel, path: "NeoCel/EcuC" }
    - { package: NeoCel, path: "NeoCel/neo_ArxmlGen" }
    - { package: NeoConf, path: "NeoConf/NeoCel_NeoConf" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCel — base types, compiler abstraction and memory mapping

### Cue Column
- Where does `uint16` come from, and why is there no `Platform_Types.h` in the package?
- Which folder decides how a section keyword becomes a pragma?
- How do I tell `NeoCel` and `NeoCEL` apart?
- Which module holds settings that belong to no single BSW module?
- Which part of a base header may a project change?

### Notes Section

#### 1. Essence
AUTOSAR code must compile on many chips and with many compilers. A few base headers hide the
differences: `Platform_Types.h` (size of the basic types), `Std_Types.h` (common return type),
`Compiler.h` (keywords and pointer macros) and the MemMap headers (placement of code and data).
General topic: [BSW General](../../../../../02_Software/19_AUTOSAR/05_BSW-General/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCel` provides this base layer. It holds almost no finished header. It holds the **templates**
from which the build generates the headers for the chosen chip, compiler and AUTOSAR release. It
also contains elements that descriptions share, such as memory classes and units.

##### Position
Cluster *Infrastructure*. The package sits below all others: nearly every C file includes one of its
headers, directly or through another header. It calls nothing.

```mermaid
flowchart LR
  T["NeoCel<br/>templates"] --> G["Configuration<br/>process"]
  V["NeoConf/NeoCel_NeoConf<br/>project values"] --> G
  G --> H["_neoout: Std_Types.h,<br/>Platform_Types.h, Compiler.h"]
  M["NeoCel/MemMap<br/>pragma profiles"] --> A["MemMap generation<br/>in the RTE stage"]
  B["Descriptions of<br/>all BSW modules"] --> A
  A --> MH["One MemMap header<br/>per BSW module"]
  H --> C["Every C file"]
  MH --> C
  classDef own fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class T,M own
  class V,G,H,A,B,MH,C oth
```
*Two routes to the compiler. The base headers are generated early. The MemMap headers follow later, because they need the descriptions of all BSW modules. Application components get theirs from the RTE configuration generator.*

##### Folder tree
| Module folder | Role |
|---|---|
| `Standard` | Templates for `Std_Types.h` and its ARXML types |
| `Platform` | Templates for `Platform_Types.h`; one static header with additional types |
| `Compiler` | Template for `Compiler.h` |
| `ComStack` | Common types of the communication stack: one static header, one generated part |
| `MemMap` | Template of a MemMap header and pragma profiles per device family and compiler |
| `EcuC` | Module for settings of the whole ECU: PDUs, partitions and general switches |
| `neo_ArxmlGen` | Generates BSW module descriptions from configuration entries |
| `neo_NeoCelSwAddrMethods` | Central list of memory classes |
| `neo_NeoCelCompuMethods` | The central identity conversion (raw value = physical value) |
| `neo_NeoCelSwRecordLayouts` | Record layouts: how values, curves and maps lie in memory |
| `neo_AISpecification` | Units and physical dimensions of the AUTOSAR application interfaces |

The first six folders shape the code. The last four hold shared elements for descriptions.
`neo_ArxmlGen` is a tool between both groups.

##### Files by role
- **Templates:** `.xpt` files. A workflow file (`.oaw`) starts them, and a `_NEOBAM.arxml` manifest
  announces the workflow to the build. `MemMap` has no workflow of its own: the MemMap generation of the
  RTE stage reads its templates.
- **Checks:** `.chk` files. They stop the generation when values do not fit together.
- **Static headers:** only `Platform_AddOn_Types.h` and `ComStack_Types.h`.
- **Start files for a project:** `Compiler_Cfg.h_tpl` and `Platform_Types_Cfg.h_tpl`. A project copies
  them once and fills them.
- There is no C source.

##### Configuration and generated output
| Question | Look here |
|---|---|
| Values for compiler, platform and EcuC | `NeoConf/NeoCel_NeoConf`, three ARXML files |
| Own keywords and types of the project | `compiler_cfg.h`, `platform_types_cfg.h` in the same folder |
| Older central MemMap headers, one per compiler | `bsw_…memmap.h` in the same folder |
| Generated base headers | `_neoout` |
| Generated MemMap headers | `_neogen/neobuild/filegroup/includes/armemmap` |

> [!TIP]
> Never edit a base header in `_neoout`: the next build overwrites it. The two `_cfg.h` files are the
> places that the standard leaves open for a project.

##### Interfaces in and out
- **In:** the chip selection of the Mcu configuration (for `Platform`), the PDU settings of the EcuC (for
  `ComStack`), the descriptions of all BSW modules (for `MemMap`).
- **Out:** headers for every C file, ARXML types for the RTE and for component descriptions, shared
  elements that other descriptions reference by path.

##### Scheduling
None. The package works only at build time.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Platform types (SWS_PlatformTypes 8.2) | `Platform` |
| Standard types (SWS_StandardTypes 8.1.1) | `Standard` |
| Compiler abstraction (SWS_CompilerAbstraction 8.2) | `Compiler` |
| Memory mapping (SWS_MemoryMapping 7.2.2) | `MemMap` |
| Communication stack types | `ComStack` |
| EcuC module of the ECU configuration | `EcuC` |

**`NeoCel` is not `NeoCEL`.** The names differ only in upper and lower case, but these are two
packages:

| | `NeoCel` | `NeoCEL` and `NeoCELPrj` |
|---|---|---|
| Atlas cluster | 12 Infrastructure | [18 Software and Tool Configuration](../../18_Software-and-Tool-Configuration/README.md) |
| Subject | How code is compiled and placed | How numbers are converted and named |
| Typical content | `uint16`, `FUNC`, memory classes | Conversions, units, constants |
| Form | Templates that become headers | Descriptions; the project part adds a few headers |
| Who reads it | Compiler and generators | Data stage, A2L tools |

Ask what you are looking for. For a **type or keyword** in C code, go to `NeoCel`. For a **resolution,
offset or unit** of a signal, go to `NeoCEL` first. Two overlaps remain. Units also exist in
`neo_AISpecification`, because AUTOSAR publishes its own list. And the header folder of `NeoCELPrj` holds
older base types and macros, so look there if older code uses a name that `NeoCel` does not have. Search
with upper and lower case switched on, or you get both packages.

##### Related topics
- [Code Generation](../../../05_Code-Generation/README.md): how the MemMap headers are made
- [Compiler and Linker](../../../06_Compiler-and-Linker/README.md): what happens to the sections later
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): conversions and element libraries

#### 4. Elsewhere
Zephyr solves the compiler part without templates. Its header
[`toolchain.h`](https://github.com/zephyrproject-rtos/zephyr/blob/main/include/zephyr/toolchain.h) looks at
the macros of the compiler and includes one hand-written header per compiler. The choice is made at every
compile, not once by a generator.

### Summary Section
<!-- Written by me, from memory, after practising. -->
