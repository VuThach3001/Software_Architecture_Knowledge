---
id: ecu-bsw-libraries-n-04-code-generator-runtime
title: Code generator runtime
kind: concept
packages: [NeoCdGen, NeoSrvPT, NeoSrvLibs]
sources:
  spec:
    - { release: R19-11, document: EXP_MacroEncapsulationofInterpolationCalls, section: "4, 6.1, 6.2, 7.2.1" }
    - { release: R19-11, document: SRS_Libraries, section: "6.2.2.2.2" }
  code:
    - { package: NeoCdGen, path: "NeoCdGen/__NeoCdGen/neocdgen.h" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen/codegen_srv_add_limit.h" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen/codegen_srv_add_nolimit.h" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen/codegen_srv_controller.h" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen_Simulink/codegen_simulink_mul_s32_s32_s32_sr10_sat.c" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen_Simulink/codegen_simulink_div_s16s32.c" }
status: reviewed
---

# Cornell Notes

## Topic: Code generator runtime

### Cue Column
- Why does generated code need a runtime library at all?
- What is the difference between the two halves of `NeoCdGen`?
- What do `limit`, `nolimit`, `sr10` and `sat` promise?
- Why can a compiled helper function be missing in the image?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Model block<br/>add, limited"] --> G["Generated C<br/>Add_limit_s16s16_s16"]
  G --> K["NeoCdGen<br/>macro"]
  K --> S["NeoSrvPT<br/>service name"]
  S --> X["NeoSrvLibs<br/>Mfx function"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef lib fill:#e6d9ff,color:#302448
  classDef std fill:#d9f2d9,color:#193c2c
  class M,G app
  class K,S lib
  class X std
```
*The generator writes a name of its own. Two layers of macros lead from this name to the standard function.*

A code generator turns a model into C. Some blocks become a simple operator. Others need more: a limited addition, a filter with
a state, a 64-bit product. The generator does not write this code again and again. It writes a call and expects that somebody provides the function.
This provider is the **generator runtime**.

The runtime is a contract. The generator fixes the names and their meaning. The project decides what is behind them.
The layer between generated code and libraries is the reason why a model can be moved to another project.

[Model-generated application code](../../../05_Code-Generation/01_learning/08_model_generated_application_code.md) shows where the
generated code comes from.

#### 2. In the Reference Package

The package `NeoCdGen` serves two code generators.

| Part | Serves | Files | Form |
|---|---|---|---|
| `CodeGen` | ASCET models | 43 headers, about 5,500 macros | Macros only |
| `CodeGen_Simulink` | Simulink models | 102 C files with their headers | One function per file |

##### Macros for ASCET code

`neocdgen.h` includes all groups: arithmetic, bits, counters, delays, controllers and services for diagnosis. Older header names
still exist and include the same file.

The headers for operations with two inputs are complete tables. An addition has two inputs and one result, each with one of six integer types.
This gives 6 × 6 × 6 = **216 macros** in the header for additions. One such header exists with limits and one without. Operations
with one input or three inputs have other numbers.

- `Add_limit_s16s16_s16` calls the service library. The result stays inside the `sint16` range.
- `Add_NOLIMIT_s16s16_s16` is a normal C addition and a cast.

The suffix is a promise about the result, not about the code. The `Div_NOLIMIT` and `MulDiv_NOLIMIT` macros use the
same limited functions as their partners with limits.

Blocks with a state are families of macros. An integrator has `_reset`, `_compute` and `_out`. The first argument points to a structure
in the generated code. So the state belongs to the caller, as in the AUTOSAR libraries.

A text search finds these macros in about 690 compiled C files. Bit access is the largest group.

##### Functions for Simulink code

Here the name is the formula. `mul_s32_s32_s32_sr10_sat` means: multiply two `sint32`, keep the 64-bit product, **s**hift **r**ight by 10 bits,
**sat**urate to `sint32`. The functions use the generator's own type names. A header maps them to the AUTOSAR types.

| Name part | Meaning |
|---|---|
| `mul_wide_…` | Full product in two 32-bit words |
| `…_sr10` | Shift right by 10 bits. The result is rounded down |
| `…_sat` | Limited to the range of the result type |
| no `_sat` | Only the low bits are kept |

All 102 files are compiled in every build, but none of these functions is in the image: the linked program file has no symbol of them.
Two compiled files contain calls in their text, but the preprocessor removes this code in this variant. The object files of
the two have no reference to a helper. So the linker finds no need for them.
The library is a stock: a new model can use a helper without a change in the build.

##### Standard and package

AUTOSAR does not define a runtime for generators. It has an explanatory document on one part of the problem:
interpolation calls. The document proposes a header with generated macros. A developer or a generator writes only the names of the curve and the input,
and the macro adds axis, values and number of points.

| Topic | AUTOSAR proposal | This package |
|---|---|---|
| Scope | Interpolation only | Arithmetic, filters, timers, bits, diagnosis |
| Who writes the macros | A generator, per component | Fixed headers, the same for all components |
| Target | `Ifx` and `Ifl` | The service library, and through it the AUTOSAR math libraries |

The library requirements advise against macros, because a macro does not check types. The runtime accepts this. Most of its macros
add casts, so the types are at least visible.

#### 3. Worked Example

##### Two additions

| Call | Sum | Result |
|---|---|---|
| `Add_limit_s16s16_s16(30000, 5000)` | 35,000 | **32,767**, the highest `sint16` |
| `Add_NOLIMIT_s16s16_s16(30000, 5000)` | 35,000 | 35,000 − 65,536 = **−30,536** |

The second result is the usual effect of the cast. The model must guarantee that the sum fits.

![Animated path of a limited addition from the model to the image](assets/04_code_generator_runtime-call-path.svg)
*The first call on its way: three names, one function in the image, one limited result.*

##### A product with shift

`mul_s32_s32_s32_sr10_sat(-1500, 700)`:

1. The product is −1,050,000.
2. Dividing by 2¹⁰ = 1,024 gives −1,025.39.
3. The shift rounds down, away from zero for a negative number: **−1,026**.

A C division would give −1,025. Both are correct within one step, but a test that compares model and code must know the difference.

With 2,000,000 and 1,200,000 the product is 2.4 × 10¹². Shifted, it is 2,343,750,000. This is above 2,147,483,647, so the function
returns this limit.

##### A division with a small result type

`div_s16s32(100000, 2)` divides two 32-bit numbers and returns `sint16`. The quotient is 50,000. The name has no `_sat`, so only the
low 16 bits are kept: 50,000 − 65,536 = **−15,536**. For a divisor of zero the function returns the limit of the type: 32,767 or −32,768.

A small script that repeats the C code confirms these numbers.

#### 4. Elsewhere

- **TargetLink and Embedded Coder** can call AUTOSAR library functions directly when a replacement table is set up. Then no macro
  layer is needed.
- **Compiler runtime libraries** follow the same idea one level lower. A processor without a 64-bit division gets a function for it.
- **A hand-written wrapper per model** is simple at first. It becomes expensive when many models exist.

Pitfalls:
- A macro may use its argument twice. Do not pass an expression with a side effect.
- The debugger does not show macros. Look at the preprocessed file.

**Related**
- [Powertrain service libraries](02_powertrain_service_libraries.md)
- [Math libraries](01_math_libraries.md)
- [Three kinds of code](../../../01_Architecture-Overview/01_learning/04_three_kinds_of_code.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
