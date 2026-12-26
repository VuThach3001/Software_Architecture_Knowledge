---
id: ecu-code-generation-n-06-calibration-and-measurement-data-code
title: "Calibration and measurement data code: the data stage"
kind: flow
packages: [generated_intermediates, configuration_output, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9, 4.2.9.3, 4.2.9.4" }
    - { release: R19-11, document: TR_Methodology, section: "2.9" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/data", symbols: [_merged_dat.c, _epk.c, pta_vect.c] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data", symbols: ["<unit>_dat.h", "<unit>.d", "<lib>_comp.h"] }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data", symbols: [mapping_d.adx, mapping_h_c.adx, data_c_files.lst, data_header_files.lst] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_lists/neoparvar_files.lst" }
    - { package: logs, path: "build.log", symbols: [data.eos, data.msrdatavalidate, data.data, data.neoparvalospgen, data.msra2lgen] }
status: reviewed
---

# Cornell Notes

## Topic: Calibration and measurement data code: the data stage

### Cue Column
- What does the data stage read, and which of its actions run at the same time?
- Which three C files does it write, and what goes into each?
- What is in a `<unit>_dat.h`, and why does it guard every constant against a second definition?
- How are calibration parameters reached through a pointer table, and in which sections do table and pointer live?
- What are the many `.bss.…` sections in the merged data file for?
- Which part of the data code is only ever read by the A2L file, not by the software?
- How does AUTOSAR describe the same job for RTE-managed data?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    DD["Data descriptions per unit<br/>variables, parameters, constants"] --> G["Data code generator"]
    CD["Calibration values<br/>and variant data"] --> G
    G --> DEF["one C file with all definitions<br/>and initial values"]
    G --> DECL["one header per unit<br/>declarations and constants"]
    G --> MAP["mapping data for the<br/>A2L description"]
    DEF --> CC["compile and link"]
    DECL --> CC
    CC --> ELF["image with addresses"]
    ELF --> A2L["A2L: names, types, addresses"]
    MAP --> A2L
```
*Calibration and measurement need the same data in two forms: as C for the ECU and as a description with addresses for the calibration tool.*

An engine ECU has tens of thousands of variables that engineers want to **measure** and
tens of thousands of parameters (characteristic values, curves, maps) they want to
**calibrate** while the engine runs. Both need three things: storage in the right memory,
declarations that the C code can use, and a description that a calibration tool can read
(names, types, conversion, address). AUTOSAR covers this for data that the RTE manages: the
RTE generator emits measurement and calibration support data (SWS_RTE 4.2.9, 4.2.9.4), and
calibration parameters can be accessed in several ways such as direct ROM access or
through RAM-based copies (4.2.9.3). The methodology adds a flat map of instance names for
the description (TR_Methodology 2.9). Most of an engine ECU's data, however, belongs to
legacy units that never pass through the RTE, so a separate data stage generates it.

#### 2. In the Reference Package

```mermaid
gantt
    title Data stage of the demo build, minutes from its start (invented times)
    dateFormat mm:ss
    axisFormat %M:%S
    section data
    data.eos load and model 2 min        :a1, 00:00, 120s
    data.msrdatavalidate 10 min          :a2, 02:00, 600s
    data.data code generation 6 min      :a3, 02:00, 360s
    data.neoparvalospgen 1 min              :a4, 02:00, 60s
    data.msra2lgen 7 min                 :a5, 03:00, 420s
