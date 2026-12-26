---
id: ecu-bsw-libraries-n-06-machine-learning-library
title: Machine learning library
kind: concept
packages: [NeoMLLib, NeoSrvPT, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SRS_Libraries, section: "6.1.3.3, 6.2.2.2.3" }
  code:
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_NeuralNet/neomllib_neuralnet_seq.c" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_NeuralNet/neomllib_neuralnet_seq_priv.h" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_NeuralNet/neomllib_neuralnet_lyrdense.h" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_NeuralNet/neomllib_neuralnet_lyrscaling.h" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_Lib/neomllib_lib_actvnfcts_inl.h" }
    - { package: NeoMLLib, path: "NeoMLLib/NeoMLLib_Lib/neomllib_lib_readflatbuf.c" }
    - { package: NeoConf, path: "NeoConf/NeoMLLib/neomllib_conf.h" }
status: reviewed
---

# Cornell Notes

## Topic: Machine learning library

### Cue Column
- What is code and what is data in a neural network on an ECU?
- How does the runtime find a layer in the model data?
- In which order are the weights of a dense layer stored?
- Which memory does the caller provide?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Training on a PC"] --> E["Export"]
  E --> F["Model data<br/>in flash"]
  F --> R["Runtime<br/>in NeoMLLib"]
  I["Inputs"] --> R
  R <--> W["Work memory<br/>of the caller"]
  R --> O["Outputs and<br/>error code"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef lib fill:#e6d9ff,color:#302448
  classDef data fill:#d9f2d9,color:#193c2c
  class T,E,I,O app
  class R lib
  class F,W data
```
*The network is data. The same small runtime executes every network that uses its layer types.*

A **neural network** is a chain of **layers**. Each layer turns some numbers into other numbers. The most common one is the
**dense layer**: every output is a weighted sum of all inputs plus a constant, the **bias**. An **activation function** then bends the result.

The weights come from **training**, which happens on a PC. The ECU only calculates the outputs. This is **inference**.

[AI and ML basics](../../../../../02_Software/18_Edge-AI/01_AI-and-ML-Basics/README.md) covers the general part.

#### 2. In the Reference Package

This part explains the runtime only. All network data in this note is invented.

`NeoMLLib` is delivered as source: nine C files and their headers. The calculation uses 32-bit floats.

| Module | Model type |
|---|---|
| `NeoMLLib_NeuralNet` | Layer chain: dense, scaling and two recurrent layer types (LSTM, GRU) |
| `NeoMLLib_MultiLyrPerceptron` | Older, simpler network with dense layers |
| `NeoMLLib_Svm` | Support vector machine |
| `NeoMLLib_BinDcsnTree` | Decision trees and random forest |
| `NeoMLLib_Ilrn` | A learning table: points in one or more dimensions that are adapted at run time |
| `NeoMLLib_Lib` | Shared parts: reading data, activation functions, vector operations |

The library is a stock for all projects. The linker takes only the files that something needs.

##### The model is one block of bytes

The model data uses the FlatBuffers format. This is an open format for structured data that can be read in place, without unpacking.
In front of it stands a small header:

| Byte | Content |
|---|---|
| 0 | Checksum over the data |
| 4 | Length of the data |
| 8 | Offset of the root table |
| 12 | Four characters: model type and format version |

The library has two check functions. One looks at the alignment and the version and returns an error code. The other compares the checksum
and returns true or false.

The rest consists of tables and vectors. A **table** starts with a reference to a list of offsets, one per field.
If the offset is zero, or the list is too short, the field does not exist. So an older model still works with a newer runtime. A **vector** is a length and then
the values.

##### The layer loop

`neomllib_neuralnet_seq.c` contains one loop. For each layer it does this:

1. Read the layer entry: type, place of the layer data, place of its input, place of its output.
2. Select the calculation by the type number. An unknown type ends the run with an error code.
3. Calculate, and write the result to the work memory.

After the last layer the result is copied to the output array.

The places are indices into the work memory. An input index below zero means "take the network input". Because each layer
stores its own indices, the export tool can reuse memory that is no longer needed.

##### Memory belongs to the caller

The runtime has no variables of its own. The caller passes five pointers: model, inputs, work memory, persistent memory
and outputs. Recurrent layers keep their state in the persistent memory. An init function sets it to zero.
This is the same rule that AUTOSAR gives for libraries.

##### Standard and package

| Topic | AUTOSAR R19-11 | This package |
|---|---|---|
| Machine learning | No such document in the library folder of R19-11 | Own library |
| State | A library keeps none | The same |
| Calls | A library may only call library functions | Uses `NeoSrvPT`, `Mfx`, `Mfl` and the CRC library |
| Errors | The math libraries have no error code | Returns an error code |

##### Activation functions

ReLU, leaky ReLU, sigmoid, tanh and a cheap relative of tanh, x / (1 + |x|), are available. The model stores only a number for the function.
All of them are inline in this configuration.

#### 3. Worked Example

An invented network with two inputs, one scaling layer and two dense layers.

**Data**

| Layer | Values | Activation |
|---|---|---|
| Scaling | offsets −20 and −2, gains 0.1 and 0.25 | – |
| Dense 1, two neurons | weights 2, −1, −1, 1; biases 0.5 and 0 | ReLU |
| Dense 2, one neuron | weights 1.5, −2; bias −1 | none |

The weights of the first neuron come first, then those of the second.

**Run with the inputs 30 and 4**

1. **Scaling** adds the offset, then multiplies: (30 − 20) × 0.1 = 1.0 and (4 − 2) × 0.25 = 0.5.
2. **Dense 1, neuron 1:** 2 × 1.0 − 1 × 0.5 + 0.5 = 2.0. ReLU keeps positive values: 2.0.
3. **Dense 1, neuron 2:** −1 × 1.0 + 1 × 0.5 + 0 = −0.5. ReLU sets negative values to 0.
4. **Dense 2:** 1.5 × 2.0 − 2 × 0 − 1 = **2.0**.

With leaky ReLU in dense 1 the second neuron gives −0.5 × 0.3 = −0.15. The output is then 3 + 0.3 − 1 = 2.3. The factor 0.3 is
fixed in the code, so the training must use the same one.

**Memory**

| Item | Calculation | Bytes |
|---|---|---|
| Parameters in flash | 4 (scaling) + 6 (dense 1) + 3 (dense 2) = 13 floats | 52, plus tables |
| Work memory, a place for each layer | 2 + 2 + 1 = 5 floats | 20 |
| Work memory with reuse | dense 2 writes to the place of the scaling output: 4 floats | 16 |

The work grows with the products of neighbouring layer sizes. Two layers with 32 neurons each already need 32 × 32 = 1,024 multiplications.

#### 4. Elsewhere

- **TensorFlow Lite for Microcontrollers** works in a similar way: a FlatBuffers model, an interpreter and a work area from the caller. It also supports 8-bit
  weights, which need a quarter of the memory.
- **Code generation from the model** writes the network as C. It needs no interpreter, but a new network means a new build of the code.
- **A map** is the better choice for a relation with one or two inputs. It is easy to check and to calibrate.

Pitfalls:
- The scaling belongs to the model. Changing the unit of an input breaks the network without an error.
- A network gives an output for every input, also far outside its training data. Limit the inputs and check the output.

**Related**
- [Math libraries](01_math_libraries.md)
- [Signal quality](07_signal_quality.md)
- [TinyML](../../../../../02_Software/18_Edge-AI/03_TinyML/README.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
