---
id: ecu-architecture-overview-n-11-artifact-classes-in-the-component-list
title: Artifact classes in the component list
kind: concept
packages: [root_files, NeoAirMod, Mem, NeoBSMM, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.5.2.9, 3.5.2.10, 3.5.2.13, 3.5.2.16, 3.5.2.19, 3.5.2.21, 3.5.2.22" }
  code:
    - { package: root_files, path: "ProjectComponents.json" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoCrCsV_Mon" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_lists" }
status: reviewed
---

# Cornell Notes

## Topic: Artifact classes in the component list

### Cue Column
- What is an *artifact* in `ProjectComponents.json`, and how is it written?
- Name the five families of artifact classes and the biggest class in each.
- What is the difference between `TDATA`, `TDATA-ARA`, `TDATA-ARB` and `TDATA-EOC`?
- Which `CONF…` classes belong to the generator, which to the definition, which to templates?
- What do `SPEC`, `NEOSPECDATA`, `NEOSPECDOC` and `MDLCHKRES` hold?
- How does the build use the classes?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph WP["AUTOSAR BSW work products"]
    A1["Core source code and header"]
    A2["Module description"]
    A3["Parameter definition"]
    A4["Module generator"]
    A5["Build action manifest"]
  end
  A1 --> B["Compiled into the image"]
  A2 --> C["Read by RTE and integration tools"]
  A3 --> D["Read by configuration editors"]
  A4 --> E["Run in integration"]
  A5 --> E
```
*AUTOSAR's methodology already types the files of a deliverable by what they are for; the reference package does the same, in finer grain.*

AUTOSAR's methodology names the *work products* a BSW deliverable consists of and what
each is used for: core source code and core header (TR_Methodology 3.5.2.22, 3.5.2.21),
the module description (3.5.2.16), the standardized and vendor-specific parameter
definitions (3.5.2.10, 3.5.2.13), the module generator (3.5.2.9) and the build action
manifest (3.5.2.19). Typing files by purpose lets tools decide automatically what to
compile, what to feed to a generator and what to publish as documentation. General
topic: [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/).

#### 2. In the Reference Package
In `ProjectComponents.json` every leaf of the tree is an **artifact**, written
`CLASS : name / version;revision`, e.g. `SWSRC : neocrcsv_mon / …`. There are about 24,300
of them; together with the container classes the list uses 119 class codes.

```mermaid
pie showData
  title Artifacts by family (about 24,300)
  "Code" : 10453
  "Configuration and generators" : 8759
  "Documentation and diagnosis data" : 2911
  "Descriptions" : 1927
  "Tools and other" : 217
```
*Code is less than half of what the workspace is made of; the configuration and generator family is almost as large.*

Each artifact carries its own version and a revision after the semicolon, and so does
every container above it. Comparing two deliveries of the reference package therefore
does not need a file diff first: the component list already says which function
components and which of their artifacts changed version. The classes then tell you what
kind of change to expect — new code, a changed description that will alter the A2L, or a
generator update that will change generated configuration code (how revisions are
counted is to verify).

##### Code
| Class | Count | Typical file |
|---|---|---|
| `SWSRC` | 5,510 | `.c` |
| `SWHDR` | 4,912 | `.h` |
| `SWASC` | 21 | assembler for a timer co-processor (`.mcs`), a few `.c`/`.h` |
| `SWLIB` | 9 | precompiled library `.a` |

##### Descriptions
| Class | Count | Typical file | Content |
|---|---|---|---|
| `TDATA` | 1,515 | `_neoparvar.xml` | Parameters and variables of a legacy function (MSR format) |
| `TDATA-ARA` | 171 | `_SWCD.arxml` | AUTOSAR application component description |
| `TDATA-ARB` | 125 | `_BSWMD.arxml` | BSW module description |
| `TDATA-EOC` | 46 | `_EOC.arxml` | Execution-order constraints between events |
| `CTDATA`, `BTDATA` | 69 | various | `CTDATA`: conversion methods, global definitions and axis points of application packages (`neoafs_vd_compu`, `neocoeng_glbdef`); `BTDATA`: build-tool data such as code syntaxes, MemMap pragma settings and A2L merger templates |

<details><summary>Configuration and generator classes (about 8,760 artifacts)</summary>

| Class | Count | Typical file | Role |
|---|---|---|---|
| `CONFDATA` | 1,744 | `_confdata.xml`, `_EcucValues.arxml` | Configuration data and preset values |
| `CONFRULES` | 436 | `_EcucParamDef_confrules.arxml` | Parameter definition with rules |
| `CONFPROPS` | 214 | `.properties`, `.json`, `.policy` | Generator and definition properties |
| `JAVA` | 1,731 | `.java` | Java generator classes |
| `CONFTPL`, `FREEMTPL` | 717 | `.ftl` | FreeMarker templates of Java generators |
| `CONFGEN` | 932 | `.xpt` | Xpand generator templates |
| `CONFLIB` | 762 | `.ext`, `.pm` | Xtend and Perl helper libraries |
| `CONFWF` | 279 | `.oaw`, `.mwe` | Generator workflows |
| `CONFCHK` | 127 | `.chk` | Validation rules |
| `CONFPATH` | 156 | `.javapath` | Pointer from the framework to a Java generator |
| `NEOBAM` | 253 | `.neobam`, `_NEOBAM.arxml` | Build action manifests |
| `CONFTPLHDR`, `CONFTPLSRC` | 684 | `.h_tpl`, `.ht`, `.c_tpl`, `.ct` | Templates for project-filled headers and sources |
| `CONFTPLTDA`, `CONFTPLXML` | 284 | `.xt`, `.arxml_tpl` | Templates for descriptions |
| `METAINFO` | 119 | `_MetaInfo.yaml` | Package and module metadata |
| `CONFTOOL`, `CONFPROC` | 166 | `.pl`, `.bat` | Scripts run during configuration |

</details>

##### Documentation and diagnosis data
| Class | Count | Typical file | Content |
|---|---|---|---|
| `SPEC` | about 2,040 entries | mostly not in the workspace | The function specification; may contain `NEOSPECDATA`/`NEOSPECDOC` |
| `NEOSPECDATA` | 515 | `_neospecdata.xml` | Fault checks the function declares for fault management |
| `NEOSPECDOC` | 512 | `_neospecdoc.xml` | Documentation of those fault checks |
| `MDLCHKRES` | 195 | `_mc.ulf` | Model-check result, inside a `SWLOG` container |
| `DOCHINT`, `CHANGELOG` | 38 | `.docx`, `.yaml` | Integration hints, change logs |

> [!NOTE]
> Class names are short codes, not file extensions. The same extension can belong to
> several classes (`.arxml` is `TDATA-ARA`, `TDATA-ARB`, `CONFDATA`, `CONFRULES` or `NEOBAM`),
> so the class, not the extension, tells you an artifact's purpose.

##### How the build uses the classes
The build reads the component list and collects artifacts by class into file lists under
`_neogen/neobuild/filegroup/src_lists` (37 lists). `neoparvar_files.lst`, for example, lists 1,396
parameter-and-variable descriptions for the data stage; other lists collect AUTOSAR
descriptions, A2L parts and OS headers. Sources and headers feed the compile stage;
configuration classes are used by the configuration process, never compiled directly
(mapping of every list to its class is to verify in
[02 Workspace and Build Pipeline](../../02_Workspace-and-Build-Pipeline/)).

#### 3. Worked Example
Read the artifacts of one function component, `NeoCrCsV_Mon` in `NeoAirMod`:

```mermaid
flowchart LR
  FC["NeoFC NeoCrCsV_Mon"] --> S["SWSRC neocrcsv_mon: .c"]
  FC --> T["TDATA neocrcsv_mon: _neoparvar.xml"]
  FC --> CD["CONFDATA x3: _confdata.xml, _ascet_confdata.xml, _prot_confdata.xml"]
  FC --> SP["SPEC NeoCrCsV_Mon"]
  SP --> XD["NEOSPECDATA, NEOSPECDOC"]
  FC --> L["SWLOG NeoCrCsV_Mon"] --> MC["MDLCHKRES neocrcsv_mon_mc: .ulf"]
```
*Eight files, five purposes: code, description, configuration data, fault-check declarations and a model-check record.*

From the classes alone you can tell that this is model-generated application code
(`_ascet_confdata` and a model-check result), that it has calibration data and variables
(`TDATA`), that it reports faults (`NEOSPECDATA`), and that it has no header of its own: the C file
includes ASCET service headers and the generated `neocrcsv_mon_dat.h` and `neocrcsv_msg.h`,
and declares its two processes `NeoCrCsV_Mon_Proc` and `NeoCrCsV_Mon_Proc_Ini` itself; the
generated `Rte_NeoCrCsV_Mon.h` declares them once more for the task code. Compare
`NvM`: its `NeoFC-ARB-B` part has `SWSRC`, `SWHDR`, `NEOBAM`, `CONFPATH`, `JAVAPAC` with `JAVA` and
`CONFTPL` children, `METAINFO` and `SPEC`; its `NeoFC-ARB-P` part has `CONFDATA`, `CONFPROPS` and
`CONFRULES` — the module and its configuration definition, delivered as two parts.

#### 4. Elsewhere
| Idea | Reference package | Elsewhere |
|---|---|---|
| Typed file inventory | artifact classes in `ProjectComponents.json` | SPDX or CycloneDX software bill of materials |
| Version per file group | `name / version;revision` | Git submodules, west manifests, Yocto recipes |
| File lists per build step | `src_lists/*.lst` | CMake source lists, Bazel `filegroup` |
| Purpose over extension | `TDATA-ARA` vs `CONFRULES` | MIME types, Bazel rule kinds |

What the reference package adds to the usual practice is that the inventory is part of
the delivery and is read by the build itself. A file that is not listed does not exist
for the build, and a class decides which stage sees it (to verify for unlisted files).

**Related**
- General: [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/)
- Track: [04 Description Formats](../../04_Description-Formats/), [16 Tool Inventory](../../16_Tool-Inventory/)
- This unit: [02 Hierarchy](02_cluster_package_module_group_function_hierarchy.md), [05 Anatomy of a package](05_anatomy_of_a_package.md), [09 Where configuration lives](09_where_configuration_lives.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
