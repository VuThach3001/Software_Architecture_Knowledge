---
id: ecu-bsw-libraries-n-01-math-libraries
title: Math libraries
kind: concept
packages: [NeoSrvLibs, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SRS_Libraries, section: "6.1.3.1, 6.1.3.3" }
    - { release: R19-11, document: SWS_IFXLibrary, section: "7.4, 7.5, 7.6, 8.4.1" }
    - { release: R19-11, document: SWS_EFXLibrary, section: "8.5.3.3.1, 8.5.3.3.3, 8.5.3.3.4" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Efx/Efx_PT1Calc.c" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Efx/Efx_PT1Typ1Calc.c" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Efx/Efx_Exp_s32_s32.c" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/Mfx/Mfx_Cfg_h.xpt" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs/__Mfx_STC/Mfx_Assembly_Optimization.h" }
    - { package: configuration_output, path: "_neoout/Mfx_Cfg.h" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/neo_MemLay_Cfg_Relocation_Fix.h" }
status: reviewed
---

# Cornell Notes

## Topic: Math libraries

### Cue Column
- Why does each public library function have its own C file?
- What sits between the public name and the machine instructions?
- What decides whether a library function runs from flash or from RAM?
- How does the filter `Efx_PT1Calc` differ from `Efx_PT1Typ1Calc`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  C["Caller<br/>any layer"] --> W["Public function<br/>one C file each"]
  W --> I["Inline body<br/>the algorithm"]
  I --> G["Generic C"]
  I --> D["Device variant<br/>special instructions"]
  CF["Generated settings"] -.-> W
  L["Link step"] -.->|"keeps, places"| W
  classDef app fill:#cfe8ff,color:#152f43
  classDef lib fill:#e6d9ff,color:#302448
  classDef data fill:#d9f2d9,color:#193c2c
  class C app
  class W,I,G,D lib
  class CF,L data
```
*A call passes through a thin public function to one algorithm. The settings and the link step decide the rest.*

AUTOSAR defines six math libraries: `Mfx` and `Mfl` (arithmetic), `Ifx` and `Ifl` (interpolation), `Bfx` (bits)
and `Efx` (filters, controllers and other extended functions). The letters `x` and `l` mean fixed point and
floating point. [Libraries](../../../../../02_Software/19_AUTOSAR/16_Libraries/README.md) explains the functions themselves.

Three rules shape the code. A library is called directly, without a port. It has no init function. It keeps no
state of its own, so the caller passes a pointer to its state.

This note asks a different question: how do about 920 source files become about 310 functions in an image?

#### 2. In the Reference Package

##### Delivery

All six libraries are in `NeoSrvLibs` as source code. There is no prebuilt archive. The project compiles every C file
and puts the objects into one project archive.

| Library | C files compiled | Functions in the image | Of these, run from RAM |
|---|---|---|---|
| `Mfx` | 487 | 172 | 35 |
| `Ifx` | 191 | 50 | 8 |
| `Efx` | 140 | 53 | 7 |
| `Mfl` | 80 | 28 | 2 |
| `Bfx` | 14 | 0 | 0 |
| `Ifl` | 7 | 5 | 3 |

(Files: entries in the compile list. Functions: symbols in the linked program file.)

`Bfx` is zero because all its functions are inline. The compiler puts them into the caller.

##### Why one file per function

A linker takes a whole object file from an archive when something needs one symbol in it. With one function per file,
an unused function costs no memory. The standard recommends this split for that reason. In `Mfx` 320 of 492 functions stay out of
the image.

##### Three layers in the source

1. The **public file**, for example `Efx_PT1Calc.c`. It selects a memory section and contains the function.
2. The **inline body** in a header. Many public functions only call this body.
3. The **device variant**. A header in `__Mfx_STC` selects a folder with a faster body for the target. That folder marks the
   functions it replaces, and the generic body is then skipped. The public name stays the same.

##### What decides the place

A configuration tool generates `_neoout/Mfx_Cfg.h` from a template. It gives each function a location: inline, normal, fast or slow.
"Inline" moves the body into the caller. The other three choices only select the *name* of a memory section.

The link step decides what these names mean. For `Mfx` and `Efx` it reads two entries of the project configuration:

1. A hand-maintained **list** names single functions that shall run from RAM.
2. A **general rule** puts all other functions of these two libraries into flash, also those with the section name for "fast".

A function on the list follows the list, not the general rule. All 55 library functions that run from RAM are on it. In `Mfx`,
22 linked functions are set to "fast". Five of them are in RAM, and those five are on the list too.
So read the linker map to learn the real place, not the library setting.

(Method: the address of each function symbol in the linked program file shows its section. The names were then compared with the list.)

##### Standard and package

| Question | The standard says | This package does |
|---|---|---|
| Files | One file per function is recommended | Yes, with few exceptions |
| First-order filter | `Efx_PT1Calc` uses the *previous* input | The same |
| Second filter form | Not in the R19-11 document | `Efx_PT1Typ1Calc` uses the *current* input |

Both forms are in use. A text search in the compiled files outside the libraries finds 17 calls of the second form. The standard form
is called once by its own name and nine times by the older service name that forwards to it.

#### 3. Worked Example

A first-order low-pass filter (**PT1**) follows its input slowly. Its time constant T1 is the time it needs for 63 % of a step.
We use invented numbers: call period dT = 10 ms, T1 = 80 ms, gain 1.0. The input jumps from 0 to 1,000.

**Step 1: the weight of the old output.** The exact weight is `exp(−dT / T1)`. The library wants the reciprocal of T1
and counts time in microseconds.

1. Reciprocal: 2³² / 80,000 = 53,687.
2. Exponent: 10,000 × 53,687 = 536,870,000. Shifted right by 16 bits: 8,191. As 8,191 / 65,536 this is 0.125.
3. `Efx_CalcTeQ_s32` interpolates in a small table and returns **57,836**. The exact value is 65,536 × 0.8825 = 57,835.3.

**Step 2: one call.** The state holds the output times 65,536. The input part is

(65,536 − 57,836) × 1,000 = 7,700,000

Shifted right by 16 bits this is 117.

**Step 3: more calls.** The old state is multiplied by 57,836 / 65,536 and the input part is added again.

| Call | `Efx_PT1Calc` | `Efx_PT1Typ1Calc` | Exact |
|---|---|---|---|
| 1 | 0 | 117 | 117.5 |
| 2 | 117 | 221 | 221.2 |
| 3 | 221 | 312 | 312.7 |
| 4 | 312 | 393 | 393.5 |
| 5 | 393 | 464 | 464.7 |

Both forms calculate the same numbers here. The standard form delivers them one call later.

A script that repeats the integer steps of the code gives the same table. The output is always rounded down,
because the state is only shifted.

The approximation `Efx_CalcTeQApp_s32` avoids the table: 65,536 − 8,191 = 57,345. The first step is then 124 and not 117.
It is good only when dT is much smaller than T1.

#### 4. Elsewhere

- **CMSIS-DSP** is a well-known open library for Arm cores. It works on blocks of samples, while `Efx` handles one value per call.
- **Compiler options** such as "one section per function" with garbage collection also remove unused functions. Then one file per function
  is not needed.
- **Header-only libraries** leave the choice to the compiler. The code can grow when many callers use the same function.

Pitfalls:
- Do not swap the two filter forms without a test. One call of delay changes a control loop.
- A new `Mfx` name in one component may add a new function to the image.

**Related**
- [Powertrain service libraries](02_powertrain_service_libraries.md)
- [Three-step link](../../../06_Compiler-and-Linker/01_learning/09_three_step_link.md)
- [DSP basics and filter design](../../../../../02_Software/13_Digital-Signal-Processing/01_DSP-Basics-and-Filter-Design/README.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
