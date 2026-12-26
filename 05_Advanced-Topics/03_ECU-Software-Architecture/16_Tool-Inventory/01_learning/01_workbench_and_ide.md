---
id: ecu-tool-inventory-n-01-workbench-and-ide
title: Workbench and IDE
kind: tool
packages: [root_files, NeoTOOLCONF, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "1.5.1.4" }
  code:
    - { package: root_files, path: "tool_details.json" }
    - { package: root_files, path: ".project" }
    - { package: root_files, path: ".classpath" }
    - { package: root_files, path: "workspace.log" }
    - { package: logs, path: "_neolog/neobuild/tool_vers.log" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools/generate_documentation.bat" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools/autoconnection.bat" }
status: reviewed
---

# Cornell Notes

## Topic: Workbench and IDE

### Cue Column
- What does a workbench add to a plain code editor?
- Why must every function of the workbench also run without a window?
- Which file tells you what an Eclipse-based tool will do with the workspace?
- How many of the provisioned tools are plug-in packages?
- How do you see in a log that a command-line tool is an Eclipse application?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SRC["Sources, ARXML,<br/>descriptions"] --> WB
    subgraph WB["Workbench"]
        direction TB
        ED["Editors and<br/>validation"]
        PL["Plug-ins for<br/>each job"]
        ED --- PL
    end
    WB --> CH["Changed input files"]
    WB --> RUN["Generated output<br/>of a started job"]
    CI["Command line or CI"] -->|"same plug-ins,<br/>no window"| WB
```
*A workbench has two doors. A person uses the editors, a script uses the command line, and both reach the same plug-ins.*

A **workbench** is an integrated development environment (IDE) that also holds the
engineering tools of the project: model editors, checks and generators. The AUTOSAR
methodology treats a tool as something that supports a task and may manage work products
(TR_Methodology 1.5.1.4). It does not prescribe one program. A workbench is one way to put
many such tools behind one user interface.

| Question | Answer |
|---|---|
| Why does the build need it? | It edits the inputs, and it contains the engine that runs the configuration process |
| What goes in? | The project folder with sources, ARXML and descriptions |
| What comes out? | Changed input files, and the output of any job that it starts |
| When does it run? | All day on a developer's PC, and once without a window in every full build |

The second door matters most. A job that only works through a menu cannot run at night on a
build server. A good workbench therefore offers every generator as a command as well.

#### 2. In the Reference Package

![Five groups of tools from left to right: workbench, configuration framework, build tool with generators, compiler suite, post-build tools, each with its main input and output](assets/01_workbench_and_ide-tool-chain.svg)

*Animated: the five tool groups light up in the order in which a full build uses them. As a
still picture: each box names the group, its main output and the note that describes it.*

The workbench of the reference package is an in-house product on top of **Eclipse**. This
repository calls it `NeoWorkbench`. The pin file in the workspace root fixes its version
([Project tool pinning](../../02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md)).

##### What the tool set contains
`tool_details.json` lists the tools that were present on the build machine: 222 different
tool names. A count by name gives this picture.

| Group (own classification by name) | Tool names |
|---|---:|
| Eclipse plug-in packages with the name of a public Eclipse project, such as EMF, Xtext, CDT, EGit, BIRT or APP4MC | about 40 |
| Other Eclipse plug-in packages: in-house, commercial and third-party ones | about 140 |
| Stand-alone tools: compiler helpers, Java, Perl, generators, post-build and document tools | 43 |

Four of five entries (179 of 222) are therefore plug-in packages. The workbench is less one
program than a tested collection of plug-ins.

##### The project file decides what runs
Eclipse describes a workspace in the file `.project`. It has two important lists. A
**nature** says what kind of project it is. A **builder** is a program that Eclipse runs when
files change. Here the file has six natures and six builders. One nature is the standard Java
one. Another marks the folder as an AUTOSAR project for **Artop**, the common AUTOSAR tool
platform. The other four belong to in-house and commercial plug-ins, among them one for the build framework.

The Java nature is easy to explain. Many configuration generators are Java classes inside the
module folders. `.classpath` has 125 source entries, so the workbench can compile and debug
these generators like any Java program
([Generators and templates](../../03_Configuration-Process/01_learning/06_generators_and_templates.md)).

Two more project files lie next to `.project`. One describes the same folder for the
software-build tool, with three natures. The other serves the RTE configuration generator and
has only the AUTOSAR nature. One workspace is thus described three times, once for each
Eclipse-based tool that opens it.

##### Running without a window
Batch files in `NeoTOOLCONF/ToolConfig/NeoSwVerTools` start the workbench from the command
line for three jobs: the configuration process, the connection of software components
([note 02](02_autosar_authoring.md)) and the project documentation
([note 08](08_documentation_tools.md)).

The software-build tool is a separate Eclipse application. `workspace.log` in the workspace
root shows it: the session header has the same form as in an Eclipse IDE, with the Java version
and the command-line arguments, although no window was open. `_neolog/neobuild/tool_vers.log`
lists 41 plug-in packages
for that run, and 14 of them have public Eclipse project names. The two programs share a
platform but are pinned separately.

> [!TIP]
> When an Eclipse-based command-line tool fails without a useful message, look for its
> workspace log. Java exceptions of plug-ins end up there and not in the build log.

#### 3. Worked Example
**One command for three users.** Take a small public project with CMake. The aim is the same
as above: the IDE, the shell and the CI job must run the same build.

```json
{
  "version": 3,
  "configurePresets": [
    { "name": "ecu", "generator": "Ninja",
      "binaryDir": "${sourceDir}/out" }
  ],
  "buildPresets": [
    { "name": "ecu", "configurePreset": "ecu" }
  ]
}
```

1. Save this as `CMakePresets.json` beside `CMakeLists.txt`.
2. In the shell, run `cmake --preset ecu` and then `cmake --build --preset ecu`.
3. In Visual Studio Code with the CMake Tools extension, select the preset `ecu`. The
   editor now runs the same two steps.
4. Let the CI job call the two commands of step 2.

If the build passes in the editor and fails in CI, the options are not the reason, because
both read them from the same file. Compare the tool versions next.

#### 4. Elsewhere
| Need | Reference package | Open or other commercial choice | Difference |
|---|---|---|---|
| Editor and debugger front end | `NeoWorkbench` | Eclipse IDE with CDT, Visual Studio Code | No AUTOSAR model behind the editor |
| AUTOSAR model in the IDE | Artop nature | None that is open to everybody. The AUTOSAR web site offers Artop to its partners only | Access needs a partnership |
| Same job in IDE and CI | Command-line mode of the workbench | CMake presets, a script or a Makefile | The project must keep the discipline itself |

**Related**
- Next: [AUTOSAR authoring](02_autosar_authoring.md) · [BSW configuration framework](03_bsw_configuration_framework.md)
- [Workspace folders](../../02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md) · [Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md)
- General: [Make / CMake](../../../../02_Software/05_Build-System/02_Make-CMake/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