```
*The data stage's five actions with the invented times of the [demo build](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md): after the model is loaded, the other four run side by side.*

##### Inputs
`data.eos` gathers the descriptions: 1,396 NeoParVar files (the per-unit data
descriptions; list in `_neogen/neobuild/filegroup/src_lists/neoparvar_files.lst`), those written by
the configuration generators and by the RTE generator, the platform and customer
definition bases, the calibration adjustment list, codeword and variant-coding data. It
builds one in-memory data model and saves it
under `_neogen/neobuild/module/data/xmo`. `data.msrdatavalidate` checks the model, the longest action of the stage.
`data.data` then runs the generator over all component fragments with many
generation strategies; each kind of output file is one strategy (for example the merged C file
or the data headers). The message code of [note 07](07_message_headers.md)
comes out of the same run.

##### Outputs
| File | Files | Content (own words) |
|---|---|---|
| `src_files/data/_merged_dat.c` | 1 | Definitions and initial values of all variables, parameters and constants of all units |
| `src_files/data/pta_vect.c` | 1 | Per-feature type definitions for the pointer tables, mostly empty blocks |
| `src_files/data/_epk.c` | 1 | The data-set identifier string in its own section |
| `includes/data/<unit>_dat.h` | 1,775 | Declarations, structure types and system constants per unit |
| `includes/data/<lib>_comp.h`, `*.d` | 2 + 17 | Library-level data; a `.d` header includes its unit's `_dat.h` and adds `extern` declarations of the variables the unit imports (seven compiled files include one directly) |
| `module/data/mapping_*.adx` and lists | — | Mapping data for the A2L, file lists for compile |

**`<unit>_dat.h`.** Each header starts with the unit's system constants. Every constant is
written as "define it if nobody has, else check that the value is the same, else stop the
compile with an error". The same constant appears in many units' headers, and the guard
makes sure all of them agree. Then
come the structure types of the unit's parameter blocks and the `extern` declarations of
its variables and parameters (`extern const` for constant data).
About 1,300 compiled C files include a `_dat.h` directly.

**Calibration through pointer tables.** A feature's parameters are grouped in a structure.
The structure is defined once in a read-only section whose name starts with `.pta_data`, and
a constant pointer to it is defined in an initialised-data section starting with
`.data.pta_vect`. Code reaches the parameters
through the pointer. The pointer only organises the access: it is a constant in application
flash, so the software cannot redirect it at run time. When a calibration tool works on a
copy of a group in RAM, **overlay hardware** does the redirection. The code still reads the
flash address, and the hardware answers with the data from RAM. The topic
[Calibration and measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md)
is about this mechanism. A unit can also put parameter data into a named `.rodata.caldata…`
section outside the pointer tables.

**Measurement and other RAM.** The merged file holds many section pragmas. One names a `.bss.…`
section for a variable, and the next one switches back to the default section. The name tells the purpose, for example variables that are
initialised only after certain resets (`.bss.porst_clrd`), variables for a re-initialisation
(`.bss.ReIni`) and the environment RAM (`.bss.envram`). A project can add sections for its own
groups of data. The unit's data description asks for the section, and the linker file gives it
an address. So a developer names a purpose, and the integrator decides about the place.

**The identifier.** `_epk.c` holds a single string in a section of its own. No C code
reads it; the A2L file describes its address, so a calibration tool can check that the
data set and the flashed software belong together.

##### How it is consumed
- `build.compile` compiles the three C files with the other generated units; `includes/data` is the fourth
  folder of the include path.
- The A2L is assembled later: `data.msra2lgen` prepares the description from the same model
  (to verify its exact output), and the `asap2` stage after the link adds the
  addresses from the ELF and merges in the RTE's measurement data (note 02).

> [!IMPORTANT]
> Never edit `_merged_dat.c` or a `_dat.h` to change a value. Values come from the data
> descriptions and calibration data sets; the next build regenerates both files, and the
> A2L would no longer match the code.

#### 3. Worked Example
**A new parameter for feature `MyFeat` (invented).** The developer adds a curve
`MyFeat_TrqLim_CUR` to the feature's data description and uses it in the code.

1. `data.eos` reads the changed NeoParVar file; `data.msrdatavalidate` checks name, type,
   conversion and axis.
2. `data.data` adds the curve to `MyFeat`'s parameter structure in `myfeat_dat.h`, defines its
   default values inside the structure in `_merged_dat.c` (section `.pta_data…`), and keeps the
   pointer in `.data.pta_vect…`.
3. The code accesses the curve through the declarations in `myfeat_dat.h`; `build.compile`
   compiles it; the linker places the structure with the other calibration data.
4. The A2L generation lists `MyFeat_TrqLim_CUR` with the address the linker chose; the
   calibration tool can now change it.

#### 4. Elsewhere

| Aspect | Reference package | AUTOSAR RTE-managed data | Typical open toolchain |
|---|---|---|---|
| Source of truth | Per-unit data descriptions (NeoParVar) | Component descriptions with calibration ports | C source with attributes |
| Code | One merged C file, header per unit | RTE buffers and calibration access in `Rte.c` | Hand-written globals |
| Calibration access | Constant pointer per feature, redirection by overlay hardware | ROM, RAM copy, pointer or init RAM (SWS_RTE 4.2.9.3) | Linker-section overlay |
| Description | A2L from the model plus ELF addresses | MC-support data → A2L | A2L from ELF with a generator such as `a2ltool` (to verify) |

**Related**
- [Message headers](07_message_headers.md) — the other half of `data.data`
- [RTE generator run](02_rte_generator_run.md) — MC-support data of RTE buffers
- [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md)
- [Calibration and measurement BSW](../../11_Basic-Software/15_Calibration-and-Measurement/README.md) · [Memory map header generation](03_memory_map_header_generation.md)
- General: [Measurement and calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
