---
id: ecu-bsw-libraries-n-05-conversion-and-element-libraries
title: Conversion and element libraries
kind: concept
packages: [NeoCEL, NeoCELPrj, NeoCELLCY, NeoSrvPT, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.5.1, 5.5.1.1" }
  code:
    - { package: NeoCEL, path: "NeoCEL/NeoCEL_Compu/neocel_compu_neoparvar.xml" }
    - { package: NeoCEL, path: "NeoCEL/NeoCEL_ArCompu/neocel_arcompu.arxml" }
    - { package: NeoCELPrj, path: "NeoCELPrj/Conversion_NeoCELPrj/conversion_neocelprj_neoparvar.xml" }
    - { package: NeoCELPrj, path: "NeoCELPrj/NeoCELPrj_Hdr/std_type.h" }
    - { package: NeoCELLCY, path: "NeoCELLCY/NeoCELLCY_Hdr/neoptcel_locking.h" }
    - { package: NeoSrvPT, path: "NeoSrvPT/NeoSrvF/neosrvf_limit_inl.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
status: reviewed
---

# Cornell Notes

## Topic: Conversion and element libraries

### Cue Column
- What does a conversion method describe, and in which direction?
- What do you read from a name like `NeoPtCel_t_0p5om40_1`?
- Why do these packages produce no code in the image?
- Where can one physical value become two different raw values?

### Notes Section

#### 1. Essence

```mermaid
flowchart TD
  L["Element library<br/>conversions, units, constants"] --> D["Component descriptions"]
  D --> B["Data stage of the build"]
  B --> H["Headers<br/>raw constants"]
  B --> C["Calibration data<br/>raw values"]
  B --> A["A2L file<br/>formula and unit"]
  H --> I["Image"]
  C --> I
  A --> T["Calibration tool"]
  classDef data fill:#d9f2d9,color:#193c2c
  classDef lib fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class L lib
  class D,H,C,A data
  class B,I,T app
```
*The library is used while building. Only raw numbers reach the image. The formula goes to the calibration tool.*

A fixed-point variable holds a **raw value**, for example 127. The **physical value** may be 23.5 °C. The rule between them
is a **conversion method** (AUTOSAR: `CompuMethod`). It names a formula and a unit.

If every component wrote its own rule for a temperature, two components would soon use different steps for the same signal.
A central library with ready rules prevents this. The same is true for units, constants and common types. This package calls them **central elements**.

[A2L](../../../04_Description-Formats/01_learning/05_a2l.md) shows how a tool reads the formula.

#### 2. In the Reference Package

| Package | What it holds | Scope |
|---|---|---|
| `NeoCEL` | 4,361 conversions, 662 units, 52 constants | Common elements |
| `NeoCELPrj` | About 6,100 conversions, 2,791 system constants, common structures, basic headers | Elements of this project |
| `NeoCELLCY` | A description of how diagnosis test results are converted, one header with older lock names | Small addition to both |

None of these packages has a C file. The conversions are descriptions. The tools read them and the compiler never sees them. The generated header for the
conversions is empty.

`NeoCEL` contains the conversions twice with the same 4,359 numeric rules: once in the package's own NeoParVar format and once as ARXML. So classic components
and AUTOSAR components can use the same rule. Two text tables come on top.

##### A catalogue, not a parts list

Only 331 of the 4,359 numeric rules are used in the NeoParVar files outside the central packages. Together with ARXML files it is 354. The rest is there so
that a developer finds a suitable rule and does not invent a new one. The delivered A2L file contains 232 of the rules.

(Method: exact names in the description files. Files that the build generates count too. Without them the first number is 283.)

##### The formula

A numeric rule converts from physical to raw. It is a fraction with two coefficients above and two below:

`raw = (a0 + a1 × phys) / (b0 + b1 × phys)`

For almost all rules b1 is zero, so this is a straight line. Then a1 / b0 is the number of raw steps per unit.

##### The name

The names carry the formula in a short form:

| Part of `NeoPtCel_t_0p5om40_1` | Meaning |
|---|---|
| `t` | Quantity: temperature |
| `0p5` | Resolution 0.5. The letter `p` is the decimal point |
| `om40` | Offset minus 40 |
| `_1` | Number to tell similar rules apart, for example with another unit |

A small exponent is written with `em`: `1p0em6` is 0.000001. A second family starts with `q` and ends with the unit.

A script compared 4,311 names with their coefficients. In 4,284 cases both agree within two percent. The others differ, for example because
an offset is not in the name. So the name helps to find a rule, but the coefficients decide.

##### Rounding happens at two places

- **In the build.** The data stage converts physical constants to raw constants. For 156 system constants the exact raw value is not a whole number.
  All of them are rounded to the nearest one.
- **At run time.** The common float-to-integer service of `NeoSrvPT` cuts the fraction off and then limits to the target type.

The two rules can differ by one raw step for the same physical value.

##### Standard and package

| Topic | AUTOSAR | NeoParVar in this package |
|---|---|---|
| Element | `CompuMethod` | `SW-COMPU-METHOD` |
| Straight line | Category `LINEAR` | Category `RAT_FUNC` with b1 = 0 |
| Text values | Category `TEXTTABLE` | Category `TAB_VERB` |
| Library of ready rules | No numeric rules prescribed in this chapter | `NeoCEL`, `NeoCELPrj` |

In the ARXML version of `NeoCEL` 4,352 of 4,359 numeric rules use `LINEAR`. The other seven stay `RAT_FUNC`.

#### 3. Worked Example

Take the invented rule `NeoPtCel_t_0p5om40_1`: resolution 0.5 °C, offset −40 °C, stored in a `uint8`.

**The coefficients.** phys = 0.5 × raw − 40, so raw = 80 + 2 × phys. This gives a0 = 80, a1 = 2, b0 = 1, b1 = 0.

**The range.** Raw 0 is −40 °C. Raw 255 is 0.5 × 255 − 40 = 87.5 °C.

**A value between two steps.** 23.3 °C gives 80 + 46.6 = 126.6.

| Where | Rule | Raw | Read back |
|---|---|---|---|
| Constant from the build | Nearest | 127 | 23.5 °C |
| Float converted at run time | Cut off | 126 | 23.0 °C |

A comparison "equal to 23.3 °C" between the two would fail. Compare with a tolerance of at least one step.

**A value outside the range.** 100 °C gives 280.

- With a limiting conversion the result is 255, read as 87.5 °C.
- With a plain cast only the low 8 bits remain: 280 − 256 = 24, read as 0.5 × 24 − 40 = **−28 °C**.

The plain cast turns hot into cold. This is why a conversion to a small type needs a limit.

A better choice for a wide range is `sint16` with a resolution of 0.1.

#### 4. Elsewhere

- **DBC files** for CAN use the same straight line: factor and offset per signal, in the direction from raw to physical.
- **Float signals** need no scaling. They need more memory and do not show their resolution.
- **Unit types** in languages such as C++ can check units while compiling. The rules here are only checked by tools.

Pitfalls:
- Check the direction. Numeric NeoParVar rules go from physical to raw, a DBC factor goes the other way.
- Two rules with the same number can have different units.

**Related**
- [Parameter and variable description](../../../04_Description-Formats/01_learning/02_parameter_variable_description.md)
- [System constants and conditions](../../../04_Description-Formats/01_learning/04_system_constants_and_conditions.md)
- [Powertrain service libraries](02_powertrain_service_libraries.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
