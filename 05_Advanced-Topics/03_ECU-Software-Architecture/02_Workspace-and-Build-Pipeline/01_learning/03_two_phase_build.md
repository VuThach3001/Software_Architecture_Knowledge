---
id: ecu-workspace-and-build-pipeline-n-03-two-phase-build
title: Two phase build
kind: flow
packages: [NeoConf, NeoOs, build_framework_state, configuration_output, forwarded_values, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.3, 2.7.4, 2.7.7, 2.7.8, 3.5.2.19" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2, 10.2.1" }
  code:
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
    - { package: logs, path: "_neolog/bsw/ConfProcessLog.txt" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
    - { package: forwarded_values, path: "_neofwd" }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
status: reviewed
---

# Cornell Notes

## Topic: Two phase build

### Cue Column
- What does phase 1 produce, and what is the *only* way phase 2 learns about it?
- Do the configuration phases run one after another? What decides the order of the actions?
- Which configuration phase has the most actions, and which takes the most time?
- How long does each phase take in one full run, and how long is the pause between them?
- Where does AUTOSAR put RTE generation, and where does the reference package put it?
- Why can a code-only change skip phase 1?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Prepare ECU configuration<br/>2.7.3"] --> B["Configure BSW and RTE<br/>2.7.4"]
    B --> C["Generate BSW and RTE<br/>2.7.7"]
    C --> D["Build executable<br/>2.7.8"]
    M[/"Build action manifest<br/>3.5.2.19"/] -.->|"may control"| C
    M -.->|"may control"| D
```
*AUTOSAR's integration chain (TR_Methodology sections in the boxes). The reference package cuts it in two after BSW generation, not after RTE generation.*

In the AUTOSAR methodology an integrator first prepares and fills in the ECU configuration
(TR_Methodology 2.7.3, 2.7.4), then generators turn the configuration values into BSW,
RTE and OS source code (2.7.7), and finally all code is compiled and linked into the ECU
executable (2.7.8). Each of these tasks *may* be controlled by a **build action manifest**
(3.5.2.19): a description of actions, each with the data it reads, creates or modifies.
The Generic Structure Template defines its content (TPS_GenericStructureTemplate 10.2):
start, build and tear-down actions, and per action its input, created and modified data
and optional predecessors (10.2.1). The execution order follows from that data — an
action that creates something must run before one that reads it — plus the explicit
predecessor links. The general compile-and-link part is in
[Compilers / GCC, note 01](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md).

#### 2. In the Reference Package

```mermaid
flowchart TB
    subgraph PH1["Phase 1 · configuration process · about 750 actions, 49 min · phases interleave"]
        direction LR
        R["Register<br/>44"]
        SG["SetGlobals<br/>30"]
        PR["Prepare<br/>29"]
        FW["Forward<br/>139 + 23"]
        VA["Validate<br/>59"]
        GE["Generate<br/>193"]
        EX["Export<br/>14"]
    end
    subgraph HAND["Hand-off on disk"]
        direction LR
        O[("_neoout<br/>C, H, ARXML, reports")]
    end
    F[("_neofwd<br/>record of forwarded values")]
    subgraph PH2["Phase 2 · software build · 47 actions, 57 min"]
        direction LR
        RT["rtegen"] --> DA["data"] --> CP["corepost"] --> BU["compile · link"] --> PO["asap2 · exectarget · writeback"]
    end
    PH1 --> HAND --> PH2
    PH1 -.->|"at the end"| F
```
*Numbers in the phase-1 boxes are counts of action logs per phase name; the boxes have no arrows because the phases are not run in turn. Phase 2 sees phase 1 only through the files in `_neoout`; `_neofwd` is a record that phase 2 does not read.*

##### Phase 1: the configuration process
Both phases run on the same build-framework kernel with different action sets (their action logs have the same format). Phase 1
reads every module's manifest (`*.neobam`, or `<Module>_NEOBAM.arxml`) and runs its actions
in an order derived from the data each action reads and writes, not phase by phase: the
first Generate action starts 44 s after `Setup`, and PduR's Forward action runs about 40 min
before PduR's Prepare action (`_neolog/neofw/project.log`). A phase name says *what* an action
does, not *when* it runs. Each action leaves one log in `.buildframework/default/actionLogging`
named `<Module>_<Phase>.txt`; the framework brackets the run with `BctStart` and
`BctEnd`. Counted from these logs:

| Phase name | Actions | Time | What happens (own reading) |
|-------|--------:|-----:|----------------------------|
| Register | 44 | 3.1 min | Modules announce themselves and what they provide |
| SetGlobals | 30 | 0.1 min | Project-wide switches are set |
| Prepare | 29 | 1.1 min | Inputs are collected and pre-processed |
| Forward (+ DevInfo, PresetData) | 139 + 23 | 6.6 min | One module writes values into another module's configuration |
| Validate | 59 | 1.7 min | Consistency checks before generation |
| Generate | 193 | 8.1 min | Configuration code, reports and generated ARXML |
| Export | 14 | 0.1 min | Results exported for later tools |

The remaining time goes to a few heavy single actions: a library package's global scripts
(12.3 min, the longest action of the whole run), converting about 1,400 module diagrams
from `.dot` to `.svg` (4.0 min), and `BctEnd` (0.8 min), which validates the whole project
and writes `_neolog/problems_bak.log`. The Perl-based "core" generators keep a second log,
`_neolog/bsw/ConfProcessLog.txt`, with the same phase names per module (Register, Forward,
Generate, …) and every file they write. The action times add up to 48 min, about the
span from the start of `Setup` to the end of `BctEnd`, and no two action logs overlap in
time (start stamp plus duration): phase 1 runs one action after another.

##### The hand-off
Phase 2 never calls a phase-1 generator. It reads what phase 1 left:

- `_neoout` — configuration C and headers (compiled in phase 2), generated module and
  service-component descriptions (read in `rtegen` — its warnings point at `_neoout/…_SWCD.arxml` files), reports;
- not `_neofwd`: phase 1 writes every forwarded value into one ARXML file there (68 MB) when it
  ends, but the software build's inventory (`_neolog/neobuild/fileinfo.csv`) has no `_neofwd` row and no
  phase-2 file list names it — the forwarded values reach phase 2 through what the generators
  and exporters wrote into `_neoout`. The second file in `_neofwd` (12 MB) is the schedule
  converter's output, written before phase 1 (see the worked example).

The runs on the disk show the boundary clearly: phase 1 from 13:15 to 14:04, the project
validation entries in `problems_bak.log` at 14:05, then phase 2 from 14:11 to 15:08
(`_neolog/neobuild/performanceLog.txt`). End to end, about 1 h 53 min; phase 1 is about 43 % of it.

> [!NOTE]
> AUTOSAR groups "Generate BSW **and RTE**" into one task. The reference package splits
> them: BSW configuration code is phase 1, but the RTE (and the OS kernel) are generated
> in phase 2, inside the software build. A change of the RTE or OS inputs therefore only
> needs phase 2 — provided phase 1's outputs are still valid.

##### Why two phases
Phase 1 depends only on configuration values, definitions and manifests; phase 2 on
everything, including C sources. A change in C code alone leaves phase 1's results valid
and needs only phase 2 (the phase-2 log calls its run an *incremental build* after the
full clean). A configuration change needs both. Keeping phase 1 separate also lets the
configuration tool show its validation results before an hour of compiling starts (to
verify how the workbench triggers each phase).

#### 3. Worked Example
Follow the OS schedule across the boundary:

1. **Before phase 1** (13:13), a converter turns the process schedule into AUTOSAR form
   (its log is a separate folder under `_neolog`).
2. **Phase 1.** The scheduling extension `NeoOs/neo_OsArSchedExtn` runs about twenty
   actions: `Prepare`, `OsTaskPeriod_Forward`, `Trigger_Forward`, checks, OS and RTE
   configuration exports for several AUTOSAR schema versions, and `Generate` (85 s, one of
   the longest generators). Its forwarded values are recorded in
   `_neofwd/ecuc_configuration_values_fwd.arxml`; its exports land in `_neoout`
   (`neo_OsArSchedExtn_OsConfigExport_EcucValues.arxml`, …).
3. **Phase 2.** `rtegen.conf.neortecfggen` builds the RTE configuration from all AUTOSAR
   files, including those exports in `_neoout`; `rtegen.codegen.rtegen` writes one C file per OS task;
   in `corepost.rtaos` the same package's post-processing script scans those task files
   before the OS generator writes the kernel.

One package, two phases, connected only through files.

#### 4. Elsewhere
| | Reference package | Open toolchain |
|---|---|---|
| Configuration step | Phase 1, ~750 actions from per-module manifests | A Python or Jinja generator per module, run by CMake as a custom command |
| Hand-off | `_neoout` | Generated folder under `build/`, declared as outputs |
| Order | Data dependencies + predecessor links (TPS_GST 10.2.1) | Build-graph dependencies (Ninja) |
| Skip when unchanged | Separate phases, incremental phase 2 | Per-file timestamps or hashes |

The lesson: make the hand-off between configuration and build **a set of files**, so each
side can be rerun, cached and checked on its own.

**Related**
- [From sources to a flashable image](01_from_sources_to_a_flashable_image.md) · [Workspace folders](02_workspace_folders.md) · [Build stages in order](04_build_stages_in_order.md)
- [Configuration Process](../../03_Configuration-Process/README.md) — phase 1 in depth
- General: [Make / CMake](../../../../02_Software/05_Build-System/02_Make-CMake/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
