---
id: atlas-autosar-libraries-n-04-neosrvpt
title: "NeoSrvPT — the powertrain service library and its AUTOSAR forwarding"
kind: package
packages: [NeoSrvPT, NeoSrvLibs, NeoCdGen, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SRS_Libraries, section: "6.1.3.5" }
  code:
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvB" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvF" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX/neosrvx_autosar.h" }
    - { package: NeoConf, path: "NeoConf/NeoSrvPT/neosrvx_conf.h" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSrvPT — the powertrain service library and its AUTOSAR forwarding

### Cue Column
- What do the letters `B`, `X` and `F` stand for?
- Which header shows whether a service is forwarded to an AUTOSAR library?
- Why does this library need a cyclic process, although libraries normally have none?
- Which services have no AUTOSAR function behind them?

### Notes Section

#### 1. Essence
Control software repeats the same small jobs: filter a signal, look up a map, limit a value, wait until a condition is stable. A
**service library** offers them once, tested and with fixed names. AUTOSAR standardised many of these jobs later. A project
with old code then needs a layer that keeps the old names. General topics:
[Libraries](../../../../../02_Software/19_AUTOSAR/16_Libraries/README.md) and
[DSP Basics and Filter Design](../../../../../02_Software/13_Digital-Signal-Processing/01_DSP-Basics-and-Filter-Design/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSrvPT` is the service library of the powertrain functions. It has two jobs: it offers functions that AUTOSAR does not
have, and it keeps the established names by forwarding them to `NeoSrvLibs`.

##### Position
Cluster *AUTOSAR Libraries*, layer library. It lies between the application and the AUTOSAR libraries.

```mermaid
flowchart TB
  A["Application<br/>components"] --> N["NeoSrvPT"]
  G["Generated code"] --> K["NeoCdGen<br/>macros"] --> N
  N --> B["NeoSrvB<br/>basics"]
  N --> X["NeoSrvX<br/>fixed point"]
  N --> F["NeoSrvF<br/>floating point"]
  B --> L["NeoSrvLibs<br/>AUTOSAR libraries"]
  X --> L
  F --> L
  S["Cyclic process"] --> B
  classDef app fill:#cfe8ff,color:#152f43
  classDef srv fill:#e6d9ff,color:#302448
  classDef std fill:#d9f2d9,color:#193c2c
  classDef oth fill:#e0e0e0,color:#222222
  class A,G app
  class K,N,B,X,F srv
  class L std
  class S oth
```
*Three modules under one roof. Each one forwards a part of its services. The cyclic process serves the software timers only.*

##### Folder tree
| Module folder | Role | Examples |
|---|---|---|
| `NeoSrvB` | **B**asics | Single bits, memory copy, counters, timers, switches with hysteresis, multiply and divide |
| `NeoSrvX` | Fi**x**ed point | Filters, controllers, debouncing, delays, ramps, curves and maps |
| `NeoSrvF` | **F**loating point | Mostly the same kinds of functions, and sine, cosine, rounding, checks for invalid numbers, conversions |
| `__NeoSrvPT` | Package level | One header that includes all three modules, and headers for memory sections |

##### Files by role
| File pattern, here for `NeoSrvX` | Role |
|---|---|
| `neosrvx_autosar.h` | **Forwarding layer:** maps a service name to `Ifx` or `Efx` |
| `neosrvx_adapter.c` and its headers | Oldest names, kept for old callers, and the block functions for curves and maps |
| `*_inl.h` | Inline bodies |
| All other C files | Own algorithms, mostly one function per file |

To find out what a service really does, search its name in the `…_autosar.h` header first. A hit means that the algorithm
is in `NeoSrvLibs`. No hit means: open the function in this package. It may be an own algorithm, or it calls another service
that is forwarded. The block functions do this: they unpack the block, call a curve or map service, and end in `Ifx`.

##### Configuration and generated output
- The project chooses for each function whether it is inline, in flash or in RAM. The file is a **hand-maintained header** in
  `NeoConf/NeoSrvPT`, one per module, for example `neosrvx_conf.h`.
- The same headers name the processor family for the faster bodies. `NeoSrvLibs` derives it from the `Mcu` configuration, this
  package does not. So a change of the processor needs a change here too.
- There is no generator and no output in `_neoout`. This is a clear difference from `NeoSrvLibs`, where the build generates the header.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Application components | Direct calls |
| In | `NeoCdGen` | Macros for generated code end here |
| In | `NeoMLLib` | Basic services of the inference library |
| Out | `NeoSrvLibs` | Forwarded arithmetic, interpolation, bits, filters |

**Which of the two packages do I use?**

| Situation | Choice |
|---|---|
| New code that must also run on another AUTOSAR platform | `NeoSrvLibs`: the names are standardised |
| A curve or map that calibration sees as one block | `NeoSrvPT`: one pointer is enough |
| Software timer | `NeoSrvPT` |
| Debouncing, hysteresis, ramp | Both have functions for it. New code: `Efx` or `Mfl`. Existing code: keep the service name |
| Curves with a 16-bit axis and 32-bit values | `NeoSrvPT` |
| Check number | neither: `Crc` in `NeoE2EServices` |

The choices for new code are a recommendation of this page, not a rule of the package. In the package you find both styles side by side.

##### Scheduling
Almost all functions run in the context of the caller. The exception is `NeoSrvB`: its software timers need a time base. A small
process with a fixed period increments it, and an init process belongs to it. Both are in the process schedule in
`NeoConf/NeoOsShell`.

##### AUTOSAR mapping
`NeoSrvPT` is not an AUTOSAR library, and the naming rule for libraries (SRS_Libraries 6.1.3.5) does not apply to it.

| Forwarding header of | Main targets |
|---|---|
| `NeoSrvB` | `Mfx`, `Efx`, `Bfx` |
| `NeoSrvX` | `Ifx`, `Efx` |
| `NeoSrvF` | `Mfl`, `Ifl` |

##### Related topics
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): names, block functions and forwarding in detail
- [Software and Tool Configuration](../../18_Software-and-Tool-Configuration/README.md): the cluster of `NeoCdGen`
- [OS and Scheduling](../../../09_OS-and-Scheduling/README.md): how a process gets into a task

#### 4. Elsewhere
Many companies with a long history of control software have such a library. A new project can start with the standard names and needs no forwarding layer.

### Summary Section
<!-- Written by me, from memory, after practising. -->
