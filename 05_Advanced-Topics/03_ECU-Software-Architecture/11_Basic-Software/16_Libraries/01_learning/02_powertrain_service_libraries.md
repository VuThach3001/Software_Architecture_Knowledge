---
id: ecu-bsw-libraries-n-02-powertrain-service-libraries
title: Powertrain service libraries
kind: concept
packages: [NeoSrvPT, NeoSrvLibs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_IFXLibrary, section: "8.4.1, 8.5" }
    - { release: R19-11, document: SRS_Libraries, section: "6.1.3.5, 6.2.2.2.2" }
  code:
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX/neosrvx_adapter.c" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX/neosrvx_adapter_inl.h" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX/neosrvx_autosar.h" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX/neosrvx_pt1s16.c" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvX/neosrvx_ipocurve_inl.h" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvF/neosrvf_pt1.c" }
    - { package: NeoConf, path: "NeoConf/NeoSrvPT/neosrvx_conf.h" }
status: reviewed
---

# Cornell Notes

## Topic: Powertrain service libraries

### Cue Column
- Which three modules make up `NeoSrvPT`, and what does each contain?
- How do you read the types in a function name?
- What lies behind the single pointer of a curve or map call?
- What does the own code add that AUTOSAR does not offer?

### Notes Section

#### 1. Essence

```mermaid
flowchart TD
  A["Component code"] --> N["Service name<br/>NeoSrvX, NeoSrvF, NeoSrvB"]
  O["Generated code with<br/>still older names"] --> AD["Adapter"]
  AD --> N
  N -->|"forwarded"| R["AUTOSAR library<br/>Mfx, Ifx, Efx,<br/>Bfx, Mfl, Ifl"]
  N -->|"own code"| S["Filters, 32-bit curves,<br/>timers, switches"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef lib fill:#e6d9ff,color:#302448
  classDef std fill:#d9f2d9,color:#193c2c
  class A,O app
  class AD,N,S lib
  class R std
```
*Old names stay valid. Some are forwarded to an AUTOSAR library, others still have their own code.*

Many companies had a math library long before AUTOSAR. Thousands of calls used it. When the standard libraries
arrived, there were two choices: change all callers, or keep the old names and change what is behind them.
The second way needs a **forwarding layer**: a header that maps the old name to the new function.

[Libraries](../../../../../02_Software/19_AUTOSAR/16_Libraries/README.md) explains interpolation and saturation in general.

#### 2. In the Reference Package

`NeoSrvPT` is the powertrain service library. It is hand-written C, delivered as source.

| Module | C files compiled | Contents |
|---|---|---|
| `NeoSrvB` | 49 | Bit access, memory copy, counters, timers, switches with hysteresis, multiply and divide |
| `NeoSrvF` | 115 | Float filters, controllers, curves and maps, sine and cosine, conversions |
| `NeoSrvX` | 45 | Fixed-point filters, controllers, curves and maps, delays |

The callers are application components and generated code. A text search in the compiled files outside the libraries finds about 24,300 uses of
`NeoSrvB`, 2,300 of `NeoSrvX` and 1,900 of `NeoSrvF`. Most uses of `NeoSrvB` are bit operations.

The three forwarding headers contain 389 one-line macros and about 130 short inline functions. Most of them lead to `Mfx`, `Ifx` and `Efx`,
the rest to `Mfl`, `Bfx` and `Ifl`. The most used bit operations are among them: `Bfx` does the reading and clearing of one bit.

##### Reading a name

The old names use the order *function, inputs, result* like AUTOSAR, but in capital letters.
`IpoMap_S16S16_S16` is a map with two `sint16` inputs and a `sint16` result. `R32` is a 32-bit float, `B` a boolean.
AUTOSAR writes `s16` and `f32`.

A second family has no result type: `IpoMapS16S16`. These are the **block functions**. They are the most used ones for
interpolation.

##### One pointer instead of five

An AUTOSAR map call needs the inputs, both axis lengths, both axes and the values. A block function takes the
inputs and one pointer. Everything else lies behind it in a fixed order:

| Kind | Order in memory |
|---|---|
| Curve | N, N axis points, N values |
| Map | Nx, Ny, Nx axis points, Ny axis points, Nx × Ny values |

In a map all values of the first X point come first. The block function limits the inputs to 16 bits, calculates the addresses and calls `Ifx`.

