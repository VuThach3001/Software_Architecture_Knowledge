---
id: ecu-configuration-process-n-02-project-values-per-module
title: Project values per module
kind: concept
packages: [NeoConf, Mem, NeoComVeh, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.2, 2.4.2, 2.4.2.1, 4.4" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.2.2.2, 2.7.3" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "7.2" }
  code:
    - { package: NeoConf, path: "NeoConf/Mem/NvM/NvM_EcucValues.arxml" }
    - { package: Mem, path: "Mem/NvM/NvM_Prot_EcucValues.arxml" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: configuration_output, path: "_neoout/NvM_EcucValuesPro.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Project values per module

### Cue Column
- What is the convention for where a module's project values live?
- Why can one module's values be spread over many files, and who puts them back together?
- What are the `*_Prot_EcucValues.arxml` files next to the module sources?
- Why does the NvM project file also contain a container of the RTE's configuration?
- Why do the block counts of the single files not add up to the count in the generated NvM configuration?
- Which values are never typed by anybody?

### Notes Section

#### 1. Essence
The configuration **values** follow the structure the definition allows: per module an
`EcucModuleConfigurationValues` element with containers and parameter and reference
values, each pointing to its definition by a `DEFINITION-REF` path (TPS_ECUConfiguration
2.4.2). AUTOSAR wants *one* description of all modules of an ECU, from which each
generator extracts what it needs (TR_Methodology 2.7.2.2.2, TR_METH_01116) — but "one
description" is a logical model, not one file. Any number of files is virtually merged
(TPS_ECUConfiguration 2.2), and the values of one module may be **split** across files
when the relation is marked splitable: containers with the same short name in two files
are the same container, and their parameters are combined (2.4.2.1). A tool takes the
whole collection as input, in any package structure (4.4, TPS_ECUC_06040). The starting
values come from the module supplier as pre-configured or recommended configurations
(TPS_BSWModuleDescriptionTemplate 7.2) and from the ECU extract, extended by the needs of
the software components (TR_Methodology 2.7.3). Background:
[Parameter definition and values](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md).

#### 2. In the Reference Package

```mermaid
flowchart LR
    subgraph SRC["Files on disk"]
        direction TB
        P["Mem/NvM/NvM_Prot_EcucValues.arxml<br/>supplier: internal blocks"]
        C["NeoConf/Mem/NvM/NvM_EcucValues.arxml<br/>project: common settings, a few blocks"]
        A["Values files<br/>in other packages: their own blocks"]
    end
    F["Forwarders<br/>(note 05)"]
    SRC --> M["Merged NvM configuration<br/>in the configuration tool"]
    F --> M
    M --> PRO["_neoout/NvM_EcucValuesPro.arxml<br/>all blocks, every parameter filled"]
```
*Many files, one model: the tool merges the files of the same module by container name; forwarders add more; the NvM export writes the completed result.*

##### The convention
The project's values sit in `NeoConf`, one sub-folder per package and one per module:
`NeoConf/<Package>/<Module>/<Module>_EcucValues.arxml` — for example
`NeoConf/Mem/NvM/NvM_EcucValues.arxml`, `NeoConf/NeoOs/Os/Os_EcucValues.arxml`,
`NeoConf/NeoComServices/PduR/PduR_EcucValues.arxml`. `NeoConf` has 88 package folders and 186
values files. Across the whole workspace (generated folders excluded) there are 399 ARXML
files with *EcucValues* in their name; the other two groups are:

| Where | How many | What they hold |
|---|---:|---|
| `NeoConf/<Package>/<Module>/` | 186 | The project's choices per module |
| Module folders, `*_Prot_EcucValues.arxml` | 75 | Values shipped with the module, e.g. its internal NvM blocks or its own generator settings (17 more `_Prot_` files sit in `NeoConf`; to verify the meaning of "Prot", probably *protected*) |
| Application, communication and service packages | 138 | Network-derived values (`NeoComVeh`, 32) and contributions of a function to *another* module: its NvM blocks, diagnostic events, RTE settings |

`NeoConf/__CONFIG` holds the ECU-wide files: the ECU extract, a flat map and the RTE's
configuration values. Network-derived values have their own home: `NeoComVeh/NeoComScl_NetMtrx`
has one values file per bus, and the ComM configuration exists *only* there — there is no
`NeoConf/NeoComServices/ComM` folder (how these files are produced from the network description
is not visible in the workspace; to verify).

##### One file is not one module
A values file may carry more than one module. `NeoConf/Mem/NvM/NvM_EcucValues.arxml`
holds two module configurations: NvM itself (the common container with a
vendor sub-container and a few blocks) and an RTE container that
describes NvM as a BSW module instance for the RTE. Keeping the RTE part next to NvM means
whoever changes NvM sees its scheduling side as well (own reading).

##### Splitting in practice
The supplier's `Mem/NvM/NvM_Prot_EcucValues.arxml` defines two blocks NvM needs for itself,
`NvM_MultiBlock` and `NvM_ConfigId`, with their callbacks. The project file contains
containers with the **same two names** and adds its own parameters to them — exactly the
splitable merge of TPS_ECUConfiguration 2.4.2.1. The merged result shows them as blocks 0
and 1: `NvM_Cfg.h` defines the symbolic names `NvMConf_NvMBlockDescriptor_NvM_MultiBlock`
(0) and `…_NvM_ConfigId` (1).

> [!WARNING]
> Because files merge by container name, a typo in a short name silently creates a *new*
> container instead of extending the intended one. Search the merged output
> (`_neoout/<Module>_EcucValuesPro.arxml` where it exists, or the module's report) rather than
> a single source file when checking what the generator saw.

#### 3. Worked Example
**Where do the NvM blocks come from?** You can count the `NvMBlockDescriptor` containers in each source and
in the result. The numbers below belong to an **invented** example project, which this topic uses again in
[note 05](05_forwarding_values_between_modules.md):

| Source | Blocks (invented) |
|---|---:|
| `Mem/NvM/NvM_Prot_EcucValues.arxml` (supplier) | 2 |
| `NeoConf/Mem/NvM/NvM_EcucValues.arxml` (project; 2 of them extend the supplier's) | 3 |
| 4 values files in other packages | 2 each, 8 in all |
| Forwarded into `_neofwd/ecuc_configuration_values_fwd.arxml` | 10 new, 1 marked as deleted |
| **Generated NvM configuration** (`_neoout/NvM_EcucValuesPro.arxml`, `NvM_Cfg.h`) | **20** |

The rows do not simply add up. Supplier and project files together name only 3 different blocks,
because two names appear in both. The other files bring 8 and the forwarders 10 new ones. One block
of a values file is marked as deleted by a forwarder, so the result is 3 + 8 + 10 − 1 = 20.
In a real project blocks can also come from ARXML files without *EcucValues* in their name.
So only a small part of the
NvM blocks is written in NvM's own project file. Most come
from the packages that need them — as values files of their own, or written by those
packages' actions during the run ([note 05](05_forwarding_values_between_modules.md)). To see
the complete set, read the merged output, not `NeoConf`.

#### 4. Elsewhere
| Question | Reference package | Typical open setup |
|---|---|---|
| Where are project values? | `NeoConf/<Package>/<Module>/…_EcucValues.arxml` | one YAML/JSON or Kconfig file per component |
| Supplier defaults | `*_Prot_EcucValues.arxml` in the module folder | defaults in the schema |
| Contributions to another module | values files in the contributing package | the consumer collects entries from a registry or from generated lists |
| Merged view | `_neoout/*_EcucValuesPro.arxml`, reports | a dumped "resolved config" file |

**Related**
- [Parameter definitions and rules](01_parameter_definitions_and_rules.md) · [Forwarding values between modules](05_forwarding_values_between_modules.md) · [Typed accessors](07_typed_accessors.md)
- General: [Variants in configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/04_variants_in_configuration.md)
- [Workspace folders](../../02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md) — `NeoConf` among the input folders

### Summary Section
<!-- Written by me, from memory, after practising. -->
