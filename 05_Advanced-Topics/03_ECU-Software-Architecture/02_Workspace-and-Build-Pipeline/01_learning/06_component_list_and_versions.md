---
id: ecu-workspace-and-build-pipeline-n-06-component-list-and-versions
title: Component list and versions
kind: concept
packages: [root_files, NeoOs, NeoCel, NeoTOOLCONF, NeoGConf]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.6.3, 2.7.8" }
  code:
    - { package: root_files, path: "ProjectComponents.json" }
    - { package: root_files, path: "rev.txt" }
    - { package: NeoOs, path: "NeoOs" }
status: reviewed
---

# Cornell Notes

## Topic: Component list and versions

### Cue Column
- What is the single file that says *which version of what* makes up this workspace?
- How many levels does the component list have, and what lives on each level?
- How many top-level components are there, and how many of them have a folder in the workspace?
- What does an entry's identifier look like, and what does the part after `;` mean?
- Which element types are most frequent, and what does that say about the workspace?
- Why is a component list not the same thing as tool pinning?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    P["Project version<br/>one root entry"] --> C1["Component<br/>e.g. a BSW package"]
    P --> C2["Component<br/>e.g. configuration container"]
    C1 --> S1["Sub-component<br/>module or function"]
    C1 --> S2["Group<br/>bundles of sub-components"]
    S1 --> E1["Elements<br/>source, header, spec, manifest, …"]
    S2 --> S3["Sub-component"] --> E2["Elements"]
```
*A component list is a tree: a project version on top, components and sub-components in the middle, typed files (elements) at the leaves — each node with its own version.*

Software made of many independently delivered parts needs a **bill of materials**: a
list of every part and the exact version of each, so that a build can be reproduced and a
delivery compared with the previous one. AUTOSAR treats the delivered BSW module as a
work product of BSW development, the "BSW Module Delivered Bundle" (TR_Methodology 2.6.3) and the ECU executable as the
product of everything integrated (2.7.8); it does not prescribe how an integrator lists
the versions in between. Configuration-management systems solve it with a hierarchy of
versioned items: a *baseline* of the whole project that pins one version of each
component, each component pinning one version of its parts, down to single files. The
general idea — know exactly which objects went into the image — reappears on the compiler
side as the map file
([Compilers / GCC, note 04](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md)).

#### 2. In the Reference Package

##### The file
`ProjectComponents.json` (5.2 MB, in the workspace root) is an export of the project's
component tree: nested objects with an `id` and a list of `items`. Every `id` has the
form `<kind> : <name> / <version>;<revision>` — for a made-up example,
`NeoFC : MyFunction / 2.4.0;1`. The `;n` part is a revision of the same version; the root entry
is the project version itself. A one-line `rev.txt` repeats the project version with two
time stamps (to verify their meaning).

##### Size and shape
| Level | What it holds | Count |
|-------|---------------|------:|
| 0 | The project version | 1 |
| 1 | Components | 141 |
| 2 | Sub-components and groups | about 1,100 |
| 3 – 8 | Further sub-components and **elements** (typed files) | about 27,400 |
| — | All entries below the root / leaves (elements) | 28,665 / 24,267 |

Kinds on level 1 (own reading of the codes, to verify): 118 base components `NeoBC` — the
ordinary packages such as `NeoOs`; 2 `NeoBC_MO` for the monitoring and safety-hardware
packages; 9 `NeoBX` entries: the software shared with the customer (masked as `…Cust` in this
repository; two of its packages are listed twice, with different versions) and `NeoSIL_Tools`;
5 `NeoCC` configuration containers; 4 `NeoCEL` element libraries (`NeoCEL`, `NeoCELLCY`,
`NeoCELPrj`, `NeoCel`); and one each of `NeoAC` (the project frame), `NeoGENC` (global configuration,
`NeoGConf`) and `NeoIC` (tool configuration, `NeoTOOLCONF`). 137 of the 141 have a folder of the same
name in the workspace root; the four without one are configuration containers.

##### What the leaves say about the workspace

```mermaid
pie showData
    title Element types among 24,267 leaves (top 6)
    "C sources SWSRC" : 5510
    "Headers SWHDR" : 4912
    "Configuration data CONFDATA" : 1744
    "Java generators JAVA" : 1731
    "Specifications SPEC" : 1520
    "Parameter/variable descriptions TDATA" : 1515
