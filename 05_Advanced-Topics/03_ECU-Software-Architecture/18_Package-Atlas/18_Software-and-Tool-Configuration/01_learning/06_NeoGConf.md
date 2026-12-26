---
id: atlas-software-and-tool-configuration-n-06-neogconf
title: "NeoGConf — global constants that select what is built"
kind: package
packages: [NeoGConf, NeoConf, NeoCELPrj, NeoSysVar, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.6.4, 7.7" }
  code:
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_Sy" }
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_AR" }
    - { package: NeoGConf, path: "NeoGConf/NeoGConf_LN" }
    - { package: NeoConf, path: "NeoConf/__CONFIG" }
status: reviewed
---

# Cornell Notes

## Topic: NeoGConf — global constants that select what is built

### Cue Column
- What is the difference between a build constant and a run-time switch?
- Why must I change the same constant in two folders?
- Which four readers use the constants?
- A constant ends in `_SY`. Can I be sure that it is defined here?

### Notes Section

#### 1. Essence
One source tree often serves several products. A **system constant** decides at build time which parts exist: a component, a
port, an array size, a block of C code. After the build, nobody can change it. AUTOSAR attaches such constants to **variation
points**, and each point has a latest binding time (TPS_GenericStructureTemplate 7.6.4). General topic:
[Methodology and Templates](../../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoGConf` holds the global system constants of the project, for the older and for the AUTOSAR tools. It also holds long names for labels in
several languages. This page explains the mechanism and shows no constant of the product.

##### Position
Cluster *Software and Tool Configuration*. It is an input for almost every stage of the build.

```mermaid
flowchart TB
  S["NeoGConf_Sy<br/>NeoParVar"] --> D["Data stage"]
  A["NeoGConf_AR<br/>declarations, values"] --> C["Configuration<br/>process"]
  A --> R["RTE generation"]
  D --> H["Generated header"]
  H --> P["Preprocessor<br/>in C code"]
  S -.->|"must agree"| A
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef oth fill:#e0e0e0,color:#222222
  class S,A cfg
  class D,C,R,H,P oth
```
*The same constants exist twice, once per tool family. If the two copies disagree, one half of the build selects another variant than the other half.*

##### Folder tree
| Module folder | Content | Format |
|---|---|---|
| `NeoGConf_Sy` | Constants with value and conversion | NeoParVar, one file |
| `NeoGConf_AR` | The same constants: one file declares them, one file gives the values | ARXML |
| `NeoGConf_LN` | Long names of labels in several languages | XML, one file |

##### Files by role
- `neogconf_sy_neoparvar.xml`: a tool produces it. It is the source for the data stage.
- `neogconf_sy_ar_con.arxml`: says that a constant exists.
- `neogconf_sy_ar_val.arxml`: gives each constant its value, and defines the variant that the tools select.
- The file with the long names: used for documentation and calibration, not for a decision in the build.

##### Configuration and generated output
| Reader | How it gets the constants |
|---|---|
| Configuration process | From the ARXML files |
| RTE generator | The same, through a link to the variant in `NeoConf/__CONFIG` |
| Data stage | From the NeoParVar file |
| C preprocessor | From a header that the data stage writes into `_neogen` |

**Change a constant:** update both formats, then run both phases of the build. A build of the second phase alone creates a new
RTE, but it still uses the old configuration files.

> [!WARNING]
> A constant can also select processes, ports and memory. Compare the generated files before and after the change. Do not test only the
> function that you wanted to change.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Out | Component descriptions | Conditions of ports, runnables, labels |
| Out | C code | Conditions of the preprocessor |
| In | `NeoCEL` | Conversions that describe the values |

**Constants with another home:**

| Kind | Home |
|---|---|
| Used by one component only | The description of this component |
| Fixed number, for example a resolution | `NeoCELPrj` |
| Switch that a calibration engineer changes | `NeoSysVar` |

The endings `_SY` and `_SC` tell you that a name is a build constant. They do not tell you the folder. Search the descriptions for the
place where it is defined.

##### Scheduling
Does not apply. The constants have no run time.

##### AUTOSAR mapping
| AUTOSAR term | In the package |
|---|---|
| System constant (SwSystemconst) | Declarations in `NeoGConf_AR` |
| Value set of constants | Values in `NeoGConf_AR` |
| Predefined variant (TPS_GenericStructureTemplate 7.7) | In the same file as the values |

##### Related topics
- [Multicore and Variants](../../../14_Multicore-and-Variants/README.md): variation points in detail
- [NeoCELPrj](04_NeoCELPrj.md): fixed constants
- [Two build phases](../../../02_Workspace-and-Build-Pipeline/README.md): what each phase produces
- [Application Supervisor](../../01_Application-Supervisor/README.md): the cluster of `NeoSysVar`

#### 4. Elsewhere
The Linux kernel uses [Kconfig](https://docs.kernel.org/kbuild/kconfig-language.html) for the same job. One set of options decides
[which files are built](https://docs.kernel.org/kbuild/makefiles.html), and C code can
[test the same options](https://docs.kernel.org/process/coding-style.html).

### Summary Section
<!-- Written by me, from memory, after practising. -->
