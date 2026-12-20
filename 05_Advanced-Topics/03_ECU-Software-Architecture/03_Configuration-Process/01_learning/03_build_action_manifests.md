---
id: ecu-configuration-process-n-03-build-action-manifests
title: Build action manifests
kind: concept
packages: [Mem, NeoComServices, build_framework_state]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2, 10.2.1, 10.2.2, 10.2.3, 10.2.5" }
    - { release: R19-11, document: TR_Methodology, section: "3.5.2.19" }
  code:
    - { package: Mem, path: "Mem/NvM/NvM_NEOBAM.arxml" }
    - { package: NeoComServices, path: "NeoComServices/ComM/ComM.neobam" }
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
status: reviewed
---

# Cornell Notes

## Topic: Build action manifests

### Cue Column
- What three groups of actions does an AUTOSAR build action manifest have, and how is the order of the main group decided?
- What two kinds of input/output element does a manifest action declare?
- How many manifests and actions does the reference package have, and in which two formats?
- What do the categories FORWARDER, VALIDATOR, GENERATOR, ALL_IN_ONE and EXPORTER say?
- What are the special-data entries (`USED_ACTION_ROLE`, `STOP_ON_ERROR`, …) for, and are they standardized?
- Which NvM action has an explicit predecessor, and why does it need one?

### Notes Section

#### 1. Essence
A **build action manifest** describes the actions that build artifacts from other
artifacts — generate, compile, link — and is delivered as part of the basic software
(TR_Methodology 3.5.2.19). Its structure is defined in TPS_GenericStructureTemplate 10.2:

- **Start actions** run first, in the given order; **tear-down actions** run last; the
  **dynamic actions** are the real work. Their order follows from the input/output
  relations and from explicit predecessor or follow-up links; where neither decides, the
  result must not depend on the order (10.2, TPS_GST_00294).
- Each **build action** (10.2.1) lists its *input*, *created* and *modified* data and
  refers to a **build action environment** — the runtime that executes it (10.2.3).
- Each data item is a **build action I/O element** (10.2.2) with a category: either an
  ECUC definition element (a module, container or parameter definition) or an engineering
  object (a file, given by category, label and type).
- Special data groups may refine roles, but their use is application-specific and not
  standardized (10.2.5, TPS_GST_00357).

The general role of the manifest in the build is described in
[Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md).

#### 2. In the Reference Package

```mermaid
flowchart LR
    subgraph IN["Input data"]
        D1["AR_OBJECT<br/>NvM module definition"]
        D2["AR_OBJECT<br/>neo_MemLib published values"]
        J["ARTIFACT · JAVA<br/>NvMCodeGen · PROCESSOR"]
        T["ARTIFACT · CONFTPL<br/>NvM_* templates"]
    end
    A["NvM_GenerateCode<br/>category ALL_IN_ONE<br/>Java action environment"]
    subgraph OUT["Created data"]
        S["ARTIFACT · PJTSRC<br/>NvM_*.c"]
        H["ARTIFACT · PJTHDR<br/>NvM_*.h"]
        R["ARTIFACT · PJTREP<br/>NvM_Report.txt"]
    end
    IN --> A --> OUT
    A -.->|"predecessor of"| E["NvM_Export<br/>EXPORTER"]
```
*One action of NvM's manifest, as declared: configuration elements and files in, files out. The framework orders actions by matching what one creates with what another reads.*

##### Two formats, one model
Each module ships its manifest in its folder: 179 files named `<Module>.neobam` (an XML
format of the tool supplier with its own namespace, but the same element names as
AUTOSAR) and 72 files named `<Module>_NEOBAM.arxml` (AUTOSAR R4 format). Together: **251
manifests with 781 build actions**. The configuration process wraps them between a
`Setup` start action and a tear-down action, the two singletons among the categories
(category values as written in the manifests):

| Category | Actions | Meaning (own reading) |
|---|---:|---|
| FORWARDER | 324 | writes values into a module's configuration — its own or another's |
| GENERATOR | 292 | writes code, descriptions or reports |
| VALIDATOR | 79 | checks values, writes errors and warnings |
| ALL_IN_ONE | 58 | validates and generates in one go |
| EXPORTER | 25 | exports finished values for later tools |
| SETUP / TEARDOWN | 1 / 1 | framework start and end |
| `Forwarder` (lower case) | 1 | one manifest spells FORWARDER this way |

The category says *what kind* of work an action does; its name usually says the phase
(`NvM_ForwardServiceNeeds`, `Com_Validate`). How names, categories and phases fit together
in a run is the subject of [note 04](04_action_phases_register_to_generate.md).