```
*Sources and headers are less than half of all elements; configuration data, generators, specifications, descriptions and the many smaller types make up the rest.*

Other frequent types are generator code and templates (`CONFGEN` 932, `CONFLIB` 762,
`CONFTPL` 669, `CONFRULES` 436), description data and documents (`NEOSPECDATA` 515,
`NEOSPECDOC` 512) and 253 build-action manifests (`NEOBAM`). `TDATA` is not test data: its
artifacts are the `_neoparvar.xml` parameter-and-variable descriptions of the legacy functions
(see [Artifact classes](../../01_Architecture-Overview/01_learning/11_artifact_classes_in_the_component_list.md)).

##### One component from the inside
`NeoBC : NeoOs` has eight children: five `NeoFC-ARB` sub-components (`neo_FrOsSync`,
`neo_MultiStackTrace`, `neo_OsArSchedExtn`, `neo_OsMeasmt`, `neo_OsShell`), two `NeoGC` groups
(`Os_STC`, `neo_SwTrace_STC`) and one `NeoSC` entry. A simple sub-component such as
`neo_FrOsSync` lists its elements directly — a manifest, rules, templates, a spec,
headers, a source — while the larger ones split into `-B` and `-P` halves (likely a base
part and a project part, to verify). Every level carries its own version, so a change in
one header shows up as a new version of that element, of its sub-component and of the
component.

##### Version strings
About 90 % of all entries (25,846 of 28,665) use a plain `major.minor.patch`. The rest
add suffixes: a second dotted number (`…_x.y.z`, 947 entries), or project and customer
markers (masked in this repository). A suffix tells you that the item was branched for a
project or a customer.

> [!NOTE]
> The component list fixes *what* is built; it says nothing about *which tools* build
> it. Tool versions are pinned separately — see [note 07](07_project_tool_pinning.md).

#### 3. Worked Example
**Diffing two deliveries.** Given two exports of `ProjectComponents.json`, a short script
can answer "what changed?" without opening a single source file:

```python
import json

def flat(node, path=()):
    kind_name, _, ver = node["id"].partition(" / ")
    here = path + (kind_name,)
    yield " > ".join(here), ver
    for child in node.get("items", []):
        yield from flat(child, here)

old = dict(flat(json.load(open("old.json"))[0]))
new = dict(flat(json.load(open("new.json"))[0]))
for key in sorted(old.keys() | new.keys()):
    if old.get(key) != new.get(key):
        print(f"{key}: {old.get(key)} -> {new.get(key)}")
```
Because every level is versioned, the output reads top-down: a changed component, then the
sub-component, then the exact elements. That list is the change scope of the delivery —
which packages to re-test, which notes of this repository to re-check.

#### 4. Elsewhere
| | Reference package | Open-source world |
|---|---|---|
| Bill of materials | `ProjectComponents.json` (CM export) | `west.yml` (Zephyr), Yocto layer revisions, git submodules |
| Granularity | Down to single files, each versioned | Usually per repository or package |
| Standard format | Vendor-specific JSON | SPDX or CycloneDX SBOM |
| Identity of a build | Project version + revision | Git commit hash + lock files |

**Related**
- [Workspace folders](02_workspace_folders.md) · [Project tool pinning](07_project_tool_pinning.md) · [From sources to a flashable image](01_from_sources_to_a_flashable_image.md)
- [Tool Inventory](../../16_Tool-Inventory/README.md) · Atlas: [Workspace folders](../../18_Package-Atlas/21_Workspace-Folders/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
