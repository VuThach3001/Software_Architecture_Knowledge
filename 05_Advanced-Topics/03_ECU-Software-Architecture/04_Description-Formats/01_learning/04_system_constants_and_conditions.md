---
id: ecu-description-formats-n-04-system-constants-and-conditions
title: System constants and conditions
kind: concept
packages: [NeoESC, NeoDELib, NeoFieDataMngt, NeoAirMod, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.6.4, 7.6.5, 7.6.7, 7.7.3" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "3.3.4" }
    - { release: R19-11, document: TPS_FeatureModelExchangeFormat }
  code:
    - { package: NeoESC, path: "NeoESC/__NeoESC/NeoESC_SwSystemconsts.arxml" }
    - { package: NeoESC, path: "NeoESC/__NeoESC/NeoESC_PredefinedVariants.arxml" }
    - { package: NeoDELib, path: "NeoDELib/__NeoDASwCpt/neodaswcpt_systemconstantvalueset.arxml" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/__NeoFieDataMngt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
status: reviewed
---

# Cornell Notes

## Topic: System constants and conditions

### Cue Column
- What is a system constant, and what is it *not* (a calibration parameter, a C macro)?
- Where are system constants declared, and where do they get their values — on the AUTOSAR side and on the MSR side?
- What is a condition (`SW-SYSCOND`), and what can it switch on or off?
- Which binding times can a condition have, and which one dominates in the package?
- How does a system constant reach the C code, and what stops two components from disagreeing on its value?
- Why does the generated data code contain almost no `#if` on system constants?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SC["SwSystemconst<br/>name, type, limits"] --> VS["SwSystemconstantValueSet<br/>name = value"]
    VS --> PV["PredefinedVariant<br/>one column of values"]
    PV --> EV["EvaluatedVariantSet<br/>the approved variants"]
    SC --> F["ConditionByFormula<br/>e.g. NUM_CYL == 4"]
    F --> VP["VariationPoint<br/>on a port, runnable, parameter …"]
    VS -.->|"evaluated at its binding time"| VP
```
*A system constant is an operand; a condition is a formula over operands; a variation point keeps or drops an element; a predefined variant is one consistent set of values.*

A **system constant** is a named value that selects a variant of the software — number of
cylinders, sensor type, whether a function exists. AUTOSAR defines it as `SwSystemconst`: in
essence a name-value pair with data properties (TPS_GenericStructureTemplate 7.6.7); values are
always stored as internal values. It is not a calibration parameter: it cannot change in the
vehicle, because it decides what is *built*.

A **variation point** attaches a condition to an element: a `ConditionByFormula` over system
constants, evaluated to true or false. Its **binding time** says when the decision is taken —
system design, code generation, pre-compile or link time for "pre-build" variation points,
or post-build (GST 7.6.4 and 7.6.5). Values come in **value sets**, grouped into
**predefined variants**, and the set of approved variants is an **evaluated variant set**
(GST 7.7.3). For ECU configuration, a variation resolver picks the predefined variant
(TPS_ECUConfiguration 3.3.4). The same idea outside AUTOSAR is a feature model
(TPS_FeatureModelExchangeFormat) or a Kconfig file.

#### 2. In the Reference Package

##### Two worlds, one idea
| | AUTOSAR side (ARXML) | MSR side (`*_neoparvar.xml`, `*_confdata.xml`) |
|---|---|---|
| Declarations | `SW-SYSTEMCONST` in 6 files (`*_SwSystemconsts.arxml` and similar) | declarations in the neoparvar files |
| Values | `SW-SYSTEMCONSTANT-VALUE-SET`s and `PREDEFINED-VARIANT`s, each kind in 8 files | values given in the declarations, as coded or as physical values |
| Conditions | variation points in 219 package files | `SW-SYSCOND` in neoparvar and confdata files |

An example of the AUTOSAR side: `NeoESC/__NeoESC/NeoESC_SwSystemconsts.arxml` declares constants with
long names and data properties; `NeoESC/__NeoESC/NeoESC_PredefinedVariants.arxml` assigns their values in
one value set. `NeoDELib/__NeoDASwCpt` and `NeoFieDataMngt/__NeoFieDataMngt` follow the same pattern. The
`__<Package>` folder seems to be each package's place for package-wide descriptions.

##### Binding times in use

```mermaid
flowchart LR
    SD["system design"] --> CG["code generation"]
    CG --> PC["pre-compile"]
    PC --> LT["link"]
    LT --> PB["post-build"]
```
*Binding times of a condition, earliest to latest. In the package's ARXML the generators decide most `SW-SYSCOND` conditions, at code generation.*

##### What conditions guard
In the neoparvar files, conditions sit almost always on **references**, not on declarations:
on variable references, on accessed variables, and on references to services,
calibration parameters and system constants. So a
component's interface changes with the variant: it reads a signal only if a sensor exists,
calls a service only if a function is built. The formulas compare constants with numbers: a
single `(SC == n)`, or several comparisons combined
with `&&` or `||`; others use `!=`, `>`, `>=` or test a constant alone.

##### From description to C
The data stage turns each system constant into a C macro in the `_dat.h` of every component
that uses it (section "Declaration of System Constants"). The same constant
is repeated in every user's header, so a build has more definitions than distinct names. Each definition is guarded so that a second, different
value is a compile error (see the worked example).

The conditions themselves hardly reach C: the `#if` lines of the merged data C file
do not compare values. Together with the dominant binding time, this suggests
that the generators evaluate the conditions and emit only what survives (to verify on one
condition). Hand-written C can still test the generated macros with `#if` where a variant
must stay open until compile time (to verify how often it does).

> [!WARNING]
> A system constant with two different values in two descriptions does not fail in the
> description tools: it fails at compile time, in whichever translation unit includes both
> headers first. Read the compiler error's macro name, then search the descriptions.

#### 3. Worked Example
The guard pattern, self-written for an invented constant:

```c
/* in demo_a_dat.h and again in demo_b_dat.h */
#ifndef DEMO_NUM_CYL
#define DEMO_NUM_CYL (4L)
#elif (DEMO_NUM_CYL != (4L))
#error "DEMO_NUM_CYL: two different values"
#endif
```

Case 1: both components were generated with 4. The first header defines it, the second sees
it defined and equal — nothing happens. Case 2: component B's description still says 6
because it was taken from another project. A C file that includes `demo_a_dat.h` and then
`demo_b_dat.h` stops with the error. The fix is in the description, not in C: correct B's value
set and regenerate. Then the name has one value in all headers.

#### 4. Elsewhere

| | Reference package | Kconfig (Linux, Zephyr) | CMake options |
|---|---|---|---|
| Declaration | `SwSystemconst` / `SW-SYSTEMCONST` | `config FOO` with type and range | `option()` / cache variable |
| Values | value sets, predefined variants | `.config`, defconfig files | `-D` on the command line, presets |
| Conditions | `SW-SYSCOND` formulas | `depends on`, `if` blocks | `if()` in CMake, `#if` in C |
| Reaches C as | guarded macro in `_dat.h` | `autoconf.h` macros | `configure_file()` header |
| Binding time | mostly code generation | configure time, then pre-compile | configure time |

Kconfig adds what the package's MSR side lacks: one place that holds every value, and a tool
that refuses inconsistent combinations before anything is generated.

**Related**
- General: [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md) · [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md)
- Specific: [Multicore and Variants](../../14_Multicore-and-Variants/README.md) (system constants, software switches)
- This topic: [Parameter/variable description](02_parameter_variable_description.md) · [Component config data and labels](03_component_config_data_and_labels.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