##### Inputs and outputs
Two I/O categories dominate, as in the standard; a third, `MSR_OBJECT` (475 entries), names
data in the older MSR format:

- `AR_OBJECT` (3,724 entries) names an ECUC definition path — a whole module, a container
  or a single parameter. NvM's forwarder, for example, declares that it *creates* the
  block-descriptor container and *reads* the NvM switch that enables it.
- `ARTIFACT` (4,145 entries) names a file by category and pattern. Categories tell the
  framework what a file *is*: `JAVA` (the generator class), `CONFTPL` (a template),
  `CONFWF` (an openArchitectureWare workflow), `PJTSRC` and `PJTHDR` (generated C and
  headers), `PJTREP` (a report), `PJTBSWMD` and `PJTSWCD` (generated descriptions),
  `PJTECUCVPRO` (exported values).

The same file classes reappear in the software build's inventory, which is how a
generated `NvM_Cfg.c` is put into the right compile list
([Generated file lists and option files](../../../../02_Software/05_Build-System/02_Make-CMake/01_learning/02_generated_file_lists_and_option_files.md)).

##### Special data
Every manifest uses special data groups heavily, as TPS_GST 10.2.5 allows:
`USED_ACTION_ROLE` (`PROCESSOR`, `PROCESSOR_LIB`, `DEFAULT_IN`, `DEFAULT_OUT`) marks which
input is the program and which files are its libraries; `STOP_ON_ERROR`,
`ACTION_ATTRIBUTE_singleExecutable` and five `INPUT_VALIDATION` switches control
execution; `STEP_NAME` gives the phase of a Perl core step; `SUPPLIER` names the delivering
team. The environments are few: openArchitectureWare workflows (270 actions), Java actions
(242), Perl process steps (207), model exports (24), 36 actions of a separate processor tool
(batch, register and transformation steps) and the setup and tear-down actions.

##### Predecessors
Explicit predecessor links are rare (229 in all manifests): the data relations do most of
the ordering. NvM uses one: `NvM_Export` names `NvM_GenerateCode` as predecessor. Both
only *read* NvM's values, so no data edge connects them, yet the export must see the
values as the generator left them (own reading of why).

#### 3. Worked Example
**NvM's five actions** (`Mem/NvM/NvM_NEOBAM.arxml`, 555 lines):

| Action | Category | Creates | Ran at |
|---|---|---|---|
| `NvM_ForwardServiceNeeds` | FORWARDER | NvM block descriptors | 13:56:21 |
| `NvM_ForwardWriteMon` | FORWARDER | NvM block descriptors | 13:56:22 |
| `NvM_GenerateArxml` | ALL_IN_ONE | `NvM_*Cfg_BSWMD`, `NvM_*Cfg_SWCD` descriptions | 13:56:28 |
| `NvM_GenerateCode` | ALL_IN_ONE | `NvM_*.c`, `NvM_*.h`, `NvM_Report.txt` | 13:56:31 |
| `NvM_Export` | EXPORTER | `NvM_EcucValuesPro*` | 13:57:01 |

Start times from `.buildframework/default/actionLogging/<Action>.txt`. The two forwarders
create what the two generators read, so they run first; the export follows its declared
predecessor. ComM's manifest (`NeoComServices/ComM/ComM.neobam`, 851 lines) has four actions in
the same pattern — `ComMPreparator` and `ComMForwarder` (FORWARDER), `ComMValidator`,
`ComMGenerator` — and its forwarder declares that it creates parameters of **other**
modules: Com notifications, NvM block length and RAM address
([note 05](05_forwarding_values_between_modules.md)).

#### 4. Elsewhere
| | AUTOSAR manifest | Reference package | CMake / Ninja |
|---|---|---|---|
| Unit of work | build action | 781 actions in 251 manifests | custom command / build edge |
| Inputs/outputs | I/O elements: ECUC definitions or files | `AR_OBJECT`, `ARTIFACT` | `DEPENDS`, `OUTPUT` (files only) |
| Order | data relations + predecessors | same, 229 explicit links | file edges only |
| Runtime | environment | oAW, Java, Perl, export | the command line |

What the manifest adds to a plain build graph: inputs can be **parts of the configuration
model**, not only files, so an action can be ordered after whoever writes the one
parameter it reads.

**Related**
- [Action phases register to generate](04_action_phases_register_to_generate.md) · [Generators and templates](06_generators_and_templates.md)
- [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md) — the same idea in the software build
- General: [Dependency driven builds](../../../../02_Software/05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