Types can be mixed. One variant of the map has 16-bit axes and 8-bit values. Its block is addressed in bytes:
two bytes for the lengths, then the axes, then the values.

The advantage is a simple call and a single object for calibration. The price is that the compiler
cannot check the block. A wrong layout gives wrong numbers, not an error.

##### What is not forwarded

- **32-bit values.** Curves and maps with a 16-bit axis and 32-bit values have their own search. Its ratio has 31 bits instead of 16.
- **Packed search results.** An older search function returns index and ratio in one 32-bit number: the index in the upper half,
  the ratio without its last bit in the lower half.
- **A one-call filter.** The fixed-point PT1 filter takes the reciprocal time constant and the call period directly. It calculates the weight itself in every call.
  `Efx` splits this into two functions. This filter uses the current input.

##### What ends up in the image

Most functions have their own file. The exception is `neosrvx_adapter.c`, which holds the oldest names.
It contains 104 functions, and 83 of them do not start with the module prefix. The linker works on whole object files here,
so one used function brings all 104 into the image.

The project chooses the location of each function in a header, `neosrvx_conf.h`: inline, flash or RAM. It is the same idea as in
`NeoSrvLibs`, but this header is maintained in the project configuration. It is not generated by the build.

The section name has more effect here than in `Mfx`. Of 20 functions that run from RAM, ten have a RAM section name in their object file. The other ten
have the normal name and are on the list of the link step. (Counted from the object files and the symbols of the program file.)

##### Standard and package

| Rule in the standard | In `NeoSrvPT` |
|---|---|
| Names start with the library short name | True for new names. The oldest names have no prefix |
| Macros should be avoided | The forwarding layer consists mainly of macros |
| One file per function is recommended | Mostly, except for the adapter files |

This is no violation. `NeoSrvPT` is not an AUTOSAR library. The comparison shows what a migration costs.

#### 3. Worked Example

A map block with invented numbers, as 16-bit words:

```text
word  0  1 |    2     3 |  4   5    6 |  7   8   9  10  11  12
      2  3 | 1000  3000 |  0  50  100 | 10  20  40  30  60  90
```

The call asks for X = 2,000 and Y = 25.

1. **Lengths:** Nx = 2, Ny = 3.
2. **Addresses:** the X axis starts at word 2, the Y axis at word 2 + 2 = 4, the values at word 2 + 2 + 3 = 7.
3. **Ratios:** X lies halfway between 1,000 and 3,000. Y lies halfway between 0 and 50.
4. **Along Y for X = 1,000:** halfway between 10 and 20 is 15.
5. **Along Y for X = 3,000:** halfway between 30 and 60 is 45.
6. **Along X:** halfway between 15 and 45 is **30**.

The block has 2 + 2 + 3 + 6 = 13 words, or 26 bytes.

##### Why 31 bits help

Take a curve with the 32-bit values 1,000,000 and 2,000,000 and the ratio 0.6. On rising parts both versions add one
to the cut ratio.

| Ratio size | Stored ratio | Step | Result |
|---|---|---|---|
| 16 bits | 39,321 + 1 | 1,000,000 × 39,322 / 65,536 = 600,006.1 | 1,600,006 |
| 31 bits | 1,288,490,188 + 1 | 1,000,000 × 1,288,490,189 / 2³¹ = 600,000.0 | 1,600,000 |

The 16-bit ratio is fine for 16-bit values. With large 32-bit values its small error becomes visible.

##### A packed search result

The axis is 0, 50, 100 and the input is 80. The index is 1 and the ratio is 39,321.
The packed number is 1 × 65,536 + 39,321 / 2 = 65,536 + 19,660 = **85,196**. When it is unpacked, the ratio is 39,320.
The lost bit hardly ever matters, but the number must not be passed to an `Ifx` function.

#### 4. Elsewhere

- **The AUTOSAR concept for macro encapsulation** solves the same problem with generated macros: the developer names a curve,
  and the macro adds axis and values. The next step is shown in [Code generator runtime](04_code_generator_runtime.md).
- **The adapter pattern** in object-oriented programs does the same with classes.
- **Automatic renaming** of all callers removes the layer. It needs a test of every component.

**Related**
- [Math libraries](01_math_libraries.md)
- [Code generator runtime](04_code_generator_runtime.md)
- [Assemble, compile, archive](../../../06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
