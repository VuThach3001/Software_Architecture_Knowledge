---
id: ecu-architecture-overview-n-09-where-configuration-lives
title: Where configuration lives
kind: concept
packages: [NeoConf, NeoGConf, NeoTOOLCONF, Mem, NeoOs, NeoAirMod, configuration_output, forwarded_values]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3, 2.4" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.9, 3.5.2.11" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "Configuration" }
  code:
    - { package: NeoConf, path: "NeoConf/Mem/NvM/NvM_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG" }
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_AR" }
    - { package: NeoOs, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
status: reviewed
---

# Cornell Notes

## Topic: Where configuration lives

### Cue Column
- What is the difference between a parameter *definition* and a parameter *value* in AUTOSAR?
- Where are the project's ECU configuration values, and how is that folder organised?
- What do `NeoGConf`, `NeoConf/__CONFIG`, `NeoConf/NeoOsShell` and `NeoTOOLCONF` hold?
- Which configuration travels *inside* packages, and why?
- What are `_neofwd` and `_neoout` with respect to configuration?
- Configuration or calibration: how do you tell, and why does it matter?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  DEF["Parameter definition: module, containers, parameters, ranges"] --> VAL["Configuration values for one ECU"]
  VAL --> GEN["Generator"] --> CODE["Configuration code"]
  CLS["Configuration class: pre-compile, link, post-build"] -.-> CODE
```
*AUTOSAR separates what can be configured (definition) from what this ECU uses (values); the configuration class says when a value is bound.*

AUTOSAR describes configuration in two models: the *parameter definition* of a module,
with containers, parameters, multiplicities and ranges (TPS_ECUConfiguration 2.3), and
the *configuration values* that one ECU sets for those definitions (2.4). Values are bound
at pre-compile, link or post-build time (TR_Methodology 2.7.9;
EXP_LayeredSoftwareArchitecture, "Configuration"); a supplier may also pre-configure
values that the integrator cannot change (TR_Methodology 3.5.2.11). Configuration is
fixed when the image is built or loaded. *Calibration* is different: characteristic
values are changed on a running ECU through a calibration tool and an A2L file. General
topic: [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/).

#### 2. In the Reference Package

```mermaid
flowchart TB
  subgraph PKG["Inside packages"]
    D1["_EcucParamDef_confrules.arxml: definitions"]
    D2["_Prot_EcucValues.arxml: preset values"]
    D3["_confdata.xml: function configuration data"]
    D4["*_tpl: templates for project files"]
  end
  subgraph PRJ["Project configuration"]
    C1["NeoConf/Package/Module: values and filled templates"]
    C2["NeoConf/__CONFIG: ECU extract, flat map, top-level composition"]
    C3["NeoConf/NeoOsShell: process schedule"]
    G1["NeoGConf: system constants, global conversions, long names"]
    T1["NeoTOOLCONF: tool and build settings"]
  end
  subgraph GENO["Generated"]
    F1["_neofwd: converted schedule, record of forwarded values"]
    O1["_neoout: configuration code and reports"]
  end
  D1 --> C1
  D4 --> C1
  C1 --> O1
  D2 --> O1
  C3 -->|"converter"| F1
  F1 -->|"converted schedule"| O1
  C1 -.->|"forwarded values, recorded"| F1
  G1 --> O1
```
*Definitions and presets ship in the packages; the project fills values in `NeoConf` and `NeoGConf`; the configuration process writes `_neoout`. `_neofwd` holds the converted schedule (an input of that process) and a record of the forwarded values that the software build does not read.*

##### The places, one by one
| Place | Content | Size |
|---|---|---|
| `NeoConf/<Package>/<Module>/` | Project values per configurable module (`NvM_EcucValues.arxml`), project-filled templates (`NvM_Cfg_SchM.h`), project hooks | 88 folders (58 named after a package), 771 files, 142 `*_EcucValues.arxml` |
| `NeoConf/__CONFIG/` | ECU-level inputs: ECU configuration values, ECU extract, flat map and flat views, the top-level composition, RTE connection inputs | 21 files |
| `NeoConf/NeoOsShell/` | The process schedule `neo_osarschedextn_schedcfg.neosched`: 100 tasks, their bodies and processes | 1 file |
| `NeoConf/NeoBswLib/neo_MemLay` | The memory layout from which the linker file is generated | see [06 Compiler and Linker](../../06_Compiler-and-Linker/) |
| `NeoGConf/` | `NeoGConf_AR`: about 3,970 system constants and their values in ARXML; `NeoGConf_Sy`: global conversion methods; `NeoGConf_LN`: long names of labels | 4 files, about 70 MB |
| `NeoTOOLCONF/` | Tool and build-framework configuration: A2L merge templates, compile groups, tool settings | 171 files |
| Inside packages | Parameter definitions with rules (371 `*_confrules.arxml`), supplier presets (`*_Prot_EcucValues.arxml`), function configuration data (1,330 `*_confdata.xml`), templates (`*.h_tpl`, `*.c_tpl`) | — |
| `_neofwd/` | The converted schedule (a phase-1 input) and a record of the values forwarded between modules, written at the end of phase 1; the build framework excludes that record from its inputs | 2 files |
| `_neoout/` | Everything the configuration process generates | about 7,250 files |

Two folders deserve a closer look. `NeoConf/__CONFIG` holds the inputs that concern the
whole ECU rather than one module: the ECU configuration values, the ECU extract and the
flat map that give every component instance a unique name, flat views of the software
components and the top-level composition that connects the application. These files
feed the RTE generation (see [10 RTE and Legacy Processes](../../10_RTE-and-Legacy-Processes/)).
`NeoGConf` is large because it is global: its system constants are referenced by
descriptions all over the workspace, and its long-name file gives every label a
readable name for documentation and calibration tools.

##### Three kinds of project value
1. **ECU configuration values** (`*_EcucValues.arxml`) configure BSW modules and some
   application components that have parameter definitions. This is AUTOSAR configuration
   in the strict sense.
2. **System constants** (`NeoGConf`) are global switches and dimensions that select variants
   at compile time; `#if` lines in C code test them. The data stage writes them as
   macros: `_neogen/neobuild/filegroup/includes/data/neogconf_sy_dat.h` defines about 1,440 of them,
   and 1,414 of the 1,775 component headers `*_dat.h` repeat the ones they reference,
   guarded by `#ifndef`. See
   [04 Description Formats](../../04_Description-Formats/) and
   [14 Multicore and Variants](../../14_Multicore-and-Variants/).
3. **Function configuration data** (`*_confdata.xml`) belongs to legacy function
   components and travels with them in the package; it is a build-time choice of the
   function's developer rather than of the ECU integrator (to verify how projects
   override it).

