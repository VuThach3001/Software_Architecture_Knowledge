---
id: ecu-asw-application-architecture-n-06-system-variability-switches
title: System variability switches
kind: concept
packages: [NeoGConf, NeoSysVar, NeoDELib, NeoESC, NeoDiaApl]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.7.2.4, 4.7.2.5, 5.3.8.2.1" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.6.4, 7.6.7" }
  code:
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_Sy/neogconf_sy_neoparvar.xml" }
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_AR/neogconf_sy_ar_con.arxml" }
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS/neosswts_getswt.c" }
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS_CbF/neosswts_cbf.c" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdSensVdLib/neodelib_stdsensvdlib.c" }
status: reviewed
---

# Cornell Notes

## Topic: System variability switches

### Cue Column
- Why does one software base need variants at all?
- Which question decides between a compile-time and a run-time switch?
- Where are the global system constants declared, and in how many forms?
- Which three stages of the build evaluate a condition?
- How does a software switch get its value at run time?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  Q["Variant decision"] --> C{"When is it<br/>known?"}
  C -->|"before the build"| SC["System constant<br/>removes code"]
  C -->|"at calibration"| CAL["Calibration switch<br/>selects a branch"]
  C -->|"in the plant or workshop"| SW["Software switch<br/>value in non-volatile<br/>memory"]
  SC --> B1["Other binary"]
  CAL --> B2["Same code,<br/>other data"]
  SW --> B3["Same code and data,<br/>other stored value"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class Q,C app
  class SC,CAL,SW svc
  class B1,B2,B3 os
```
*The later the decision is made, the more code has to stay in the control unit.*

**Variability** means that one software base serves several products. A sensor can be present or missing. A function can be
wanted or not. A copy of the software for each product would soon be impossible to maintain, so the differences become
**switches**.

The most important property of a switch is its **binding time**, the moment when its value is fixed:

| | Compile-time | Run-time |
|---|---|---|
| Unused code | Not in the binary | Uses flash memory |
| Run time | No cost | A test at each run |
| Change | New build | New data or a stored value |
| Test effort | Every combination is another binary | All branches are in one binary |

What a system constant, a condition and a predefined variant are is explained in
[System constants and conditions](../../../04_Description-Formats/01_learning/04_system_constants_and_conditions.md). This note shows how they
work for the application.

#### 2. In the Reference Package

##### Where the constants are declared

| Place | Content |
|---|---|
| `NeoGConf_Sy` | One description file with the global constants and their values |
| `NeoGConf_AR` | The same idea for AUTOSAR tools: definitions in one ARXML file, values in a second one |
| `NeoGConf_LN` | Long names, so that a reader understands a short name |
| Description files of the components | Local constants that only one component or package needs |

The names mostly end with `_SY` or `_SC`. The ending tells you that a name is a constant
for the build. It does not tell you the place, because both endings appear in the global file and in component files.

The two forms exist because the application uses two kinds of components. The older kind takes its values from the
description file. The AUTOSAR kind takes them from ARXML.

##### Three stages evaluate conditions

```mermaid
flowchart TB
  V["Global and local<br/>system constants"] --> D["Data stage<br/>removes variables"]
  V --> R["RTE generator<br/>writes condition macros"]
  V --> H["Generated data headers<br/>one macro per constant"]
  D --> G["Generated C data"]
  R --> P["Preprocessor"]
  H --> P
  P --> O["Object code without<br/>the unused parts"]
  G --> O
  classDef os fill:#e0e0e0,color:#222222
  classDef rte fill:#ffe4b3,color:#4a3410
  classDef app fill:#cfe8ff,color:#152f43
  class V,G,O app
  class D,H,P os
  class R rte
```
*The same values reach the code in three ways.*

1. **The data stage** evaluates conditions in the description files. A condition that is false removes the variable.
2. **The RTE generator** evaluates conditions of AUTOSAR components at code generation time (SWS_RTE 4.7.2.4). For conditions that
   are decided at pre-compile time (4.7.2.5), it writes macros whose names start with `Rte_SysCon_` (5.3.8.2.1). The component `NeoESC_Stack` uses them in `#if` lines.
3. **The preprocessor** decides the rest, with `#if` and `#elif` lines in the C files.

You can check the first and the third stage in your own project. The numbers belong to the invented demo project of
[note 01](01_domain_structure.md):

| Step | Demo project |
|---|---|
| Count the global constants, and those with the ending `_SY` or `_SC` | 40 constants, 36 with the ending (90 %) |
| List the variables that are exported only under a condition. Evaluate each condition with a script | 50 variables: 30 conditions are true, 20 are false |
| Look for each name in the generated data file | All 30 are there. Of the 20, 19 are gone |
| Explain each exception | The last one is exported a second time by another component without a condition |
| Search the C files, without comments, for a constant in an `#if` or `#elif` line | 3 of 12 files (25 %) |

So a developer has to write the condition twice: once in the description, for the variable, and once in the C code, for the
statement that uses it. If the two differ, the compiler reports an unknown name, or a variable exists that nobody writes.

##### Calibration switches
The generated code for a sensor shows both worlds together. A feature constant decides with `#if` whether the code for a feature exists. Inside this
code a bit in a calibration parameter decides whether the feature is used. A project can build the feature once and
then try it without a new build. See [note 03](03_device_encapsulation_layer.md).

##### Software switches
The component `NeoSSwtS` in `NeoSysVar` offers a value that can differ between two control units with the same software. A generator reads a
configuration file and creates one identifier and one table entry for each switch. An application function asks for the
value with the identifier.

The value has two possible sources:

- the **calibration data set**, or
- a block in **non-volatile memory**, which keeps its content without power.

One global calibration parameter selects the source. When the memory block is used for the first time, a callback in `NeoSSwtS_CbF` copies the values of the data
set into it. So a new control unit starts with sensible values. If the block cannot be read, the function returns the value of the data set.

A related idea is **variant coding**. A diagnostic tester writes a code into the control unit, the software checks it and stores it in non-volatile
memory. The package `NeoDiaApl` contains the diagnostic side of it. See
[Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md).

##### How to choose

1. Does the difference need other hardware or another partner delivery? Use a **system constant**.
2. Must an engineer try both ways in the vehicle? Use a **calibration switch**.
3. Is the difference known only when the vehicle is built? Use a **software switch** or coding.
4. Does the value change while the engine runs? Then it is not a variant. It is an ordinary **state**.

#### 3. Worked Example
A humidity sensor is optional. All names and numbers are invented. The description has the constants `HUMSENS_SY = 1` and
`NUMTEMP_SC = 1`.

| Element | Condition | Evaluation | Result |
|---|---|---|---|
| Variable `Hum_r` | `HUMSENS_SY == 1` | 1 == 1 | Exists |
| Variable `Hum_tDew` | `(HUMSENS_SY == 1) && (NUMTEMP_SC >= 2)` | true and false | Removed |

```c
void Hum_Proc_100ms(void)
{
#if (HUMSENS_SY == 1)              /* build time */
    if (Hum_swtEna_C != 0) {       /* calibration */
        Hum_r = Hum_Read();
    } else {
        Hum_r = Hum_rDfl_C;
    }
#endif
#if ((HUMSENS_SY == 1) && (NUMTEMP_SC >= 2))
    Hum_tDew = Hum_CalcDew(Hum_r);
#endif
}
```

- With the values above, the binary contains the first block only. The second block and its variable are gone.
- If the developer forgets the second condition in C, the compiler stops: `Hum_tDew` is unknown.
- With `Hum_swtEna_C = 0` the code stays, but the default value is used. No new build is needed.

Now count the test effort. Three independent constants with two values each give 2³ = 8 binaries. Three calibration switches give one
binary with 8 data combinations. The number of cases is the same, but only the first way needs eight builds.

#### 4. Elsewhere

| | Reference package | AUTOSAR post-build variants | Linux Kconfig | Feature flags in web services |
|---|---|---|---|---|
| Bound | Mostly at code generation | At start-up of the control unit | Before the compile step | At run time |
| Unused code | Removed | Stays | Removed or built as a module | Stays |
| Change | New build | Other configuration set | New build | Change on a server |

Post-build variants can put several products into one binary. This saves versions in the plant, but costs memory. Web services
go to the other end: they switch while the program runs, because a server has enough memory and can be observed all the time.

**Related**
- General: [ECU Configuration](../../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md)
- Specific: [System constants and conditions](../../../04_Description-Formats/01_learning/04_system_constants_and_conditions.md) · [Multicore and Variants](../../../14_Multicore-and-Variants/README.md) · [Compiler and Linker](../../../06_Compiler-and-Linker/README.md)
- This topic: [Device encapsulation layer](03_device_encapsulation_layer.md) · [Customer shared software mechanism](05_customer_shared_software_mechanism.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
