---
id: ecu-tool-inventory-n-10-alternatives-table
title: Alternatives table
kind: tool
packages: [root_files, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "1.5.1.4, 3.1.5, 3.6.3" }
  code:
    - { package: root_files, path: "tool_details.json" }
    - { package: logs, path: "_neolog/neobuild/tool_vers.log" }
    - { package: logs, path: "_neolog/neobuild/All_Commands.log" }
status: reviewed
---

# Cornell Notes

## Topic: Alternatives table

### Cue Column
- For which jobs does an open tool already do the whole basic job?
- For which job is there no complete open tool?
- Where do open tools already run inside the reference package?
- What must be checked besides the function of an alternative?
- In which order would you replace the tools of a chain?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Ready<br/>editor, build, hex,<br/>documents, versions"] --> B["Usable with own code<br/>BSW configuration, A2L,<br/>calibration access, ARXML"]
    B --> C["Large gap<br/>RTE generator,<br/>complete AUTOSAR stack"]
    classDef ready fill:#d9f2d9,color:#193c2c
    classDef part fill:#fff3b0,color:#3d350a
    classDef gap fill:#ffd6d6,color:#512321
    class A ready
    class B part
    class C gap
```
*Open tools are strong where the job is the same in all software projects. The gap grows with the share of AUTOSAR knowledge.*

A tool does a **job**. The methodology says the same in other words: a tool supports a task
(TR_Methodology 1.5.1.4). Compare tools by their job, and not by their product name. One
commercial product may do four jobs, and four small open tools may replace it.

This note collects the jobs of notes 01 to 09 in one table. It is an overview and not a
recommendation for a series product. The plan for a complete open chain belongs to
[Open Toolchain ECU Platform](../../../../06_Product_Concepts/01_Open-Toolchain-ECU-Platform/README.md).

#### 2. In the Reference Package

| Job | Tool in the reference package | Open alternative | What is missing in the alternative |
|---|---|---|---|
| Workbench | `NeoWorkbench`, based on Eclipse | Eclipse IDE, Visual Studio Code | Model editors and checks for AUTOSAR |
| Read and write ARXML | Plug-ins on Artop | `autosar-data`, Python package `autosar` | Graphical editor, project rules |
| Compositions and ECU extract | Commercial authoring plug-ins | Scripts on the two libraries above | A ready workflow for the extract |
| BSW configuration | Configuration framework in the workbench | Kconfig, or JSON Schema with Jinja2 | Forwarding between modules, ARXML input |
| BSW modules | In-house AUTOSAR packages | Eclipse OpenBSW, `autoas/as` | OpenBSW contains no AUTOSAR modules and no RTE; `as` is under GPL 3 or a commercial licence |
| RTE generator | RTA-RTE | None that is complete | Task bodies, mapping, partition communication |
| OS and generator | RTA-OS | Trampoline with `goil` (GPL 2.0); FreeRTOS or Zephyr without AUTOSAR interface | Port and evidence for the chip |
| Build control | `NeoBuildTool` | CMake with Ninja, Bazel | Rules for AUTOSAR inputs |
| Compiler and linker | Green Hills | GCC, Clang/LLVM | A qualification kit from the supplier |
| Data code and A2L parts | Data generator, A2L part generator | Own generator with Jinja2 | Checks and rule sets |
| A2L addresses and merge | Address calculator, A2L merger and extender | `a2ltool` | Rules of the project |
| Data set into hex | Data set processor | `python-dcm` or `dcmReader` with an A2L parser and `intelhex` | Finished program: only the parts exist |
| Measure and calibrate | A calibration tool such as INCA, outside the build | `pyXCP` | User interface, data management |
| ELF to hex, compare | `gsrec` and GNU `objcopy` | `objcopy`, SRecord | Nothing for the basic job |
| Timing trace | GLIWA T1 | Zephyr tracing in the CTF format, with Trace Compass as viewer | Trace points for an AUTOSAR OS, analysis of time budgets |
| Resource model | AMALTHEA exporters | Eclipse APP4MC | A step that builds the model from an ELF (none found) |
| Diagrams and documents | Graphviz, TeX and an in-house front end | Graphviz, Doxygen, Sphinx | Calibration handbook |
| Versions and baselines | Component-based CM system | Git with submodules or `west` | Component states and attributes |

##### What the table shows
**Open tools are already inside.** The reference package uses Eclipse, Perl, Java, GNU
`objcopy`, Graphviz and TeX. The commercial and in-house parts sit on top of them.

**The hard gap is one tool.** For most jobs an open tool or a library exists. A complete open
RTE generator was not found in the search for this note. A project without it has two choices: buy
the generator, or use a small architecture without a full RTE.

**Function is not everything.** A series project asks more questions about a tool:

| Question | Why it matters |
|---|---|
| Is there evidence that the tool works correctly? | ISO 26262 asks for confidence in tools whose errors could reach the product |
| Who repairs it in five years? | A vehicle program lives longer than many open projects |
| Which licence applies to the parts in the product? | A tool that only runs on the PC is a smaller problem than a kernel or library that is linked into the ECU software. Some generators also copy their own runtime code into the output |
| Does it support my chip? | A compiler or OS port may be missing |

> [!NOTE]
> The table shows the state of public project pages in December 2026. Open projects move fast.
> Check the release page before you decide.

#### 3. Worked Example
**Choose the first tool to replace.** Give each candidate three marks from 1 (bad) to 5 (good):
how mature the alternative is, how small the interface is, and how easy the result can be
compared. Multiply them.

| Candidate | Maturity | Small interface | Comparable | Product |
|---|---:|---:|---:|---:|
| ELF to hex with `objcopy` | 5 | 5 | 5 | 125 |
| A2L addresses with `a2ltool` | 4 | 4 | 4 | 64 |
| BSW configuration with Kconfig | 4 | 2 | 2 | 16 |
| RTE generator, self-written | 1 | 1 | 2 | 2 |

*The marks are the author's own estimate for a learning project.*

1. Start with the hex. Both tools write a file, and `srec_cmp` tells you if the content is equal.
2. Next is the A2L. Run both tools for some time and compare the addresses of all objects.
3. Leave the configuration for a new project. The old values would need a complete translation.
4. Do not write an RTE generator as a first step.

The product is better than a sum here. One very bad mark pulls the result down, as it should: a
mature tool that cannot be checked is still a risk. With a sum, the last two rows would have 8
and 4 points, and the gap would look small.

#### 4. Elsewhere
Three typical chains, from closed to open:

| Chain | Typical parts | Good for |
|---|---|---|
| One vendor | Authoring, configuration, RTE, OS and modules from one supplier | Series project with short start-up time |
| Mixed, like the reference package | Commercial RTE, OS and compiler; in-house framework; open helpers | Large platform with many variants |
| Open | Zephyr or OpenBSW, GCC, CMake, `a2ltool`, `pyXCP`, Git | Learning, prototypes, research |

The mixed chain has a price: the company must maintain the glue between the tools. In this
package the glue is visible as wrappers, Perl scripts and templates.

**Related**
- [Workbench and IDE](01_workbench_and_ide.md) · [Build framework](04_build_framework.md) · [Post-build tools](07_post_build_tools.md)
- [Simulation and CI](../../17_Simulation-and-CI/README.md) · [Compiler suite and target options](../../06_Compiler-and-Linker/01_learning/01_compiler_suite_and_target_options.md)
- General: [Commercial vs GCC and LLVM compilers](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/05_commercial_vs_gcc_llvm_compilers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
