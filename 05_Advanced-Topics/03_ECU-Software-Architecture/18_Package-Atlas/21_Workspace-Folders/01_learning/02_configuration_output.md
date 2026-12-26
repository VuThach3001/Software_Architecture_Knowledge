---
id: atlas-workspace-folders-n-02-configuration-output
title: "_neoout — what the configuration process produced"
kind: package
packages: [configuration_output, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.7" }
  code:
    - { package: configuration_output, path: "_neoout" }
status: reviewed
---

# Cornell Notes

## Topic: _neoout — what the configuration process produced

### Cue Column
- Which value did a module really get?
- How do I see from a file name what kind of file it is?
- Who compiles the C files in `_neoout`?
- I changed a value in `NeoConf`. Which phases must run?

### Notes Section

#### 1. Essence
For each module of the basic software a generator reads the configuration values and writes C code that fits to them (TR_Methodology 2.7.7).
The output also contains descriptions for the next tools and reports for people. General topic:
[ECU Configuration](../../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md).

#### 2. In the Reference Package

##### Purpose
`_neoout` is the result of phase 1, the BSW configuration process. It is the only way from phase 1 to phase 2.

| Question | Answer |
|---|---|
| Who writes it? | The generators and exporters of the modules |
| In which stage? | Phase 1 |
| Who reads it? | Phase 2: it compiles the C files and reads the descriptions. People read the reports. |
| May I edit it? | No. Change the value in `NeoConf` or in the package, then run phase 1. |
| May I delete it? | Yes. Then phase 1 and after it phase 2 must run again. |

##### Position
Cluster *Workspace Folders*. It is the border between the two phases.

```mermaid
flowchart LR
  V["NeoConf<br/>values"] --> G["Generators<br/>of phase 1"]
  D["Packages<br/>definitions, templates"] --> G
  G --> O["_neoout"]
  O -->|"code"| P["Phase 2<br/>software build"]
  O -->|"reports"| H["People"]
  classDef out fill:#d9f2d9,color:#17351a
  classDef inp fill:#cfe8ff,color:#152f43
  classDef oth fill:#e0e0e0,color:#222222
  class V,D inp
  class O out
  class G,P,H oth
```
*Phase 2 does not call a generator of phase 1. It only reads the files that lie in `_neoout`.*

##### Folder tree
The folder is almost flat. The files of all modules lie side by side, so the **file name** replaces the folder: it starts with the name of the module, and the end tells the kind.

##### Files by role
| End of the name | Kind | Reader |
|---|---|---|
| `_Cfg.c`, `_Cfg.h` | Configuration code, fixed before compilation | Compiler |
| `_PBcfg.c`, `_PBcfg.h` | Post-build configuration | Compiler |
| `_BSWMD.arxml`, `_SWCD.arxml` | Description of a module or of its service component | RTE stage |
| `_EcucValuesPro.arxml` | Values after the merge, with defaults | People, later actions of phase 1 and, for some modules, the RTE stage |
| `_Report.txt`, `_Report.html` | Readable list of what the generator saw | People |
| `.dot`, `.svg` | Diagrams, for example of the BswM rules and the network | People |

Where do I start?

| Problem | Open first |
|---|---|
| Which value does module X use? | `X_Report.txt`, if the module writes one |
| Where does this block or container come from? | `X_EcucValuesPro.arxml`, then the source in `NeoConf` or [_neofwd](03_forwarded_values.md) |
| A symbolic name is missing in C | `X_Cfg.h` |
| A mode rule does not do what I expect | `BswM_Report.html` |
| In which order do the processes run? | The HTML report of `neo_OsArSchedExtn` |
| The RTE does not know a service port | The `_SWCD.arxml` file of the module |

##### Configuration and generated output
The way of one value:

1. You change it in `NeoConf/<Package>/<Module>`.
2. Phase 1 merges it with the other sources and generates `_neoout`.
3. The stage `coreproc` of phase 2 copies the headers to `_neogen/neobuild/filegroup/includes/corecfg`.
4. The compiler takes the C files directly from `_neoout`, and the headers from the copy.

If you forget step 2, phase 2 has no way to know it. It builds with the old value.

> [!TIP]
> Compare `_neoout` before and after a change of the configuration. The differences show exactly which modules your change reached. Keep a copy
> of the folder before you start phase 1.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `NeoConf`, package folders | Values, parameter definitions, templates |
| In | Forwarders | Values that other modules added in the same run |
| Out | Phase 2, stage `coreproc` | Headers |
| Out | Phase 2, stage `rtegen` | Descriptions, exported configuration of the RTE |
| Out | Phase 2, stage `corepost` | Exported configuration of the OS |
| Out | Phase 2, stage `build.compile` | C files |
| Out | Phase 2, stages `data`, `asap2` and `exectarget` | Further descriptions, address tables, parts of the image |

##### Scheduling
Does not apply. The folder holds files on the disk of the build computer. Nothing in it runs in the ECU.

##### AUTOSAR mapping
| AUTOSAR | Here |
|---|---|
| Generate BSW and RTE (TR_Methodology 2.7.7) | Split in two: the BSW code comes from phase 1, RTE and OS from phase 2 |

So do not look for `Rte.c` or `Os.h` in `_neoout`. They are in [_neogen](01_generated_intermediates.md).

##### Related topics
- [Configuration Process](../../../03_Configuration-Process/README.md): values, generators and the kinds of generated files
- [Workspace and Build Pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): the two phases
- [Description Formats](../../../04_Description-Formats/README.md): the ARXML files
- Package that holds the inputs: [Software and Tool Configuration](../../18_Software-and-Tool-Configuration/README.md)

#### 4. Elsewhere
Kconfig, known from the Linux kernel, keeps the same border on a small scale. Its output is a generated header, by default
`include/generated/autoconf.h`, in a folder of its own. See the [Kconfig documentation](https://docs.kernel.org/kbuild/kconfig.html).

### Summary Section
<!-- Written by me, from memory, after practising. -->
