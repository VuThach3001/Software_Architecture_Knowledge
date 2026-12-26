---
id: ecu-tool-inventory-n-02-autosar-authoring
title: AUTOSAR authoring
kind: tool
packages: [NeoConf, NeoTOOLCONF, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.3.2, 2.5.6" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatmap.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_sys_extr.arxml" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools/autoconnection.bat" }
status: reviewed
---

# Cornell Notes

## Topic: AUTOSAR authoring

### Cue Column
- Which questions does an authoring tool answer, and which does it leave to the BSW configuration?
- What are the usual outputs of authoring?
- How can 200 connectors be made without drawing 200 lines?
- Why does the flat view hold more components than one file of the top-level composition?
- How do you recognise an authored ARXML file if no tool wrote its name into it?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    I["Component types,<br/>interfaces, data types"] --> T["Authoring tool"]
    N["Network and<br/>ECU topology"] --> T
    T --> C["Composition<br/>who is connected to whom"]
    T --> S["System description<br/>which ECU runs what"]
    S --> X["ECU extract"]
    C --> X
    X --> R["RTE configuration<br/>and generation"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef rte fill:#ffe4b3,color:#3d2c0a
    class I,C app
    class R rte
```
*Authoring describes the software and the vehicle network as a model. The ECU extract hands the part for one ECU to the RTE steps.*

An **AUTOSAR authoring tool** is an editor for the upper part of the AUTOSAR model:
software components, ports, interfaces, compositions and the system. The methodology starts
with a view of the Virtual Functional Bus, in which functions interact without a decision
about networks or ECUs (TR_Methodology 2.3.2). Later the **ECU extract** picks what one ECU
needs. It is the basis for that ECU's configuration (TR_Methodology 2.5.6).

| Question | Answer |
|---|---|
| Why does the build need it? | The RTE generator must know every component, port and connection |
| What goes in? | Component descriptions from suppliers and models, network data |
| What comes out? | ARXML: compositions, system description, ECU extract, flat map |
| When does it run? | Before the build, when the architecture changes |

An authoring tool does not set the parameters of basic software modules. That is the job of
[note 03](03_bsw_configuration_framework.md). The model elements are explained in
[System template and ECU extract](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/01_learning/04_system_template_and_ecu_extract.md)
and [Compositions and connectors](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/08_compositions_and_connectors.md).

#### 2. In the Reference Package

The workbench contains the plug-ins of a commercial authoring tool that is built on the Artop
platform. The authored system-level files lie together in `NeoConf/__CONFIG`, which holds 19
ARXML files. The most important ones are these.

| File in `NeoConf/__CONFIG` | Role | Count of XML elements |
|---|---|---|
| `config_toplvlcomposition_swcd.arxml` | Main file of the top-level composition | 63 component prototypes, 200 assembly connectors |
| `config_ecu_flatview_swcd.arxml` | Flat view: one level, nested compositions resolved | 91 component prototypes, 292 assembly connectors |
| `config_ecu_flatmap.arxml` | Flat map: a unique name for each instance | 587 entries |
| `config_sys_extr.arxml` | A system with the category system extract | one system mapping |
| `config_ecu_extr.arxml` | A system with the category ECU extract | one system mapping |
| `config_sys_hwtopo.arxml` | Hardware topology | one ECU instance |

The step from 63 to 91 components is worth a second look. All 63 prototypes of the main file
are single components, so none of them can be split. But ARXML allows one element to be spread
over several files, and the top-level composition uses this. Two more files, one authored and
one generated, add one component and some prototypes that are **compositions themselves**. The
flat view contains no composition any more. It holds the parts instead:
63 + 1 + 27 parts of nested compositions = 91.

So never count the components of an ECU in one file. Search for all files that contain the same
composition name.

##### Connecting by rule
Nobody has to draw every connector. The batch file `autoconnection.bat` starts the workbench
from the command line in a mode that connects ports automatically. It passes the project, the
path of the top-level composition, an options file and a log file. In own words, the options in
`NeoConf/__CONFIG` say:

- connect only ports whose interfaces are compatible,
- use naming rules in addition to exact names,
- never connect two ports of the same component.

This turns an architecture decision into a naming decision. A port that follows the rules
finds its partner. A port that does not follow them stays open, and the log has to be read.

##### Authored files and generated files
The build does not stop at the authored extract. The RTE configuration generator reads the
whole ARXML model and writes its own, larger ECU extract and flat view into `_neogen`
([RTE configuration generation](../../05_Code-Generation/01_learning/01_rte_configuration_generation.md)).
Always check the folder before you read numbers from an extract. The files in `NeoConf` are
inputs, the files in `_neogen` are results.

##### How to recognise the output
ARXML rarely says who wrote it. Of the 413 ARXML files in `_neoout`, only one has a
"generated by" text in its first 3,000 bytes. The table shows better signs.

| Sign | What it tells you |
|---|---|
| Root elements, such as a composition or a system | The kind of content, see [ARXML kinds](../../04_Description-Formats/01_learning/01_arxml_kinds_in_the_package.md) |
| Category of the system element | System extract or ECU extract |
| Schema file named in the header | The AUTOSAR release that the writer targeted |
| Folder | `NeoConf` for authored, `_neoout` and `_neogen` for generated |

#### 3. Worked Example
**Connect by name, with Python only.** Three invented components offer (P) and require (R)
ports. The script connects each required port to the provided port with the same name.

```python
ports = [("Sensor", "P", "Speed"), ("Control", "R", "Speed"),
         ("Control", "P", "Torque"), ("Actuator", "R", "Torque"),
         ("Actuator", "R", "Enable")]

provided = {name: swc for swc, kind, name in ports if kind == "P"}
for swc, kind, name in ports:
    if kind == "R":
        source = provided.get(name)
        if source and source != swc:
            print(f"{source}.{name} -> {swc}.{name}")
        else:
            print(f"OPEN: {swc}.{name}")
```

The output has two connectors and one open port:

1. `Sensor.Speed -> Control.Speed`
2. `Control.Torque -> Actuator.Torque`
3. `OPEN: Actuator.Enable`

The third line is the useful one. An unconnected required port reads its initial value for
ever, and no compiler reports it. A real tool also compares the interfaces and data types,
which this script leaves out.

#### 4. Elsewhere
| Tool | Kind | Does the job of | Missing compared with the package |
|---|---|---|---|
| Vector DaVinci Developer Classic, ETAS ISOLAR-A | commercial | Component design with ARXML exchange | The naming rules and checks of the project must be set up again |
| Python package `autosar` (project `cogu/autosar`) | open, MIT | Creates ARXML from Python code | No graphical editor, the current version is still in development |
| `autosar-data` (Rust, with a Python module) | open, MIT or Apache 2.0 | Reads, checks, changes and writes ARXML | A library: the authoring rules are your own code |

With an open library, the model becomes a script under version control. A review then shows
the changed line and not a changed drawing.

**Related**
- [Workbench and IDE](01_workbench_and_ide.md) · [RTE, OS and data generators](05_rte_os_and_data_generators.md)
- General: [Methodology steps](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/01_learning/01_methodology_steps.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
