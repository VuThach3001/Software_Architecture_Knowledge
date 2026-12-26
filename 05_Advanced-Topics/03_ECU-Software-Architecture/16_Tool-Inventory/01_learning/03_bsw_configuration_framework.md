---
id: ecu-tool-inventory-n-03-bsw-configuration-framework
title: BSW configuration framework
kind: tool
packages: [build_framework_state, configuration_output, NeoComServices, Mem]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.6.3.2" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3" }
  code:
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
    - { package: configuration_output, path: "_neoout/Com_Cfg.h" }
    - { package: configuration_output, path: "_neoout/PduR_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: BSW configuration framework

### Cue Column
- Who brings the generator for a module: the framework or the module?
- What are the three inputs of the framework?
- Which two lines in a generated header tell you its origin?
- Does a missing marker prove that a file was written by hand?
- What does Kconfig offer, and where does it stop?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    D["Parameter definitions<br/>what may be set"] --> F
    V["Project values<br/>what is set"] --> F
    G["Module generators<br/>delivered with each module"] --> F
    F["Configuration<br/>framework"] --> C["Configuration code<br/>.c and .h"]
    F --> A["Generated ARXML<br/>for later steps"]
    F --> R["Reports and<br/>messages"]
    classDef svc fill:#e6d9ff,color:#302448
    class F svc
```
*The framework owns the model and the order of the steps. The knowledge about one module sits in that module's own generator.*

A basic software module such as `Com` or `NvM` is generic C code. The project adapts it with
parameters, and a generator turns the parameters into tables and macros. AUTOSAR names the
tool for this job a **BSW generator framework**: it uses generators that are delivered as part
of the individual modules (TR_Methodology 3.6.3.2). What a parameter looks like is fixed in the
parameter definition model (TPS_ECUConfiguration 2.3).

| Question | Answer |
|---|---|
| Why does the build need it? | Modules do not compile without their configuration code |
| What goes in? | Parameter definitions, project values, module generators |
| What comes out? | C and header files, generated ARXML, reports |
| When does it run? | Before the software build, and again after each configuration change |

The split has a clear benefit. A new module version brings its new generator with it, and the
framework stays as it is.

#### 2. In the Reference Package

The framework is part of the workbench ([note 01](01_workbench_and_ide.md)) and forms phase 1
of the build. The topic [Configuration Process](../../03_Configuration-Process/README.md)
explains it in eight notes. This note only shows it as a tool.

##### Input, output and time
| Part | Where |
|---|---|
| Definitions | `*_EcucParamDef*.arxml` in the module folders |
| Values | `NeoConf/<Package>/<Module>/*_EcucValues.arxml` |
| Generators and manifests | Module folders: Java, Perl, templates, and a build-action manifest |
| Result | `_neoout` |
| Record of each step | `.buildframework/default/actionLogging`, one text file per action |

##### Several generator languages, one framework
The action logs show that the framework does not force one language. The folder has 752 files.
In 270 of them, a line says that a workflow script of openArchitectureWare was run (counted by
a text search for that line). The other actions are Java classes, Perl scripts and exports. The
framework gives all of them the same model, the same log format and a place in the order.

##### How to recognise the output
A C file or header made by a module generator often starts with a short version block. It has
two entries that matter:

- the **generator** entry with the name and version of the BSW module package,
- the **editor** entry with the name and version of the workbench.

`Com_Cfg.h` and `PduR_Cfg.h` are examples. The block answers the question "which module
version and which tool made this file?" without any log. It is not everywhere, however:

| Files in `_neoout` | Count |
|---|---:|
| C files and headers | 2,389 |
| … with a generator entry in the first 6,000 bytes | 340 |
| … with an editor entry in the first 6,000 bytes | 335 |

`NvM_Cfg.h` is generated too, but it has only a copyright header. Its generator is of the Java
family and does not write the version block. A further 127 files
name a modelling tool in their header instead. So the rule works in one direction only. A block
proves generation. A missing block proves nothing, and the folder `_neoout` is the better sign.

> [!NOTE]
> The output of one module may also be an input of the next. Generated ARXML files such as
> module descriptions lie beside the C code in `_neoout` and are read again by the RTE steps.

#### 3. Worked Example
**A tiny framework in Python.** Definition, values and generator are three separate things
here, just like in the real tool.

```python
definition = {"BufferSize": (1, 256), "Channels": (1, 8)}
values = {"BufferSize": 64, "Channels": 2}

def generate(cfg):
    lines = ["/* Generator: Demo 1.0.0 */"]
    lines += [f"#define DEMO_{k.upper()}  ({v}u)" for k, v in cfg.items()]
    return "\n".join(lines)

for name, (low, high) in definition.items():
    if not low <= values[name] <= high:
        raise SystemExit(f"{name}={values[name]} not in {low}..{high}")
print(generate(values))
```

1. The run prints a marker line and two macros, `DEMO_BUFFERSIZE (64u)` and
   `DEMO_CHANNELS (2u)`.
2. Change `Channels` to 9. The script stops with `Channels=9 not in 1..8`, and no header is
   written.
3. Now add a second module. Only `definition`, `values` and `generate` differ. The checking
   loop is the framework, and it can be shared.

The check runs before the generator. A wrong value is reported with its name, and not as a
strange compiler error in a table.

#### 4. Elsewhere
| Tool | Kind | Does the job of | Missing compared with the package |
|---|---|---|---|
| Vector DaVinci Configurator Classic, EB tresos Studio | commercial | Editing, checking and generating BSW configuration | Made first of all for the vendor's own modules |
| Kconfig, with Kconfiglib in Python | open | Options with types, ranges and dependencies; writes a header | No containers with many instances, no ARXML |
| JSON Schema with Jinja2 templates | open | Definition, check and text generation | The order of the steps and the forwarding between modules |

Kconfig fits switches and single numbers. A CAN stack needs hundreds of message objects with
references to each other, and there a schema with lists is the better base.

**Related**
- [Build framework](04_build_framework.md) · [Parameter definitions and rules](../../03_Configuration-Process/01_learning/01_parameter_definitions_and_rules.md) · [Generators and templates](../../03_Configuration-Process/01_learning/06_generators_and_templates.md)
- General: [Parameter definition and values](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
