---
id: ar-libraries-n-02-interpolation
title: Interpolation
kind: concept
packages: [NeoSrvLibs, NeoSrvPT, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IFXLibrary, section: "7.6, 8.3, 8.5, 8.5.1.1, 8.5.1.2, 8.5.1.3, 8.5.1.4, 8.5.2.1, 8.5.2.7, 8.5.3.1" }
    - { release: R19-11, document: SWS_IFLLibrary, section: "8.5.1.1" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Ifx/Ifx_Ipo_Inl.h" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Ifx/Ifx_Types.h" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/neo_Ifx<Device>" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Ifl/Ifl_DPSearch_f32.c" }
    - { package: NeoSrvPT, path: "NeoSrvPT" }
    - { package: configuration_output, path: "_neoout/Ifx_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: Interpolation

### Cue Column
- Which two numbers does a data point search return?
- What does the function return left and right of the axis?
- When is it worth splitting search and interpolation?
- How are the values of a map ordered in memory?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  X["Input<br/>133"] --> S["Data point search"]
  A["Axis<br/>0, 100, 200, 400"] --> S
  S --> R["Index 1<br/>ratio 0.33"]
  R --> I["Curve<br/>interpolation"]
  V["Values<br/>50, 70, 110, 90"] --> I
  I --> O["Output<br/>83"]
  R -. "same result" .-> J["Second curve on<br/>the same axis"]
  classDef lib fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef data fill:#d9f2d9,color:#193c2c
  class S,R,I lib
  class X,O,J app
  class A,V data
```
*The search finds the place on the axis. The interpolation uses this place to mix two values. One search can serve several curves.*

Many relations in an ECU are measured, not calculated. They are stored as tables that calibration
engineers can change. A **curve** has one input axis. A **map** has two. The points on an axis are
called **breakpoints**. **Interpolation** calculates the output between two breakpoints.

`Ifx` does this for integers and `Ifl` for 32-bit floats.

![Animated curve look-up in four steps](assets/02_interpolation-curve-look-up.svg)
*Input 133 lies one third of the way between 100 and 200, so the output lies one third of the way between 70 and 110.*

##### Search: index and ratio

The **index** is the breakpoint at or below the input. The **ratio** is the position between
this breakpoint and the next one, from 0 to just below 1:

`ratio = (input − axis[index]) / (axis[index + 1] − axis[index])`

In `Ifx` the ratio is an unsigned 16-bit number in steps of 1/65,536. It is rounded toward zero.
In `Ifl` it is a float.

##### No extrapolation

| Input | Index | Ratio | Output |
|---|---|---|---|
| Below the first breakpoint | 0 | 0 | first value |
| Exactly on a breakpoint | that breakpoint | 0 | its value |
| Above the last breakpoint (N points) | N − 1 | 0 | last value |

The output is held at both ends. A curve that ends too early gives a constant output, not an error.

##### Two ways to call

- **Integrated**: `Ifx_IntIpoCur_s16_s16` searches and interpolates in one call. This is the simple choice.
- **Distributed**: `Ifx_DPSearch_s16` searches once. `Ifx_IpoCur_s16` then uses the result
  for each curve on this axis. Five curves on one engine speed axis need one search instead of five.

A **look-up** variant also exists. It returns a stored value and does not mix two of them. Use it
for tables of modes or gear numbers, where 2.4 has no meaning.

#### 2. In the Reference Package

| Question | The standard says | This package does |
|---|---|---|
| How to search the axis | Only the result is defined | Estimates a start index from the input's position in the axis range, then steps up or down |
| Search result | Structure with index and ratio, not to be accessed directly | Aligned to 4 bytes and copied as one 32-bit value |
| Rounding of the curve output | Intermediate results are rounded toward zero. The quantization error shall not be compensated | Rounds down, on rising and falling parts. On rising parts it corrects the cut ratio |

For an evenly spaced axis the estimate of `Ifx` is right or one step too high. A strongly uneven axis needs
more steps, so the run time depends on the calibration data.

Rounding down is the normal case. The stored ratio is itself rounded, so the result is sometimes
one higher. This is rare for close values and more frequent when the two values lie far apart.

The 32-bit copy matters when a second core or a higher-priority task reads the structure. It never sees
the new index together with the old ratio.

The AUTOSAR names are rare in component source files: six direct `Ifx` calls and one `Ifl` call. (Counted
in `.c` files without comments, without the libraries themselves and without generated code.)
Most curves go through the older powertrain service library in `NeoSrvPT`. One of its common curve functions
takes a single pointer to a block: number of points, axis, values. A small wrapper limits the input to
16 bits, splits the block and calls the AUTOSAR function.

#### 3. Worked Example

The curve has the axis 0, 100, 200, 400 and the values 50, 70, 110, 90. The input is 133.

1. **Estimate:** 133 × 4 / 400 = 1.33, so the search starts at index 1.
2. **Search:** 100 is below 133 and 200 is above it. Index 1 is right.
3. **Ratio:** 33 / 100. Stored as 33 × 65,536 / 100 = 21,626 (the rest is cut off).
4. **Mix:** 110 − 70 = 40. The code adds one to the ratio when the values rise:
   40 × 21,627 / 65,536 = 13.2, rounded down to 13.
5. **Output:** 70 + 13 = 83. The exact value is 83.2.

Why add one? Take input 190. The stored ratio is 58,982, slightly less than 0.9. Without the
correction, 40 × 58,982 / 65,536 = 35.9998 is cut to 35 and the output is 105. With it, the output is 106,
which is exact. A library that follows the wording of the standard would return 105.

| Input | Exact | Output | Reason |
|---|---|---|---|
| −20 | – | 50 | held at the first value |
| 200 | 110 | 110 | on a breakpoint |
| 233 | 106.7 | 106 | falling part: 110 − 3.3, rounded down. Rounding −3.3 toward zero would give 107 |
| 500 | – | 90 | held at the last value |

##### A map

The X axis is 1,000 and 2,000. The Y axis is 10, 20, 30. All Y values of the first X point are stored first:
100, 140, 160, then 120, 180, 220 for the second X point.

For X = 1,500 and Y = 15 both ratios are 0.5:

1. Along Y at X = 1,000: halfway between 100 and 140 is 120.
2. Along Y at X = 2,000: halfway between 120 and 180 is 150.
3. Along X: halfway between 120 and 150 is **135**.

Now store the same table row by row in the other direction: 100, 120, 140, 180, 160, 220.
The same call returns 140. Nothing crashes and the number looks plausible. This is why
the storage order must match between the calibration description and the call.

#### 4. Elsewhere

- **Simulink** has lookup table blocks. They let you choose extrapolation, which the AUTOSAR functions do not offer.
- **NumPy** offers `numpy.interp`. It also holds the end values by default, so it is handy for checking a curve on a PC.
- **A polynomial** needs less memory than a table. It is harder to calibrate, because one coefficient changes the whole curve.

Pitfalls:
- Every breakpoint must be higher than the one before. The search does not check it.
- Pass the number of points, not the last index.

**Related**
- [Fixed and float math](01_fixed_and_float_math.md)
- [Measurement and calibration support in the RTE](../../04_RTE/01_learning/08_measurement_and_calibration_support.md)
- [Libraries around the AUTOSAR stack](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/16_Libraries/README.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
