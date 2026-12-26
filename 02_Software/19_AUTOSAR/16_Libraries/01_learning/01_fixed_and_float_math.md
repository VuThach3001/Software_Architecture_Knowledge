---
id: ar-libraries-n-01-fixed-and-float-math
title: Fixed and float math
kind: concept
packages: [NeoSrvLibs, NeoSrvPT, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_MFXLibrary, section: "7.1, 7.2, 7.5, 7.6, 8.3, 8.5.1, 8.5.6, 8.5.7, 8.5.8, 8.5.9, 8.5.10, 8.6.4" }
    - { release: R19-11, document: SWS_MFLLibrary, section: "8.5.1, 8.5.18" }
    - { release: R19-11, document: SWS_EFXLibrary, section: "8.5.1, 8.5.12, 8.5.14, 8.5.22" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Mfx" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Mfl_AR/Mfl_Conversion_Inl.h" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Mfl_AR/Mfl_Cvrt_f32_s32.c" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Efx" }
    - { package: NeoSrvPT, path: "NeoSrvPT" }
    - { package: configuration_output, path: "_neoout/Mfx_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Mfl_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: Fixed and float math

### Cue Column
- What does a library addition do when the sum does not fit?
- How do `Div`, `RDiv` and a shift right differ for negative numbers?
- Why does one `MulDiv` call beat a multiplication followed by a division?
- What happens to a float value that is too large for the integer type?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Inputs<br/>30,000 and 5,000<br/>(sint16)"] --> B["Widen<br/>to 32 bits"]
  B --> C["Add<br/>35,000"]
  C --> D{"Fits the<br/>result type?"}
  D -- yes --> E["Return the sum"]
  D -- no --> F["Return the limit<br/>32,767"]
  classDef lib fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class B,C,D,E,F lib
  class A app
```
*A library addition calculates in a wider type first and then limits the result. A plain C conversion back to 16 bits would typically give −30,536.*

A **fixed-point number** is an integer with an agreed scale. With 8 fractional bits, the raw value
640 means 640 / 256 = 2.5. The scale is not stored in the variable. It lives in the design.

AUTOSAR splits the math functions over three libraries:

| Library | Works on | Examples |
|---|---|---|
| Mfx | integers and fixed-point numbers | add, divide, limit, absolute value |
| Mfl | 32-bit floats | conversion, rounding, minimum, filters |
| Efx | integers, often with memory between calls | low-pass filter, ramp, debounce, limiter |

The name tells the types: `Mfx_Add_s16s16_s16` takes two `sint16` and returns a `sint16`.
A library call is a normal function call. It uses no port and no RTE.

##### Saturation instead of wrap-around

**Saturation** means that a result outside the type becomes the nearest limit of the type.
A torque sum that is too large stays large. With wrap-around it could become negative.
The price is silence: the caller is not told that the limit was hit.

##### Two kinds of rounding

| Exact value | Toward zero (`Div`, `MulDiv`) | Rounded off (`RDiv`, `RMulDiv`) |
|---|---|---|
| 3.5 | 3 | 4 |
| −3.5 | −3 | −4 |
| −37.5 | −37 | −38 |

A shift right follows a third rule. `Mfx_MulShRight` keeps the sign bit, so it rounds **down**:
−3 shifted right by one gives −2, while −3 divided by 2 gives −1.

##### Division by zero has a defined result

The Mfx division returns the largest value of the type when the dividend is zero or positive, and the
smallest value when it is negative. No error is reported, because the library has no error
reporting at all. Check the divisor yourself when zero means "sensor broken".

#### 2. In the Reference Package

`NeoSrvLibs` holds the libraries. A public function is a thin wrapper around a private inline
function. A generated setting per function decides where it goes: normal memory, fast memory,
slow memory, or inline at the caller.

| Question | The standard says | This package does |
|---|---|---|
| Form of a library function | Ordinary or inline function; macros should be avoided | Both forms; one device variant replaces selected inline functions, for example by saturating instructions |
| Placement of Mfx functions | Not fixed | 466 normal and 25 fast; the fast ones are divisions, `MulDiv` and `MulShRight` |
| Functions with a scale argument (`Mfx_AddP2_…`) | Defined | Present in the library, but none is in the linked image |
| NaN (not a number) converted to an integer | No rule in the two conversion families | `Mfl_FloatToIntCvrt_…` returns 0. `Mfl_Cvrt_…` to a signed type returns a limit of the type, as if the value were too large |

The linker keeps only used functions: 172 Mfx functions are in the linked image.

Most component code does not use the AUTOSAR names. It calls an older powertrain service library
in `NeoSrvPT`. Its three forwarding headers contain 389 one-line macros that forward an old name to a function
of the AUTOSAR libraries, 169 of them to Mfx. (Counted as `#define` lines without comments; 29 of the 389
go straight to a private inline function.) Old code that uses these names gets the same saturation rules
without being rewritten.

#### 3. Worked Example

##### Scaling a value: 1,200 × 900 / 1,000

All values are `sint16`. The exact result is 1,080.

| Way | Steps | Result |
|---|---|---|
| Multiply, then divide | 1,080,000 saturates to 32,767; 32,767 / 1,000 | 32 |
| Divide, then multiply | 1,200 / 1,000 = 1; 1 × 900 | 900 |
| `Mfx_MulDiv_s16s16s16_s16` | 1,080,000 is kept in 32 bits; then / 1,000 | 1,080 |

The first two ways use only correct functions and still give a wrong answer. `MulDiv` limits the
result once, at the end. The 32-bit version of the function keeps the product in 64 bits.

Rounding is the next choice. For 1,234 × 567 / 1,000 the exact value is 699.678:
`MulDiv` returns 699 and `RMulDiv` returns 700.

##### From float to fixed-point

Convert 12.34 to a `sint16` with 8 fractional bits, using `Mfl_Cvrt_f32_s16(12.34, 8)`:

1. Multiply by 2⁸: 12.34 × 256 = 3,159.04.
2. Round toward zero: 3,159.
3. Check: 3,159 / 256 = 12.3398. The error is smaller than one step (1/256 ≈ 0.0039).

Now convert 200.0 the same way. 200 × 256 = 51,200 does not fit, so the result is 32,767.
Read back, that is 127.996. The chosen scale cannot represent more than this value.

##### Adding two different scales

Raw 40 with 4 fractional bits is 2.5. Raw 7 with 2 fractional bits is 1.75.
Adding 40 + 7 is meaningless. First bring the second value to 4 fractional bits: 7 × 4 = 28.
The sum is 68, which is 68 / 16 = 4.25. With 3 fractional bits the result is 34. This is
what `Mfx_AddP2_s16s16_s16(40, 7, 4, 2, 3)` is specified to calculate.

#### 4. Elsewhere

- **C23** offers checked functions such as `ckd_add`. They report an overflow instead of limiting the
  result. Choose this when the caller must react.
- **Embedded C** (ISO/IEC TR 18037) adds saturating fixed-point types to the language, on compilers that support it.
- **Float everywhere** removes most scaling work. A 32-bit float still has only 24 bits
  of precision: 16,777,217 becomes 16,777,216.

Pitfalls:
- Saturation hides design errors. In tests, look for signals that sit exactly at a type limit.
- Do not replace a signed division by a shift. Negative values round differently.

**Related**
- [Interpolation](02_interpolation.md)
- [Bit handling](03_bit_handling.md)
- [Libraries around the AUTOSAR stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/16_Libraries/README.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
