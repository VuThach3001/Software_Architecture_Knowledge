---
id: atlas-software-and-tool-configuration-n-01-neocdgen
title: "NeoCdGen — the runtime that generated code calls"
kind: package
packages: [NeoCdGen, NeoSrvPT, NeoSrvLibs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_MacroEncapsulationofInterpolationCalls, section: "4" }
  code:
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen_Simulink" }
    - { package: NeoCdGen, path: "NeoCdGen/__NeoCdGen/neocdgen.h" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCdGen — the runtime that generated code calls

### Cue Column
- Why does generated code call macros instead of writing the operation directly?
- Which folder belongs to which modelling tool?
- Where does a call end after it has passed `NeoCdGen`?
- What do I look for when a generated file does not compile because of a missing macro?

### Notes Section

#### 1. Essence
A model-based tool translates a block diagram into C code. The generated code needs small helpers: add with a limit, look up
a curve, count, compare. These helpers are the **runtime** of the code generator. If the generator writes only names, a
project can exchange the implementation without generating the code again. General topic:
[MATLAB and Simulink](../../../../../02_Software/14_Control-Theory/02_MATLAB-Simulink/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCdGen` is this runtime for two modelling tools, ASCET and Simulink. It connects the names in generated code with the
service libraries and with some platform services.

##### Position
Cluster *Software and Tool Configuration*. In spite of the name of the cluster, this package holds C code that runs in the
ECU. It lies between the generated components and `NeoSrvPT`.

```mermaid
flowchart TB
  A["Component from<br/>ASCET"] --> C["CodeGen<br/>macros"]
  S["Component from<br/>Simulink"] --> F["CodeGen_Simulink<br/>one function per file"]
  C --> P["NeoSrvPT"]
  P --> L["NeoSrvLibs"]
  C --> M["neo_SrvMT<br/>matrices"]
  C --> D["Diagnosis and<br/>hardware access"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef srv fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class A,S app
  class C,F,P,L,M srv
  class D oth
```
*The ASCET side is a layer of names in front of existing libraries. The Simulink side brings its own small functions.*

##### Folder tree
| Module folder | Role |
|---|---|
| `__NeoCdGen` | Entry header `neocdgen.h`, and older header names that lead to it |
| `CodeGen` | Macros for code from ASCET, one header per subject |
| `CodeGen_Simulink` | Shared utility functions for code from Simulink |
| `NeoDfpCl` | Description of a data class for handles of fault checks. It holds no C code |

##### Files by role
Subjects of the headers in `CodeGen`:

| Subject | What the macros do |
|---|---|
| Services | Arithmetic with and without a limit, bits, counters, delays, controllers, curves and maps |
| Diagnosis | Report and read the result of a fault check |
| Hardware access | Read or write a signal of the device encapsulation |
| Measurement and bypass | Measuring points, and hooks for a function that runs outside the ECU |

In `CodeGen_Simulink`, the file name tells the operation and the number types. The generator of the
modelling tool created these files. Do not edit them.

> [!TIP]
> Is a macro missing in a generated component? Search its name in `CodeGen` first. If it exists there, the include of the component is the
> problem. If not, the generator may be newer than this package.

##### Configuration and generated output
None. The package has no configuration values, no build manifest and no output in `_neoout`. The location of the functions below it is
chosen in `NeoConf/NeoSrvPT`.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Generated components | Macros through `neocdgen.h`, functions through their own headers |
| Out | `NeoSrvPT` | Most service macros end there. The next step is often `NeoSrvLibs` |
| Out | `neo_SrvMT` in `NeoSrvLibs` | Matrix operations |
| Out | Diagnosis and device encapsulation | Macros for fault checks and signals |

To follow a call, expand it in this order: macro in `CodeGen`, name in `NeoSrvPT`, forwarding header, function in `NeoSrvLibs`.

##### Scheduling
None. All macros and functions run in the process of the component that calls them.

##### AUTOSAR mapping
AUTOSAR does not define a runtime for code generators. It has one related idea: an explanatory document describes macros
that wrap interpolation calls, so that callers have one simple form (EXP_MacroEncapsulationofInterpolationCalls 4).

##### Related topics
- [Application Software](../../../12_Application-Software/README.md): the components that call these macros
- [AUTOSAR Libraries](../../17_AUTOSAR-Libraries/README.md): the cluster of `NeoSrvPT` and `NeoSrvLibs`
- [Code Generation](../../../05_Code-Generation/README.md): other generators of the build

#### 4. Elsewhere
Other code generators also need a support library. It is either delivered with the tool or generated together with the model.

### Summary Section
<!-- Written by me, from memory, after practising. -->
