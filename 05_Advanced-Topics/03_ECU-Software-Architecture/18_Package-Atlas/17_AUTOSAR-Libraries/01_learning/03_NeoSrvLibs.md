---
id: atlas-autosar-libraries-n-03-neosrvlibs
title: "NeoSrvLibs — the AUTOSAR math libraries and two extensions"
kind: package
packages: [NeoSrvLibs, NeoSrvPT, NeoE2EServices, NeoConf, Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SRS_Libraries, section: "6.1.3.1, 6.1.3.3" }
    - { release: R19-11, document: SWS_MFXLibrary, section: "1" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Mfx" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/__Mfx_STC/Mfx_Assembly_Optimization.h" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/neo_SrvExt" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/neo_SrvMT" }
    - { package: NeoConf, path: "NeoConf/NeoSrvLibs" }
    - { package: configuration_output, path: "_neoout/Mfx_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSrvLibs — the AUTOSAR math libraries and two extensions

### Cue Column
- What do the letters `x` and `l` at the end of a library name mean?
- When do I call `Mfx` directly, and when a name from `NeoSrvPT`?
- In which folder do I find the generic algorithm, and in which one the version for a chip?
- Where are matrices and ring buffers, which AUTOSAR does not offer?

### Notes Section

#### 1. Essence
AUTOSAR defines libraries for arithmetic, interpolation, bit handling and extended functions such as filters. The last letter tells the number format:
`x` is fixed point, `l` is floating point. A library is called directly, not through a port, and all its functions are
re-entrant (SRS_Libraries 6.1.3.1, 6.1.3.3). General topic:
[Libraries](../../../../../02_Software/19_AUTOSAR/16_Libraries/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSrvLibs` delivers these libraries as C source: `Mfx`, `Mfl`, `Ifx`, `Ifl`, `Bfx` and `Efx`. Two more modules extend them with
functions outside the AUTOSAR set. The CRC library is **not** here. It is in `NeoE2EServices`.

##### Position
Cluster *AUTOSAR Libraries*, layer library. Everything above may call it. It calls nothing above it. Only for locks it
uses `neo_BswSrv` in `NeoBswLib`.

```mermaid
flowchart TB
  B["BSW modules and<br/>AUTOSAR components"] --> L["NeoSrvLibs<br/>Mfx, Mfl, Ifx, Ifl, Bfx, Efx"]
  A["Application<br/>components"] --> P["NeoSrvPT<br/>service names"]
  M["Model-generated<br/>code"] --> K["NeoCdGen<br/>macros"]
  K --> P
  P --> L
  A --> L
  L --> T["Bodies for the<br/>configured chip"]
  C["Crc is in<br/>NeoE2EServices"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef srv fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class B,A,M app
  class K,P,L srv
  class T,C oth
```
*Three groups of callers. Platform code calls the AUTOSAR names directly. Older and generated code often takes the way over `NeoSrvPT`.*

##### Folder tree
| Group | Folders | Role |
|---|---|---|
| Libraries | `Mfx`, `Mfl_AR`, `Ifx`, `Ifl`, `Bfx`, `Efx` | Public functions and the generic algorithm |
| Selection | `__Mfx_STC` and its four sisters | One header per library. It chooses the body for the chip. `Ifl` has only a header template in its own folder |
| Chip bodies | `neo_Mfx<Device>`, `neo_Ifx<Device>`, … | Faster bodies for one processor family |
| Extension, general | `neo_SrvExt` | Ramps and ramped switches in the style of the older services, ring buffer, decompression, sorting of indices |
| Extension, mathematics | `neo_SrvMT` | Matrices, equation systems, root search, optimisation, interpolation in up to four dimensions, trigonometry |
| Package level | `__NeoSrvLibs` | Generator for the name of the processor family |

`Mfl` lies in the folder `Mfl_AR`. This is the only library whose folder name differs from its module name.

##### Files by role
- **Public function:** one C file each, for example `Mfx/Mfx_Add_…`. The file name is the function name.
- **Inline body:** `*_Inl.h`. The algorithm is here.
- **Location header:** a template `*_Cfg_h.xpt` produces it. It says for each function: inline, normal, fast or slow.
- **Description:** parameter definition, manifest, and the module description `*_BSWMD.arxml`.

To read an algorithm, open the header with the inline body. The C file is often only a shell around it.

##### Configuration and generated output
| Question | Look here |
|---|---|
| Location of a function | `NeoConf/NeoSrvLibs`, one folder per module |
| Result of this choice | `_neoout/Mfx_Cfg.h` and its sisters |
| Which chip bodies are active? | A generated header in `_neoout`. It is derived from the processor in the `Mcu` configuration |
| Lock functions of the ring buffer | `NeoConf/NeoSrvLibs/neo_SrvExt` |

Nobody selects the chip body by hand. When the processor changes in the `Mcu` configuration, the libraries follow. `NeoSrvPT` is
different: there, the choice is a line in its hand-maintained headers.

##### Interfaces in and out
| Need | Use |
|---|---|
| New platform module or AUTOSAR component, plain arithmetic | `Mfx`, `Mfl`, `Bfx` directly |
| Curve or map as one calibration object | The block functions of `NeoSrvPT`. They call `Ifx` |
| Existing component with older names | Stay with `NeoSrvPT`, do not mix both styles in one file |
| Matrix, solver, optimisation | `neo_SrvMT` |
| Check number over a block | `Crc` in `NeoE2EServices` |

The table is a recommendation for new code. In the package you find both styles side by side.

##### Scheduling
None. All functions run in the context of the caller. The package has no process in the schedule.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| Mfx, Mfl: arithmetic | `Mfx`, `Mfl_AR` |
| Ifx, Ifl: interpolation | `Ifx`, `Ifl` |
| Bfx: bit handling | `Bfx` |
| Efx: filters, controllers, ramps, hysteresis, debouncing, sorting | `Efx` |
| Crc | not here: `NeoE2EServices/Crc` |
| No counterpart | `neo_SrvExt`, `neo_SrvMT` |

##### Related topics
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): the layers of one function, and where it lies in memory
- [Compiler and Linker](../../../06_Compiler-and-Linker/README.md): why one file per function saves memory
- [MCAL](../../09_MCAL/README.md): the cluster with the `Mcu` configuration

#### 4. Elsewhere
Open projects usually combine the C math library, a signal-processing library of the chip vendor and a few own functions for saturation.

### Summary Section
<!-- Written by me, from memory, after practising. -->
