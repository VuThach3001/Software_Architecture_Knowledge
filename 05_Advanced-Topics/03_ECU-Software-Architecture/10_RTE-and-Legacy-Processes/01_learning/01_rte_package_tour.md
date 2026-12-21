---
id: ecu-rte-and-legacy-processes-n-01-rte-package-tour
title: RTE package tour
kind: concept
packages: [Rte, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "2.3, 3.1.1, 3.4.2" }
    - { release: R19-11, document: EXP_VFB, section: "3.6" }
  code:
    - { package: Rte, path: "Rte" }
    - { package: Rte, path: "Rte/Rte" }
    - { package: Rte, path: "Rte/Rte_Rips" }
    - { package: Rte, path: "Rte/Rte_Rips_SRCom" }
    - { package: Rte, path: "Rte/Rte_Rips_CSSafety" }
    - { package: Rte, path: "Rte/Rte_TimerStimulation" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/autosar_files_all.lst" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: RTE package tour

### Cue Column
- Which parts of the RTE ship as source, and which depend on this ECU?
- How can you tell whether a description reached the generator?
- Where would you investigate the order of two periodic functions?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph Inputs
    P["Rte package"] --> D["Definitions and templates"]
    X["ECU extract"] --> G["RTE generator"]
    E["ECU configuration values"] --> G
    D --> G
  end
  G --> H["Component API headers"]
  G --> C["Runtime and task C"]
  A["Application source"] -->|includes| H
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  class A app
  class P,G,H,C rte
```
*Follow the two arrows out of the generator. A component sees an API, while the integrator also needs the code behind it.*

Where would you look for the function that runs a component every ten milliseconds? Starting in the
folder called `Rte` sounds reasonable. In the reference package that search stops before it reaches any
generated task body.

The Virtual Functional Bus describes an interaction at the level of components. An ECU needs a concrete
way to carry it out. A generator can choose a local implementation when two endpoints share an ECU, or
make use of communication services when the route leaves it. The component author works against a more
stable boundary, the API for that component.

SWS_RTE separates the contract phase from generation for an integrated ECU. To understand the
distinction, ask which information a tool has at each point. A component description can tell it that a
particular operation is callable. Deciding where the implementation runs also takes information about the
other end and the deployment. The same source can therefore be useful long before a complete task body
exists.

#### 2. In the Reference Package

##### Start with the six directories

Count regular files below `Rte/` recursively, grouping them by the first directory. Keep template files
separate from C translation units. Two C files live in this tree. Their names are `Rte_Rips_MemCpy.c` and
`Rte_TimerStimulation.c`. Neither is the generated `Rte.c`. That distinction makes a surprisingly good
first check on a source search.

| Directory under `Rte/` | What to inspect | Question it answers |
|---|---|---|
| `__Rte` | Package metadata | Where is the package described? |
| `Rte` | Parameter definitions and two header templates | Which configuration rules and header inputs ship here? |
| `Rte_Rips` | BSW module description, common C support and generator helpers | What support do the implementation plugins share? |
| `Rte_Rips_SRCom` | Java, templates and configuration | What can the sender-receiver extension generate? |
| `Rte_Rips_CSSafety` | Java, templates and configuration | What client-server support is available to investigate? |
| `Rte_TimerStimulation` | C, header and BSW module description | Where does the timer support have an implementation? |

The inventory contains ten ARXML files. One belongs to the inner `Rte` directory, two to the common
plugin directory, three to each of the two plugin families and one to timer support. Open a file
according to its role. A parameter definition tells you what a configuration can express. The selected
values for this ECU must be sought separately. A template describes how to produce an artifact. Its
presence says little about whether that artifact was used.

##### Move from supply to selection

Start at `_neogen/neobuild/module/rtegen/autosar_files_all.lst`. This list brings together inputs from
several owners. It includes the configured ECU extract, the generated extract and the BSW description of
the common plugin support. Looking for a basename in the list is a practical way to check whether a file
from the source tree reached this generation step.

For an implementation question, continue to `_neogen/neobuild/filegroup/`. The two sibling paths
`includes/rtegen` and `src_files/rtegen` answer different questions. The first exposes the declarations
and macros a compiler can see. The second contains runtime code and individual task bodies. Treat those
paths as a pair when tracing a call. A macro can change the name you need to search for in C.

| Observation | Next check |
|---|---|
| A rule exists in the package | Locate the selected value in the ECU configuration |
| A description appears in the input list | Follow its references to an instance or implementation |
| A generated header declares a service | Inspect the expansion and the corresponding caller |
| A C file appears in a build directory | Check compilation and linking before making an image-level claim |

##### Trace a header back to its owner

Take `Rte_UserCfg.h_tpl` in the inner `Rte` directory and `Rte_Rips_Cfg.h_tpl` in the common plugin
directory. Both end in a header template suffix, but the second file belongs to the extension. When
comparing a configuration change between builds, first establish whether the affected setting reaches the
common RTE or the plugin. Compare the selected input and the resulting header together. Comparing the
templates alone would miss a change in values passed into an unchanged template.

#### 3. Worked Example

A colleague wants to change the order of two periodic functions. First find the task source that calls
both functions. Record their order and any condition around each call. Then work backwards through the
event mappings and schedule inputs. This identifies the configuration that owns the order. Reapplying
generation would erase a hand edit to a task body.

For a missing API, take a different route through the same tree. Begin at the component include, find its
generated header and check the component description passed to the generator. If the component never
requested that access, changing the schedule cannot supply it.

Try using this distinction on the two C files you found earlier. The name of the memory copy helper
points back to the common plugin support. The timer source has its own matching header and module
description. If a compiler reports an error in the helper, start with that supplied C file and the
definitions that reached it. If the diagnostic points into a generated task, go back to the inputs that
selected and ordered the work for that task. The two errors can appear in the same build log and still
have different owners.

#### 4. Elsewhere

A small hand-built system might wire two functions together in a single C file. A generated system
distributes the same investigation across a component contract, a deployment decision and a caller. The
portable habit is to identify which decision you are trying to change before choosing a file. The
directory names in this tour belong to the reference package.

**Related**
- [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)
- [02 · Top-level composition and flat view](02_top_level_composition_and_flat_view.md)
- [04 · Generated RTE files](04_generated_rte_files.md)
- [05 · RTE plugins in use](05_rte_plugins_in_use.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
