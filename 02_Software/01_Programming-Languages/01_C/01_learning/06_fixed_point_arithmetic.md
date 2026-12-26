---
id: c-n-06-fixed-point-arithmetic
title: Fixed-point arithmetic
kind: concept
packages: [NeoSrvLibs, NeoCdGen]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.3.1.4, 6.5.5, 6.5.7", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen_Simulink" }
status: reviewed
---

# Cornell Notes

## Topic: Fixed-point arithmetic

### Cue Column
- What do resolution and offset say about a raw integer?
- How do you choose a scaling when range and precision compete?
- What happens to the scaling when two values are added, multiplied, divided?
- Why multiply before you divide, and what is the risk?
- How do you round instead of truncating, also for negative numbers?
- When does a controller saturate, and why is that better than wrapping?
- With an FPU on the chip, when is fixed point still useful?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    P["Physical value<br/>12.8 V"] -->|"divide by resolution,<br/>round"| R["Raw integer<br/>12800"]
    R -->|"integer maths<br/>in a wider type"| M["Raw result"]
    M -->|"round, saturate"| S["Stored in 16 bits"]
    S -->|"times resolution"| Q["Physical result"]
```
*The program only sees integers. The resolution is an agreement, kept in names, comments or a data description, never in the value itself.*

**The idea.** A fixed-point number is an integer with an agreed scale:

$$\text{physical} = \text{raw} \times \text{resolution} + \text{offset}$$

With a resolution of 1 mV, raw 12,800 means 12.8 V. An 8-bit temperature with resolution 1 °C and offset −40 °C
covers −40 to 215 °C. When the resolution is a power of two, one writes *Q-format*: Q15 is a signed 16-bit value
with resolution $2^{-15}$, range −1 to just under +1.

**Choosing a scale.** An n-bit unsigned value has $2^n$ steps, so range = resolution × $2^n$. First fix the largest value that may
occur, then take the finest resolution that still fits. A decimal resolution (0.1 °C) is easy to read; a
binary one makes conversion a shift.

**Rules of calculation**

| Operation | Condition | Resolution of the raw result |
|---|---|---|
| a + b, a − b, a < b | Same resolution on both sides (offset too) | Unchanged |
| a × b | Needs up to the sum of both widths | $r_a \times r_b$ |
| a ÷ b | Loses the fraction | $r_a \div r_b$ |

A sum of values with different scales compiles without a warning and is wrong. That is the typical fixed-point bug, so many
teams put unit and scale in the name: `uBatt_mV`.

**Order matters.** `raw / 4096 * 20000` is 0 for every 12-bit value; `raw * 20000 / 4096` keeps the precision, but
the intermediate product needs a wide enough type. Work out its maximum before you write the line.

![A raw value of 1000 out of 4096 at 20000 mV full scale: dividing first gives 0, multiplying first gives 4882 mV.](assets/06_fixed_point_arithmetic-order.svg)
*The same three numbers in a different order: 0 or 4882. Multiply first, in a type that is wide enough.*

**Rounding.** Integer division truncates towards zero (6.5.5). For non-negative values add half the divisor first:
`(x + d / 2) / d`. For signed values the half must have the sign of `x`. A right shift of a
negative value is implementation-defined (6.5.7); the usual arithmetic shift rounds towards minus infinity, so
`-1 >> 1` is −1 while `-1 / 2` is 0. In a filter such a bias adds up.

**Saturation.** A result that does not fit wraps: a request slightly above the maximum becomes a very small one. Control
code limits instead:

```c
static inline uint16_t add_sat_u16(uint16_t a, uint16_t b)
{
    uint32_t sum = (uint32_t)a + b;
    return (sum > UINT16_MAX) ? UINT16_MAX : (uint16_t)sum;
}
```

Converting `float` to an integer truncates, and is *undefined* if the value does not fit (6.3.1.4). Limit before you cast.

**Fixed or floating point?** `float` has about seven significant digits at any magnitude; fixed point has constant absolute
resolution. Fixed point remains the choice for ADC values, bus signals, compact maps, cores without an FPU and
results that must match bit for bit. In computation-heavy code on a core with an FPU, `float` is simpler and often faster.

#### 2. In the Reference Package
- `NeoSrvLibs` holds the AUTOSAR service libraries, among them `Mfx` and `Ifx`, the fixed-point maths and
  interpolation libraries, next to the floating-point ones `Mfl` and `Ifl`.
- Model-generated code calls helpers in `NeoCdGen`: `CodeGen_Simulink` has, for example, division functions with several
  rounding and saturation variants; header variants with and without limitation are chosen by what the generated code
  needs ([Model-generated application code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/08_model_generated_application_code.md)).
- The conversion from raw to physical is not in the C code but in the data description of each unit, from which the
  calibration file is generated
  ([Parameter and variable description](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/02_parameter_variable_description.md)).

#### 3. Worked Example
**Battery voltage from a 12-bit ADC.** Reference 5,000 mV, divider 1:4, full scale at 4,096 counts. So

$$U_{mV} = \text{raw} \times \frac{5000 \times 4}{4096} = \text{raw} \times \frac{20000}{4096}$$

1. *Width:* the largest product is 4,095 × 20,000 = 81,900,000. It needs 27 bits: `uint32_t` is enough, `uint16_t` is not.
2. *Rounding:* add half of 4,096.

```c
uint16_t uBatt_mV(uint16_t raw)      /* raw: 0 ... 4095 */
{
    return (uint16_t)(((uint32_t)raw * 20000u + 2048u) / 4096u);
}
```

3. *Check:* raw 2,621 gives 52,420,000 / 4,096 = 12,797.85. The function returns 12,798; without the rounding term it
   would return 12,797.
4. *Meaning:* one ADC count is 4.88 mV, so the last digit of the result is resolution of the format, not of the measurement.

#### 4. Elsewhere

| Environment | Fixed-point support |
|---|---|
| CMSIS-DSP | `q7_t`, `q15_t`, `q31_t` types and filters |
| ISO/IEC TR 18037 (Embedded C) | `_Fract`, `_Accum`; GCC supports them on some targets |
| MATLAB Fixed-Point Designer | Scaling chosen in the model, C generated |
| CAN databases, A2L files | Factor and offset per signal: the same formula |

**Related**
- [01 Fixed-width and platform types](01_fixed_width_and_platform_types.md) · [14 Bitwise operators and masks](14_bitwise_operators_and_masks.md)
- [Data types on three levels](../../../19_AUTOSAR/03_Software-Components-and-VFB/01_learning/07_data_types_three_levels.md) · [Com](../../../19_AUTOSAR/08_Communication-Stack/01_learning/02_com.md): signals with a scale

### Summary Section
(I write this part myself, from memory, after practising.)
