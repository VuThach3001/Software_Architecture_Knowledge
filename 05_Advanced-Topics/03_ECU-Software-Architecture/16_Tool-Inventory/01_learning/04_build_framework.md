---
id: ecu-tool-inventory-n-04-build-framework
title: Build framework
kind: tool
packages: [logs, NeoTOOLCONF, root_files]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2, 10.2.1" }
    - { release: R19-11, document: TR_Methodology, section: "3.1.5" }
  code:
    - { package: logs, path: "_neolog/neobuild/All_Commands.log" }
    - { package: logs, path: "_neolog/neobuild/tool_vers.log" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
    - { package: logs, path: "_neolog/neofw/build_configuration_report.txt" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/swbuild_config.xml" }
status: reviewed
---

# Cornell Notes

## Topic: Build framework

### Cue Column
- What is the difference between a build framework and a compiler?
- Which one log lists every tool call of the software build?
- What share of the logged commands belongs to the compiler suite?
- Why does the OS generator not appear as its own command in that log?
- Which Ninja command gives the same kind of list?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["Actions with<br/>inputs and outputs"] --> B
    S["Project switches"] --> B
    P["Tool versions"] --> B
    B["Build framework"] -->|"starts in order"| T["Generators, compiler,<br/>linker, post-build tools"]
    T --> D["Deliverables"]
    B --> L["Logs: commands,<br/>times, versions"]
```
*The build framework makes no code itself. It decides which tool runs, when and with which options, and it writes down what it did.*

A **build framework** connects tools. It reads a description of actions, puts them into an
order and starts the right program for each one. AUTOSAR has a format for such descriptions, the
build action manifest (TPS_GenericStructureTemplate 10.2). An action in it lists what it reads
and writes (10.2.1). The compiler and the linker are separate tools in the methodology
(TR_Methodology 3.1.5), and the framework calls them.

| Question | Answer |
|---|---|
| Why does the build need it? | Dozens of tools must run in the right order with matching options |
| What goes in? | Action descriptions, project switches, tool versions, all source files |
| What comes out? | A folder of intermediates, the deliverables and the logs |
| When does it run? | For every software build, on a PC and on the server |

The general idea is explained in
[Dependency driven builds](../../../../02_Software/05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md).

#### 2. In the Reference Package

The tool for phase 2, called `NeoBuildTool` here, consists of two parts. The first is the kernel
`neofw`, which also runs the configuration process of phase 1. The second is a set of 13 plug-ins
in the same version. Their names follow the stages: configure, coreproc, rtegen, data, corepost,
build, asap2, hexmod and some more. The project switches come from
`swbuild_config.xml` in `NeoTOOLCONF/NeoMake`. The stages themselves are in
[Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md).

##### One log with every command
`_neolog/neobuild/All_Commands.log` is the best tool inventory of the package. Each command
stands below a comment line that says in words what it does. One full build has **6,636
commands**, counted as lines that are neither empty nor comments.

| Called tool | Commands | Job |
|---|---:|---|
| Compiler suite (Green Hills) | 6,584 | Compile, archive, link, convert |
| Compiler abstraction (`NEOCOMPABS`) | 15 | Starts the compiler suite for whole lists of files |
| Perl scripts | 9 | Interface parts of the A2L, OS post-process, trace setup and others |
| All other tools together | 28 | RTE generation, data generation, A2L and hex tools, helpers: [note 05](05_rte_os_and_data_generators.md) and [note 07](07_post_build_tools.md) |

The compiler suite has 6,584 of 6,636 commands, or 99.2 %. It splits into 6,575 source files
(6,574 in C and one in assembly) and nine other steps: three archives, two preprocessing runs,
three link steps and one hex conversion.

The number of calls says little about time, though. The `data` stage has only five actions and
needs about 17 minutes on the clock. The compile action with its 6,574 compiler runs needs about 19
(`performanceLog.txt`).

##### Calls inside calls
Not every tool has its own line.

- The `NEOCOMPABS` lines start the compiler, and the compiler calls are logged again one by
  one. The log therefore shows both the order and its execution.
- The OS generator RTA-OS has no line. The Perl post-process script of the OS package calls it,
  so the comment above the Perl call names it.

To find such hidden tools, compare the list with `tool_vers.log`. That file names each tool
with its folder, whether it was called directly or not.

##### How to recognise the output
Everything that phase 2 writes lies under a folder with the name of the stage. A header in
`…/includes/rtegen` was made in the `rtegen` stage. The logs use the same names:
`_neolog/neobuild/module/<stage>`. The four files to open first are:

| File | Answers |
|---|---|
| `build_status.log` | Did it pass? |
| `performanceLog.txt` | How long did each of the 47 actions take? |
| `tool_vers.log` | Which tools were used? |
| `All_Commands.log` | What exactly was called? |

> [!TIP]
> To repeat one failed step by hand, take its line from `All_Commands.log` and run it in the
> workspace root. The paths in most lines are relative to that folder.

#### 3. Worked Example
**A two-step build with Ninja.** A Python script writes a header, and the compiler uses it.

```ninja
rule gen
  command = python gen.py > $out
  description = GEN $out
rule cc
  command = gcc -c $in -o $out
  description = CC $out

build cfg.h: gen gen.py
build main.o: cc main.c | cfg.h
```

1. `ninja` runs two commands: first `gen`, then `cc`. On Windows, put `cmd /c` in front of the
   first command, because Ninja does not start a shell for `>` there. The part after `|`
   is an input that is not named in the command, so the order is right.
2. `ninja -t commands` prints both commands without running them. This is the counterpart of
   `All_Commands.log`.
3. Change only `main.c` and start again. Now one command runs, because `cfg.h` is still newer
   than `gen.py`.
4. `ninja -t graph` prints the graph in the dot language of Graphviz.

With two edges you can check the list by eye. With thousands, count by tool as in part 2 and
look at the small numbers first.

#### 4. Elsewhere
| Tool | Kind | Does the job of | Missing compared with the package |
|---|---|---|---|
| CMake with Ninja | open | Order, parallel runs, custom generator commands | Knows files only, not single parameters of a model |
| Bazel | open | The same, with sandboxed actions (Linux, macOS) and a remote cache | More work to describe vendor tools |
| Make | open | Order by time stamps | No log file of commands and times by itself |
| Vendor build environments | commercial | Ready-made chain for one AUTOSAR stack | Tied to that stack |

The reference package runs nearly all actions one after the other. In the recorded build only
four actions of the `data` stage overlap. Ninja and Bazel run all independent steps at the same
time, as long as every input is declared. A missing declaration is the typical mistake, and it
often shows only on a machine with many cores.

**Related**
- [RTE, OS and data generators](05_rte_os_and_data_generators.md) · [Build action manifests](../../03_Configuration-Process/01_learning/03_build_action_manifests.md)
- [Compiler abstraction tool](../../06_Compiler-and-Linker/01_learning/04_compiler_abstraction_tool.md) · [Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