> [!WARNING]
> Calibration values are **not** configuration. A characteristic curve of `NeoAirMod` is
> described in its `_neoparvar.xml`, gets an address and an entry in the A2L, and is tuned
> on the running ECU. Do not look for it in `NeoConf`, and do not change it by rebuilding.

#### 3. Worked Example

```mermaid
flowchart TD
  Q{"What do you want to change?"}
  Q -->|"a BSW module setting, e.g. a new NV block"| A["NeoConf/Mem/NvM/NvM_EcucValues.arxml"]
  Q -->|"which task calls a process"| B["NeoConf/NeoOsShell/....neosched"]
  Q -->|"a variant switch or array size"| C["NeoGConf/NeoGConf_AR values"]
  Q -->|"where code and data are placed"| D["NeoConf/NeoBswLib/neo_MemLay"]
  Q -->|"a tuning value of a function"| E["Calibration tool and A2L, not the build"]
  Q -->|"generated code in _neoout"| F["Never: change its input instead"]
```
*One question routes almost every change to the right file.*

Take four requests. *Add an NV block* → a new block container in
`NeoConf/Mem/NvM/NvM_EcucValues.arxml`; the configuration process checks it against
`Mem/NvM/NvM_EcucParamDef_confrules.arxml` and regenerates `_neoout/NvM_Cfg.c`. *Run a
process in another task* → move its entry in the `.neosched` file; the scheduling
extension and the RTE generator rewrite the task bodies. *Enable a function variant* →
change the system-constant value in `NeoGConf`; data headers and conditional code follow at
the next build. *Change an idle-speed setpoint* → that is calibration, done with a
calibration tool on the A2L, no rebuild at all.

#### 4. Elsewhere
| Concept | Reference package | Zephyr | Linux kernel |
|---|---|---|---|
| Definition | `_EcucParamDef_confrules.arxml` | `Kconfig` | `Kconfig` |
| Project values | `NeoConf/…/*_EcucValues.arxml` | `prj.conf`, devicetree overlay | `.config` |
| Global switches | `NeoGConf` system constants | Kconfig symbols | Kconfig symbols |
| Generated | `_neoout/*_Cfg.[ch]` | `autoconf.h`, `devicetree_generated.h` | `autoconf.h` |
| Run-time tuning | Calibration via A2L | settings subsystem | sysfs, module parameters |

The pattern carries over directly: a definition that says what can be set, a project
file that says what is set, a generator that turns both into headers, and a strict rule
that the generated files are outputs. What differs is how many places a project spreads
its values over; the reference package has several because it combines AUTOSAR modules,
legacy functions and tool settings.

**Related**
- General: [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/), [Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/)
- Track: [03 Configuration Process](../../03_Configuration-Process/), [04 Description Formats](../../04_Description-Formats/), [Atlas: Software and Tool Configuration](../../18_Package-Atlas/18_Software-and-Tool-Configuration/)
- This unit: [05 Anatomy of a package](05_anatomy_of_a_package.md), [06 Anatomy of a BSW module](06_anatomy_of_a_bsw_module.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
