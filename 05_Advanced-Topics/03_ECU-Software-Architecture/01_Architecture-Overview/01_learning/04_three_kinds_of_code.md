---
id: ecu-architecture-overview-n-04-three-kinds-of-code
title: Three kinds of code
kind: concept
packages: [Mem, NeoBSMM, NeoAirMod, NeoDELib, NeoCdGen, Rte, NeoOs, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.4.1.2, 2.6.3, 2.7.7" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "Configuration - Pre-compile time" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoCrCsV_Mon" }
    - { package: NeoDELib, path: "NeoDELib/NeoDASwCpt_ActrClng" }
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen" }
    - { package: Mem, path: "Mem/NvM" }
status: reviewed
---

# Cornell Notes

## Topic: Three kinds of code

### Cue Column
- What are the three kinds of C code in the reference package, and who produces each?
- Which two modelling tools generated application code, and roughly how many files each?
- What is `NeoCdGen` for, if it is not an application package?
- Where does configuration-generated code land, and in which build stage is the RTE, the OS and the data code generated?
- How do you tell the three kinds apart by looking at a file?
- Why must you never edit a file in `_neoout` or `_neogen`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  H["Hand-written C"] --> CC["Compiler"]
  MG["Model -> code generator"] --> MC["Generated C, delivered as source"] --> CC
  CF["Configuration values + module generator"] --> GC["Generated C in the workspace"] --> CC
