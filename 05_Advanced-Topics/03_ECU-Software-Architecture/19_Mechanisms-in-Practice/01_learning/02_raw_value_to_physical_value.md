---
id: ecu-mechanisms-in-practice-n-02-raw-value-to-physical-value
title: From raw value to physical value
kind: concept
packages: [NeoComVeh, NeoCEL, NeoSrvLibs, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.5.1.1, 5.5.1.6" }
    - { release: R19-11, document: SWS_RTE, section: "4.3.7" }
    - { release: R19-11, document: SWS_COM, section: "7.2.3" }
    - { release: R19-11, document: SWS_MFXLibrary, section: "8.5.9" }
  code:
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: NeoCEL, path: "NeoCEL/NeoCEL_Compu" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Mfx" }
    - { package: configuration_output, path: "_neoout" }
  ref:
    - { title: "ISO/IEC 9899, Programming languages: C" }
status: reviewed
---

# Cornell Notes

## Topic: From raw value to physical value

### Cue Column
- What is the difference between raw, physical and internal value?
- How do I get the integer formula from two scalings?
- Why multiply first and divide last?
- Which two numbers must never pass through the formula?
- How do two measurements separate a wrong factor from a wrong offset?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  R["Raw value<br/>130 in one byte"] -->|"x 0.5, then - 40"| P["Physical value<br/>25.0 °C"]
  P -->|": 0.1"| I["Internal value<br/>250"]
  R -->|"x 5, then - 400"| I
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#17324d
  classDef phy fill:#d9f2d9,color:#193c2c
  class R svc
  class I app
  class P phy
```
*The software takes the short way below. The physical value exists only in our heads, in the documents and in the tool.*

One quantity has three forms:

- The **raw value** is the integer on the bus or in a register.
- The **physical value** has a unit, for example 25.0 °C.
- The **internal value** is the integer in the variable of the application.

Two numbers connect an integer with the physical value:

- physical = integer × **factor** + **offset**
- integer = (physical − offset) / factor

The factor is also the **resolution**: the physical step of one bit. With the same number of bits, a smaller factor gives finer steps but a smaller range.

General topics: [Communication Stack](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md) ·
[Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md).

#### 2. In the Reference Package

##### Who knows the scaling

| Knowledge | Place |
|---|---|
| Scaling on the bus | Network files in `NeoComVeh/NeoComScl_NetMtrx` |
| Scaling of the application variable | Mapping file in the same folder |
| Ready conversion rules | `NeoCEL` |
| Integer arithmetic | `Mfx` in `NeoSrvLibs` |
| The final formula | Generated conversion code in `_neoout` |

The generator reads both scalings and calculates one integer formula. So check the generated numbers with your own calculation.

##### Step 1: combine two scalings

Put the first formula into the second one:

- multiplier = bus factor / internal factor
- summand = (bus offset − internal offset) / internal factor
- internal value = raw × multiplier + summand

All names and numbers in this note are invented.

| Signal | Bus | Internal | Multiplier | Summand |
|---|---|---|---:|---:|
| `Demo_FanSpdReq` to `FanDemo_rReq` | 0.5 %, offset 0 | 0.1 % | 0.5 / 0.1 = 5 | 0 |
| `Demo_TAmb` to `FanDemo_tAmb` | 0.5 °C, offset −40 °C | 0.1 °C | 5 | −40 / 0.1 = −400 |

A description often stores the factor as a fraction, **numerator / denominator**. AUTOSAR calls this rule a `CompuMethod`. Read
the direction first: a rule can go from integer to physical, or from physical to integer. For 0.1 % per bit the fraction is
1/10 in one direction and 10/1 in the other.

##### Step 2: calculate with integers

**Multiply first, divide last.** The fan output needs a timer value from 0 to 255 for 0 to 100.0 %. So timer value =
internal × 255 / 1000. With the internal value 450 (45.0 %):

| Order | Calculation | Result |
|---|---|---:|
| Divide first | 450 / 1000 = 0, then 0 × 255 | 0 |
| Multiply first | 450 × 255 = 114750, then / 1000 | 114 |
| Multiply first, round | (114750 + 500) / 1000 | 115 |

**Rounding.** The exact result is 114.75. An integer division in C cuts the fraction off, towards zero. To round, add half of the divisor
before the division. For a negative number *subtract* the half: −8 / 5 is −1.6, and (−8 − 2) / 5 gives the correct −2.

**Overflow in between.** 114750 does not fit into 16 bits (maximum 65535). If the product is stored in a `uint16`, 114750 − 65536 =
49214 remains. The result is 49, not 114. Use a wider type for the product.

**Overflow of the target.** A temperature with 0.001 °C per bit in a `sint16` reaches only 32.767 °C. The value 87.5 °C needs
87500. Without a limiter, 87500 − 65536 = 21964 remains, which looks like a credible 21.964 °C. With a limiter you see 32767. Both
are wrong, but the limiter is easier to recognise.

##### Step 3: numbers that are not measurements

- **Text values** have no formula. Each number has a meaning, for example 0 = off and 1 = on. The conversion is a table or a chain
  of comparisons. Decide also what happens with a number that is not in the table.
- **Special raw values** share the range with the measurement. For `Demo_FanSpdReq` 0 to 200 is the range, 254 means "error" and
  255 "not available". Test them **before** the formula. Otherwise 255 becomes 255 × 5 = 1275, a request of 127.5 %.
- The numbers 201 to 253 have no meaning here. The receiver must treat them as out of range.

What the application gets in these cases is the subject of [note 03](03_signal_quality_and_substitute_values.md).

##### Step 4: the sending direction

The formula is reversed: raw = (internal − summand) / multiplier. Three points are different:

1. The division loses information. Internal 454 (45.4 %) is 454 / 5 = 90.8. Rounded this is 91, and the receiver reads 45.5 %.
2. Limit the result to the last normal raw value, here 200. Otherwise a value that is too large becomes 254 and means "error".
3. "No value" is a decision, not a calculation. The sender writes 255 on purpose.

##### Find the cause

Measure at **two** raw values. One value is not enough, because a factor and an offset error can look the same.

| Symptom | First look | Reason |
|---|---|---|
| Raw 0 is right, the error grows with the raw value | Bus factor | Wrong **factor** on the bus side |
| Physical 0 is right, the error grows with the physical value | Internal factor, units | Wrong internal **factor**, or a unit such as km/h and m/s |
| The same difference everywhere | Offsets | Wrong **offset** |
| 8 bits: right up to raw 127, from raw 128 too low by 256 × multiplier | Data type of the signal | Wrong **sign**: an unsigned byte is read as signed |
| 8 bits: positive values right, negative values too high by 256 × multiplier | Data type of the signal | The reverse: a signed byte is read as unsigned |
| A small change makes a very large jump, only for signals over 8 bits | Byte order | **Bytes swapped**: 500 = 01F4 hex is read as F401 hex = 62465 |
| Exactly 127.0 % or 127.5 % | Evaluation of 254 and 255 | Special value went through the formula |
| Often a little too low (negative values: too high) | Division | Cut off, not rounded |
| The function works, only the tool shows a wrong value | Conversion rule of the tool | Wrong rule or wrong direction in the description |

#### 3. Worked Example

The frame `00 00 5A 82 00 00 00 00` arrives.

| Signal | Raw | Physical | Internal |
|---|---:|---|---|
| Byte 2, fan request | 5A hex = 90 | 90 × 0.5 = 45.0 % | 90 × 5 = **450** |
| Byte 3, ambient temperature | 82 hex = 130 | 130 × 0.5 − 40 = 25.0 °C | 130 × 5 − 400 = **250** |

**Three wrong builds.** You send the raw values 80 and 130. The right internal values are 0 and 250.

| Build | At raw 80 | At raw 130 | Multiplier = difference / 50 | Summand |
|---|---:|---:|---|---|
| Right | 0 | 250 | 250 / 50 = 5 | 0 − 80 × 5 = −400 |
| A | 400 | 650 | 250 / 50 = 5 | 400 − 80 × 5 = 0 |
| B | −240 | −140 | 100 / 50 = 2 | −240 − 80 × 2 = −400 |
| C | 0 | −1030 | −1030 / 50 = −20.6 | not a straight line |

- **A:** the multiplier is right and the summand is 0. The offset is missing.
- **B:** the summand is right and the multiplier is 2. The bus factor is wrong: 2 × 0.1 = 0.2 instead of 0.5.
- **C:** raw 80 is right, raw 130 is not. The byte was read as signed: 130 − 256 = −126, and −126 × 5 − 400 = −1030. The
  error is 1280, which is 256 × 5.

#### 4. Elsewhere

**AUTOSAR.** A `CompuMethod` describes the rule. The category `LINEAR` has two numbers above and one below the fraction line,
`TEXTTABLE` has texts, and `SCALE_LINEAR_AND_TEXTTABLE` has both (TPS_SoftwareComponentTemplate 5.5.1.1). The last one fits a signal
with special values (5.5.1.6). If two ports have different linear scalings, the RTE generator derives the conversion from both rules
(SWS_RTE 4.3.7). Com does not scale. It corrects only the byte order and the sign (SWS_COM 7.2.3).

**Libraries.** The fixed-point library `Mfx` has one function that multiplies, divides, rounds and limits
(SWS_MFXLibrary 8.5.9). It prevents most mistakes of step 2.

**Floating point.** The factor 0.1 can be used directly, with a very small error because 0.1 has no exact binary form. But the raw value on the bus is still an integer. So rounding,
limits and special values stay your work.

**Related**
- [01 · Why a change has no effect](01_why_a_change_has_no_effect.md) · [06 · An analog sensor, step by step](06_analog_sensor_step_by_step.md)
- [Com Services](../../11_Basic-Software/04_Com-Services/README.md) · [Libraries](../../11_Basic-Software/16_Libraries/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
