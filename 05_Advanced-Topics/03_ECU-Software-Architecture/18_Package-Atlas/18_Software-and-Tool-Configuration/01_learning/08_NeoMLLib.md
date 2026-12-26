---
id: atlas-software-and-tool-configuration-n-08-neomllib
title: "NeoMLLib — run a small trained model in the ECU"
kind: package
packages: [NeoMLLib, NeoSrvPT, NeoSrvLibs, NeoE2EServices, NeoConf]
sources:
  spec: []
  code:
    - { package: NeoMLLib, path: "NeoMLLib/__NeoMLLib/neomllib.h" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_Lib" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_NeuralNet" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_Ilrn" }
    - { package: NeoConf, path: "NeoConf/NeoMLLib/neomllib_conf.h" }
status: reviewed
---

# Cornell Notes

## Topic: NeoMLLib — run a small trained model in the ECU

### Cue Column
- Does the ECU train a model or only use it?
- Which part of a model is code, and which part is data?
- Which module can change its values at run time?
- Who provides the memory for the calculation?

### Notes Section

#### 1. Essence
A trained model is a function with many fixed numbers. **Training** finds these numbers on a computer. **Inference** calculates the
output for a new input, and only this part has to run in the ECU. A small library with a few layer types is enough for that. General topics:
[AI and ML Basics](../../../../../02_Software/18_Edge-AI/01_AI-and-ML-Basics/README.md) and
[TinyML](../../../../../02_Software/18_Edge-AI/03_TinyML/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoMLLib` offers inference functions for four kinds of models. A fifth module is a table that adapts its values while the
software runs. The package holds algorithms only. It contains no trained model, and this page names no use case.

##### Position
The atlas puts the package into the cluster *Software and Tool Configuration*. By its role, it is a library like `NeoSrvPT`.

```mermaid
flowchart LR
  D["Model data<br/>of a component"] --> R["Reader in<br/>NeoMLLib_Lib"]
  C["Component"] -->|"inputs, memory"| M["Model module,<br/>e.g. neural network"]
  R --> M
  M --> S["Activation functions,<br/>linear algebra"]
  S --> L["NeoSrvPT,<br/>NeoSrvLibs"]
  M -->|"output, error code"| C
  classDef app fill:#cfe8ff,color:#152f43
  classDef srv fill:#e6d9ff,color:#302448
  classDef dat fill:#d9f2d9,color:#193c2c
  class C app
  class D dat
  class R,M,S,L srv
```
*The component owns data and memory. The library brings only the calculation.*

##### Folder tree
| Module folder | Content |
|---|---|
| `__NeoMLLib` | Entry header `neomllib.h` |
| `NeoMLLib_Lib` | Common part: read model data, activation functions, linear algebra, container for arrays in non-volatile memory |
| `NeoMLLib_NeuralNet` | Sequence of layers: dense, recurrent, scaling |
| `NeoMLLib_MultiLyrPerceptron` | Classic network of fully connected layers |
| `NeoMLLib_Svm` | Support vector machine |
| `NeoMLLib_BinDcsnTree` | Binary decision tree |
| `NeoMLLib_Ilrn` | Table that learns at run time |

##### Files by role
| File ending | Role |
|---|---|
| `_pub.h` | Interface for a component |
| `_prot.h` | Interface for other modules of the library |
| `_priv.h`, `_inf.h` | Internal parts and data types |
| `.c` | Algorithm |
| `_neoparvar.xml` | Description for the data stage |
| `.txt`, in most model modules | Schema of the model data in the FlatBuffers format |

A component includes `neomllib.h` only. Read the schema first if you want to understand how a model is stored.
`NeoMLLib_NeuralNet` has no schema file. There, the reader functions in the headers of the layers show the format.

##### Configuration and generated output
- `NeoConf/NeoMLLib/neomllib_conf.h` sets for each function if it is inline and in which memory it lies. It works like the configuration of
  `NeoSrvPT` and is maintained by hand.
- A second header there connects the library with the memory sections.
- There is no generator and no output in `_neoout`.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Component | Model data, inputs, working memory |
| Out | Component | Result and an error code. The learning table returns its value directly and reports through a flag if all inputs lie inside the table |
| Out | `NeoSrvPT`, `NeoSrvLibs` | Basic arithmetic and mathematics |
| Out | `Crc` in `NeoE2EServices` | Check number when the model data is read |

The caller of a model must check the error code before it uses the result. The library itself reports nothing to the diagnosis system.

##### Scheduling
None. A model runs in the process that calls it. Its run time depends on the size of the model, so measure it before you choose a task.

##### AUTOSAR mapping
AUTOSAR Classic R19-11 specifies no library for machine learning. The package follows the general style of a library: a direct
call, and memory that belongs to the caller.

##### Related topics
- [TensorFlow Lite](../../../../../02_Software/18_Edge-AI/02_TensorFlow-Lite/README.md): model files and a general inference engine
- [NeoSrvPT](../../17_AUTOSAR-Libraries/README.md): the cluster with the basic libraries
- [Libraries](../../../11_Basic-Software/16_Libraries/README.md): location of functions in memory

#### 4. Elsewhere
General inference engines for microcontrollers read a model file and interpret it. They support more layer types and need more memory.

### Summary Section
<!-- Written by me, from memory, after practising. -->