```
*Three roads to the compiler: written by a person, generated from a model before delivery, or generated from configuration during the build.*

AUTOSAR's methodology separates *developing* a module or component from *integrating*
it into one ECU. A basic-software module is developed once with its code, its
description and its configuration definition (TR_Methodology 2.6.3); in integration the
project's configuration values are fed to generators that produce the module's
configuration code and the RTE (2.7.7). Pre-compile-time configuration is implemented
through the module's two configuration files `*_Cfg.h` and `*_Cfg.c`, by code generation,
or both (EXP_LayeredSoftwareArchitecture, Configuration, pre-compile time). For software
components the methodology leaves the method of implementation open (2.4.1.2), so their
C code may be written by hand or generated from a behaviour model. So every ECU build
mixes three kinds of C. The general topic is
[Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/).

#### 2. In the Reference Package

##### The three kinds, measured
| Kind | Where it lives | How much | Marker |
|---|---|---|---|
| **Static, hand-written** | Package folders (`Mem/NvM/*.c`, `NeoBSMM/BswM/*.c`, legacy application functions) | most of the 5,510 C files in package folders | Ordinary header comment; no generator banner |
| **Model-generated, delivered as source** | Package folders, next to the description of the same function | about 650 C files with an ASCET banner; about 170 with a Simulink Coder banner (about 100 of them are `NeoCdGen` runtime functions) | Banner naming the code generator and model version |
| **Generated in the workspace** | `_neoout` (configuration process), `_neogen/neobuild/filegroup/src_files` and `…/includes` (software build) | `_neoout`: 1,248 C and 1,141 headers; RTE: one C file per task and about 2,700 headers; OS: 102 C (not compiled, see below); data stage: about 1,775 `_dat.h` | Lives only in output folders; rewritten by every build |

##### Static code
The basic-software modules are mostly static code delivered as source. `Mem/NvM` alone
has 85 C files and 61 headers that never change from project to project; only its
configuration does. Much of the legacy application is also hand-written C: the
function component `NeoEGRClgLP_Mon` (low-pressure EGR cooler monitoring) is one C file and
five headers written by a developer, with its data described in a parameter-and-variable
file.

##### Model-generated code
Many application and device-encapsulation functions are designed as models and
delivered as generated C. Two generators appear:
- **ASCET**: its banner names the tool version and the code-generator setting.
  About 650 C files carry it, spread over the application, device and customer clusters
  (`NeoSwSACust`, `NeoDnoxCtl`, `NeoMo`, `NeoAirSnsr`, …). Such a function component usually ships its
  `_ascet_confdata.xml` and a model-check result `_mc.ulf` beside the C file.
- **Simulink Coder**: banners with a model version and the Real-Time
  Workshop file version. They are found in `NeoDELib` and `NeoDASrvLib` (about 65 files) and a
  few single components.

`NeoCdGen` (cluster 18) is not a function: it is the **runtime** that model code calls —
headers like `codegen_srv_add_limit.h` and, in `NeoCdGen/CodeGen_Simulink`, about 100 small C
functions with their headers for saturated arithmetic and similar helpers. Model code from
both tools therefore compiles against one shared library.

##### Code generated in the workspace

```mermaid
gantt
  title When the workspace generates code (invented times)
  dateFormat HH:mm
  axisFormat %H:%M
  section Configuration code
  BSW configuration process (_neoout), before the build :done, c0, 00:00, 1m
  section Build stages
  rtegen - RTE and MemMap headers :r1, 00:01, 5m
  data - parameter and variable code, _dat.h, _msg.h :r2, after r1, 10m
  corepost - OS kernel :r3, after r2, 2m
  build.compile - all three kinds compiled :r4, after r3, 15m
```
*The configuration process runs as its own phase before the software build (its duration is not shown); inside the build, three stages generate code before anything is compiled. The lengths of the bars are invented. The real times of a build are in `_neolog/neobuild/performanceLog.txt`. Actions of one stage can overlap, so a stage can be shorter than the sum of its action times.*

1. **Configuration code** — each BSW module's generator reads the project's values
   and writes `<Module>_Cfg.c`, `_Cfg.h`, `_PBcfg.c` and reports into `_neoout`. Example:
   `NvM_Cfg.c`, `NvM_Cfg_Init.c`, `NvM_Cfg_BlockSplit.c` and fourteen more files for `NvM`.
   See [09 Where configuration lives](09_where_configuration_lives.md) and
   [03 Configuration Process](../../03_Configuration-Process/).
2. **RTE** — the RTE generator writes one C file per OS task plus `Rte.c` and `Rte_Lib.c`, and about
   2,700 headers into `src_files/rtegen` and `includes/rtegen`.
3. **Data code** — the data stage turns the parameter-and-variable descriptions into
   `_dat.h` headers (constants such as axis sizes and initial values) and merged
   calibration-data sources.
4. **Message headers** — the data-code generator of `data.data` also writes the `_msg.h`
   files into `_neogen/neobuild/filegroup/includes/neomsgcp`: the extern declarations of the global
   messages each component reads or writes (368 of them).
5. **OS** — `corepost.rtaos` writes the OS kernel sources (102 C files such as
   `ActivateTask.c`) into `src_files/corepost`; they are on no compile list, because the
   link uses a reduced prebuilt kernel archive instead.

> [!WARNING]
> Files in `_neoout` and `_neogen` are rewritten by the next build. Fix the input — a value
> in `NeoConf`, a description, a model — never the generated file. Model-generated C in a
> package folder is also an output: change the model and regenerate.

#### 3. Worked Example
Three files compiled into the same image, one of each kind:

| File | Kind | Produced by | Changed by |
|---|---|---|---|
| `NeoAirMod/NeoEGRClgLP_Mon/neoegrclglp_mon.c` | static | a developer | editing the C |
| `NeoAirMod/NeoCrCsV_Mon/neocrcsv_mon.c` | model-generated | ASCET, before delivery | editing the model, regenerating |
| `_neoout/NvM_Cfg.c` | workspace-generated | the NvM generator in the configuration process | changing `NeoConf/Mem/NvM/NvM_EcucValues.arxml` |

Open each and read the first screen: the hand-written file starts with an ordinary
header and includes its own `_inf.h` and `_priv.h`; the ASCET file starts with a banner
naming the generator and includes the ASCET service headers; the NvM configuration file
states that it holds the parameters implemented as constants, includes `NvM_Cfg.h` and
consists of constant tables. That first screen is
usually enough to classify any C file.

#### 4. Elsewhere
| Kind | Reference package | Common alternatives |
|---|---|---|
| Static | Supplier BSW sources, legacy C | Vendor HALs, open stacks |
| Model-generated | ASCET, Simulink Coder (with `NeoCdGen` runtime) | Embedded Coder, TargetLink, SCADE |
| Configuration-generated | Java, Xpand and FreeMarker generators; RTE and OS generators | Python with Jinja templates, Zephyr devicetree and Kconfig generators |

The split is the same everywhere; what matters is that generated files are reproducible
from inputs under version control and are never edited by hand.

**Related**
- General: [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/), [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/)
- Track: [05 Code Generation](../../05_Code-Generation/), [02 From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)
- This unit: [06 Anatomy of a BSW module](06_anatomy_of_a_bsw_module.md), [07 Anatomy of an application component](07_anatomy_of_an_application_component.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
