---
id: ecu-multicore-and-variants-n-04-system-constants
title: System constants
kind: flow
packages: [NeoGConf, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.6.4, 7.6.5, 7.6.7" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "3.3.4" }
    - { release: R19-11, document: SWS_RTE, section: "4.7.2.2, 4.7.2.4, 4.7.2.5, 4.7.2.6, 4.7.2.7, 5.3.8.2.1" }
  code:
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_Sy/neogconf_sy_neoparvar.xml" }
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_AR/neogconf_sy_ar_con.arxml" }
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_AR/neogconf_sy_ar_val.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecucpartition_ecucvalues.arxml", symbols: [EcucVariationResolver, PredefinedVariantRef] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data/neogconf_sy_dat.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: System constants

### Cue Column
- At which moments of the build is a system constant read?
- Why does the same constant exist in two files?
- How does the RTE generator learn which values are valid?
- Which steps must run again after a change?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    V["Constant<br/>DEMO_FILT_SY = 2"] --> F{"Condition<br/>DEMO_FILT_SY > 0"}
    F -->|true| Y["Element is built"]
    F -->|false| N["Element does not exist<br/>in the binary"]
    classDef os fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,color:#152f43
    class V,F os
    class Y,N app
```
*A system constant is an input of the build, not a variable of the ECU.*

A **system constant** is a named number that conditions of the build refer to. After the build it is gone:
nobody can change it in the finished ECU. AUTOSAR calls the place with a condition a **variation point**
and gives it a *latest binding time*, the last moment at which the decision may fall
(TPS_GenericStructureTemplate 7.6.4). The result 0 means "off", any other result means "on" (7.6.5).

How conditions look in the description files is in
[System constants and conditions](../../04_Description-Formats/01_learning/04_system_constants_and_conditions.md). This note
follows one constant through the build.

#### 2. In the Reference Package

##### One value, two files
`NeoGConf` holds the global constants twice, for two families of tools:

| File | Format | Content |
|---|---|---|
| `neogconf_sy_neoparvar.xml` | Description format of the data stage | 3,967 constants with their values |
| `neogconf_sy_ar_con.arxml` | ARXML | 3,965 declarations |
| `neogconf_sy_ar_val.arxml` | ARXML | 3,965 values in one value set, and one predefined variant |

A script compared both sides. All 3,965 names in the ARXML also exist in the first file, and every value is equal. The
other two constants have only a physical value, no coded one.

If the two files differed, one half of the software would be built for another variant than the other half.
After you change a global constant, always check both.

##### Four readers, one after the other

```mermaid
flowchart TB
    subgraph IN["Inputs"]
        M["Description file"]
        X["ARXML value set"]
    end
    M --> A["1 · Configuration process<br/>which processes are required"]
    X --> R["2 · RTE generator<br/>which RTE code exists"]
    M --> D["3 · Data stage<br/>which variables exist"]
    D --> H["Header with one<br/>macro per constant"]
    R --> C["Rte_Cfg.h with<br/>condition macros"]
    H --> P["4 · Preprocessor<br/>which C lines are compiled"]
    C --> P
    classDef os fill:#e0e0e0,color:#222222
    classDef rte fill:#ffe4b3,color:#4a3410
    class M,X,A,D,H,P os
    class R,C rte
```
*The same number is read at four moments. Each reader decides about something else.*

1. **Configuration process.** Configuration entries can carry a condition too. An important one is the entry with which a component
   requires a process of the schedule. [Note 07](07_customer_replacement_switches.md) shows it.
2. **RTE generator.** It runs at the start of the software build and resolves the variation points of AUTOSAR components with
   the binding time *code generation* (SWS_RTE 4.7.2.4).
3. **Data stage.** It evaluates the conditions of variables and parameters, and writes the constants as macros into headers.
   The global header is `neogconf_sy_dat.h`. Each component also has its own header with the constants it uses.
4. **Preprocessor.** It resolves the rest, in hand-written and in generated code.

##### How the RTE generator finds the values
A value set alone does nothing. Someone must say that it is valid for this ECU. AUTOSAR uses a chain for it
(TPS_ECUConfiguration 3.3.4), and the package follows this chain:

1. `config_ecucpartition_ecucvalues.arxml` has one container `EcucVariationResolver`.
2. It refers to predefined variants: one for the global constants of `NeoGConf`, and more for packages with own constants.
3. Each predefined variant points to its value set.
4. The file list of the generator run contains the ARXML files with the constants.

A new package with own constants needs both: its files in the list, and its variant in the resolver.

##### The macros of the RTE
For a variation point with the binding time *pre-compile*, the generator writes a macro instead of a decision
(SWS_RTE 5.3.8.2.1). The name has the form `Rte_SysCon_<component>_<name>`. Such a macro holds a number or the result of a condition, coded as TRUE or FALSE. A component can use it in `#if` without knowing
the constants behind it.

##### Standard and package

| Binding time | AUTOSAR RTE | Reference package |
|---|---|---|
| Code generation | Resolved by the generator (4.7.2.4) | The same. The data stage does it for old components |
| Pre-compile | Preprocessor statements and macros (4.7.2.5) | The same, plus one header per component |
| Link | Rejected by the RTE generator (4.7.2.6) | Rare |
| Post-build | C statements, all variants in the binary (4.7.2.7) | Not used in these conditions |

##### Which steps run again?

The software is built in two phases, see
[Two-phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md). Phase 1 is the configuration process. The RTE
generator, the data stage, the compiler and the linker belong to phase 2.

| Change | Phase 1 | Phase 2: RTE and data stage | Phase 2: compiler |
|---|---|---|---|
| Value of a constant | Yes, because its entries can depend on it | Yes | All files that include a changed header |
| Condition in one C file | No | No | This file |
| Calibration value in the finished data set | No | No | No |

After each compilation the link follows. If you are not sure whether an entry of phase 1 uses the constant, run phase 1.

#### 3. Worked Example
Invented: the project can choose the filter with `DEMO_FILT_SY`: 0 = none, 1 = simple, 2 = fast.

| Element | Condition | Value 2 | Value 1 | Value 0 |
|---|---|:---:|:---:|:---:|
| Variable `Demo_uFilt` | `DEMO_FILT_SY > 0` | exists | exists | – |
| Process `Demo_Filt_Proc` | `DEMO_FILT_SY > 0` | called | called | – |
| Table for the fast filter | `DEMO_FILT_SY == 2` | exists | – | – |
| C block in `Demo_Filt_Proc` | `#if (DEMO_FILT_SY == 2)` | compiled | – | – |
| Reader in `Demo_Disp` | `#if (DEMO_FILT_SY > 0)` | compiled | compiled | – |

Now a project changes the value from 2 to 0, but the developer of `Demo_Disp` forgot the last condition:

1. Configuration process: the process is no longer required, so no task calls it.
2. Data stage: `Demo_uFilt` and the table disappear.
3. Preprocessor: the code of the filter disappears.
4. Compiler: `Demo_Disp` still reads `Demo_uFilt`. The name is unknown and the build stops.

The error is good news, because it comes at build time. The dangerous case is the opposite one: the reader has a condition and a
silent `#else` branch with a fixed 0. Then the build is green and the display shows 0 forever.

**Count the variants.** With three values here and two other independent constants of two values, there are 3 × 2 × 2 = **12** possible builds.
Nobody tests all of them. So add a constant only if a real project needs both sides.

#### 4. Elsewhere

| Tool | Where the constants live | Moment |
|---|---|---|
| Linux Kconfig | One `.config` file, turned into macros | Before the compiler, also selects files |
| CMake option | Cache variable, `configure_file` | Before the compiler |
| C++ `if constexpr`, templates | In the code | During compilation, all branches are at least parsed |
| Devicetree in Zephyr | Hardware description file | Before the compiler |

Kconfig has something that is missing here: a constant can *depend on* another one, so that impossible combinations cannot be chosen.

**Related**
- [System constants and conditions](../../04_Description-Formats/01_learning/04_system_constants_and_conditions.md)
- [Generated RTE files](../../10_RTE-and-Legacy-Processes/01_learning/04_generated_rte_files.md)
- [Application Architecture](../../12_Application-Software/01_Application-Architecture/README.md): how to choose between the kinds of switches
- [05 · Software switches](05_software_switches.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
