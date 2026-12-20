---
id: ecu-configuration-process-n-08-generated-configuration-code-and-reports
title: Generated configuration code and reports
kind: concept
packages: [configuration_output, logs, Mem, NeoComServices]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.9.1, 2.7.9.2, 2.7.9.3" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.4.5.2" }
  code:
    - { package: configuration_output, path: "_neoout" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_EcucValuesPro.arxml" }
    - { package: logs, path: "_neolog/problems_bak.log" }
    - { package: logs, path: "_neolog/neobuild/fileinfo.csv" }
status: reviewed
---

# Cornell Notes

## Topic: Generated configuration code and reports

### Cue Column
- Which file names tell you a value's configuration class: `_Cfg`, `_Lcfg`, `_PBcfg`?
- What does AUTOSAR say each configuration class means for compiling and linking?
- What else does a generator write besides C code, and who reads it?
- What is a symbolic name, and where do the 79 NvM block ids come from?
- What does a configuration report contain, and when is it the fastest way to an answer?
- How does the software build find out which generated files to compile?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    V["Configuration values"] --> G["Module generator"]
    G --> CFG["_Cfg.h / _Cfg.c<br/>pre-compile: compiled with the module"]
    G --> L["_Lcfg.c<br/>link time: separate object, linked in"]
    G --> PB["_PBcfg.c<br/>post-build: data at a known location,<br/>replaceable after the build"]
    G --> D["descriptions, reports,<br/>completed values"]
```
*One generator run, several outputs: the configuration class decides where a value ends up and how late it may still change.*

AUTOSAR ties each parameter to a **configuration class**, and the class decides the form
of the generated code (TR_Methodology 2.7.9). **Pre-compile** values are fixed before
compilation; any change means recompiling (TR_METH_01095); the generator writes only a
configuration header or the complete module source (TR_METH_01096/01097). **Link-time**
values are compiled into a separate configuration object that the module's object code
references by external symbols, so object code can be delivered without sources
(TR_METH_01098–01103). **Post-build** values sit at a known memory location and are compiled
and linked independently of the module code, so they can be replaced after the build
(TR_METH_01104/01105). The conventional file names follow the classes: `<Mod>_Cfg.h/.c`,
`<Mod>_Lcfg.c`, `<Mod>_PBcfg.c`.

A second rule matters for whoever *uses* the generated code: a reference to a container
whose definition requires a symbolic name is implemented by a **symbolic name** — the
container's short name — and the providing module's generator associates it with the actual
value (TPS_ECUConfiguration 2.4.5.2, TPS_ECUC_03037). Values that a generator assigns this way
are to be stored back in the configuration (TPS_ECUC_02107).

#### 2. In the Reference Package
`_neoout` is almost flat: 7,249 files from all generators of the configuration process, only three
of them in sub-folders.

| Kind | Files in `_neoout` | Example |
|---|---:|---|
| pre-compile code | 105 `*_Cfg.c`, 194 `*_Cfg.h` | `NvM_Cfg.c` (300 KB), `ComM_Cfg.c` |
| link-time code | 3 `*_Lcfg.c`, 2 `*_Lcfg.h` | `EcuM_Lcfg.c`, `E2EXf_Lcfg.c`, a PDU router complex-gateway part |
| post-build code | 72 `*_PBcfg.c`, 58 `*_PBcfg.h` | `Com_PBcfg.c`, `PduR_PBcfg.c`, `ComM_PBcfg.c` |
| all C sources and headers | 1,249 `.c`, 1,141 `.h` | including `Init`, `Partition`, `Main` parts |
| descriptions for the RTE and integration | 171 `*_BSWMD.arxml`, 73 `*_SWCD.arxml`, 91 `*_EOC.arxml` | `NvM_Cfg_BSWMD.arxml` |
| completed values | 9 `*_EcucValuesPro.arxml` | NvM, Dem, Fee, MemIf, Fls, FiM, … |
| reports and diagrams | 177 files named `*_Report*` (120 `.txt`), 1,367 `.dot` + 1,367 `.svg` | `NvM_Report.txt`; 1,345 network-documentation diagrams of `neo_Nds`, 22 BswM rule diagrams |

*Own tally of one run. Post-build code is generated mostly for communication, I/O and driver modules; link-time code is rare.*

Pre-compile clearly dominates. Post-build files are concentrated where AUTOSAR allows
post-build loadable or selectable configurations — communication stacks, drivers, I/O. ComM
has a `_PBcfg` even though its definition lists only pre-compile as supported variant
([note 01](01_parameter_definitions_and_rules.md)): constant tables of channels, users and
partial-network clusters, and a root `ComM_Config` structure in a post-build data section.

##### Descriptions and completed values
Generators also describe what they generated: a BSW module description (`_BSWMD`) with the
module's entities and memory sections, an SWC description (`_SWCD`) of its ports and
interfaces, and `_EOC` files (91) that hold AUTOSAR execution-order constraints (ordered
references to the module's events). Neither RTE input list of phase 2 nor the software build's
inventory names the `_EOC` files (to verify who reads them). The 9 `_EcucValuesPro` files,
written by the modules' export actions, are the **completed** values of memory and
fault-management modules: `NvM_EcucValuesPro.arxml` (674 KB) holds all 79 NvM blocks with
defaults filled in — 18 to 38 parameter values per block, 22 for most — whereas the sources
contain only what someone set: the project file sets one parameter of `ECUM_CFG_NVM_BLOCK`,
the completed file has 24. The software-build inventory classifies these files as
`PJTECUCVPRO` in an AUTOSAR file list, but neither RTE generator's input list contains them
(to verify which phase-2 tool reads them).

##### Symbolic names
`NvM_Cfg.h` defines one symbolic name per block, `NvMConf_NvMBlockDescriptor_<name>`, with the
block id the generator assigned (0, 1, 2, … for 79 blocks). Application code and other
modules use the name, never the number — so a forwarder that adds a block shifts numbers but
breaks no code. Every unit that includes `NvM_Cfg.h` must be recompiled when an id moves
([Dependency driven builds](../../../../02_Software/05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md)).

##### Reports and the problems log
A report is a readable dump of what the generator saw. `NvM_Report.txt` (267 KB) starts with
module, vendor and version identification, then lists every container and parameter with its
value; a CSV twin can be generated from a second template when a switch enables it (not in
this run). It is the fastest way to answer "what
value did NvM actually use for block X?" — faster than merging `NeoConf`, `_neofwd` and defaults in
your head. Problems of the whole run are collected in `_neolog/problems_bak.log` (12,975 lines:
1,843 errors, 7,667 warnings in this run) — see
[Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md).

#### 3. Worked Example
**From `_neoout` to the compiler.** How does `NvM_Cfg.c` get compiled? Nobody lists it by hand.
The software build scans the generated folders and classifies every file; `_neolog/neobuild/fileinfo.csv`
has one row per file (15,494 rows):

| Column | Value for `NvM_Cfg.c` |
|---|---|
| folder | `_neoout` |
| file class | `PJTSRC` (generated project source) |
| list | `CORECFG_NEOOS_SRC_FILES` |

The list has 1,238 `PJTSRC` and 1,140 `PJTHDR` rows; 1,234 of the 6,551 sources of the main C
compile group come from `_neoout`. The same class names appear in the manifests as artifact categories
([note 03](03_build_action_manifests.md)): an action declares that it creates a `PJTSRC`
artifact, and the build later compiles every `PJTSRC` it finds. The file lists, option files
and compile groups are explained in
[Generated file lists and option files](../../../../02_Software/05_Build-System/02_Make-CMake/01_learning/02_generated_file_lists_and_option_files.md).

#### 4. Elsewhere
| Concern | Reference package | Open toolchain |
|---|---|---|
| Class in the file name | `_Cfg`, `_Lcfg`, `_PBcfg` | `config.h` vs a separate `config_data.c` section in its own linker region |
| Ids by name | generated `#define` symbolic names | generated enums |
| Resolved values | `_EcucValuesPro`, reports | a dumped "resolved config" JSON |
| Generated → compiled | file classes in `fileinfo.csv` | `add_custom_command(OUTPUT …)` feeding a target |

**Related**
- [Generators and templates](06_generators_and_templates.md) · [Action phases register to generate](04_action_phases_register_to_generate.md)
- General: [Variants in configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/04_variants_in_configuration.md)
- [Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md) — where `_neoout` is consumed

### Summary Section
<!-- Written by me, from memory, after practising. -->
