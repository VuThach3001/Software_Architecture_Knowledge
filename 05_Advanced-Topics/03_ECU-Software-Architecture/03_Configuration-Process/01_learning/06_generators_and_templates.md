---
id: ecu-configuration-process-n-06-generators-and-templates
title: Generators and templates
kind: concept
packages: [Mem, NeoComServices, NeoDiaBas, generator_classes_and_accessors, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.7" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "A.1.2" }
  code:
    - { package: Mem, path: "Mem/NvM/nvm/codegen/NvMCodeGen.java" }
    - { package: Mem, path: "Mem/NvM/nvm/templates" }
    - { package: NeoComServices, path: "NeoComServices/Com", symbols: [Com_Generate.oaw, Com_Validate.oaw] }
    - { package: generator_classes_and_accessors, path: ".bin" }
    - { package: logs, path: "_neolog/bsw" }
status: reviewed
---

# Cornell Notes

## Topic: Generators and templates

### Cue Column
- What does AUTOSAR expect a module generator to do besides writing code?
- Which three generator technologies does the reference package use, and how do you recognise each by its files?
- How does the NvM generator turn the configuration model into 16 output files?
- What is the split of work between a Java class and a FreeMarker template?
- What do Xpand, Xtend and Check files each contain, and what ties them together?
- Where do the compiled generators live, and which logs do they write?

### Notes Section

#### 1. Essence
Once the configuration is complete, every BSW module has a generator that picks its own
parameters out of the common configuration values and turns them into code; before writing,
it is expected to check its part of the configuration for errors, consistency and
completeness (TR_Methodology 2.7.7, TR_METH_01092). AUTOSAR does not prescribe the generator
tools. It notes that a module may keep an older configuration language: the generation can be
split into a fully automatic *extract* step that rewrites the relevant values into the legacy
format, and the legacy generator (TPS_ECUConfiguration A.1.2, TPS_ECUC_01025). Most
generators are **template-based**: program code walks the model and prepares data, and a
template — text with placeholders, loops and conditions — produces each output file. The
split keeps the shape of the C file readable in one place and the logic testable in another.
How the generated files are classified per configuration class is in
[note 08](08_generated_configuration_code_and_reports.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant BF as Configuration framework
    participant J as NvMCodeGen (Java)
    participant A as Typed accessors
    participant T as FreeMarker templates
    participant O as _neoout
    BF->>J: run(context) for action NvM_GenerateCode
    J->>A: get the NvM configuration model
    J->>J: build block list, defaults, sizes, sort
    loop 16 template calls
        J->>T: process NvM_Cfg_c.ftl, NvM_Cfg_h.ftl, ... with the data map
        T->>O: NvM_Cfg.c, NvM_Cfg.h, ..., NvM_Report.txt
    end
    J->>BF: messages, log file NvM_CodeGen_LogFile.txt
```
*A Java generator is a class with one entry point; it reads the model through accessors, prepares a data map and lets templates write the files.*

##### Three families
| Family | Files in the module folder | Count in the workspace | Example |
|---|---|---:|---|
| Java + FreeMarker | `<module>/codegen/*.java`, `templates/*.ftl`, `<Module>.javapath` | 1,731 `.java`, 717 `.ftl` | `Mem/NvM`, `NeoComServices/ComM` |
| openArchitectureWare | `*.oaw` / `*.mwe` workflows, `*.xpt` templates, `*.ext` functions, `*.chk` checks | 187 + 92, 954, 583, 127 | `NeoComServices/Com`, `NeoComServices/PduR`, `NeoSecServices/Csm` |
| Perl core scripts | `*.pm` modules | 265 `.pm` | diagnosis basics (`NeoDiaBas`, 85), `NeoVBsw` (50), external I/O devices (42) |

*Counts outside the generated folders; own tally.*

**Java + FreeMarker.** NvM has 20 Java classes in five folders — `forward`, `codegen`,
`arxmlgen`, `validateSw`, `utils` — and 24 templates. `codegen/NvMCodeGen.java` (200 lines)
is the action's entry point: it takes the configuration model from the framework context,
builds the block list (with defaults, sizes and ordering), puts it and a helper object into a
data map, and makes 16 template calls, each turning one template into one output file
(`NvM_Cfg_c.ftl` → `NvM_Cfg.c`, `NvM_Cfg_h.ftl` → `NvM_Cfg.h`, …, two report templates →
`NvM_Report.txt` and, when a switch enables it, a CSV — not written in this run). Some calls
depend on configuration switches, so a run may make fewer. The description files come from four calls in `arxmlgen`; error
texts and shared macros have templates of their own (`NvM_Errors.ftl`, `NvM_Lib.ftl`). ComM follows the same pattern with eight classes (preparator, forwarder,
validator, generator and helpers) and ten templates, one per output file.

**openArchitectureWare.** Com is generated from Xpand templates, one per output file
(37 in all: `Com_Cfg_c.xpt`, `Com_PbCfg_c.xpt`, `Com_Signals_Cfg_c.xpt`, …), helper functions in Xtend
files (`Com_GenUtils.ext`, `Com_ModelUtils.ext`) and checks in Check files. A workflow file
ties them together per action: `Com_Validate.oaw` runs the pre-compile checks once and the
post-build checks for every predefined variant; `Com_Generate.oaw` and `Com_Generate_PB.oaw`
run the templates. The action log of `Com_Validate` records just that: the workflow script
prepared, run and ended (11.8 s).

**Perl.** The oldest family: core scripts run per module and per phase by a central
configuration script (`conf_process.pm`), which writes `_neolog/bsw/ConfProcessLog.txt` with
every file each step reads.

##### Compiled generators and logs
`.bin` holds the compiled Java generators: 1,960 `.class` files in 253 folders under 124
generator packages (`.bin/comm`, `.bin/nvm/codegen`, …), next to compiled model validators.
Neither run log shows a Java compile step, and all these files carry the time stamp 15:19,
eleven minutes after the software build ended, together with the workspace's `.classpath`:
`.bin` is written by the workspace tooling, not by the build (to verify how the configuration
framework loads the generator classes during the run). The logs of a run sit in `_neolog/bsw`: one file per Java generator that asks
for it (`NvM_CodeGen_LogFile.txt`, 212 KB), `oaw.log` (27,432 lines) for all openArchitectureWare
workflows, `perl.log` (29,570 lines) for the core scripts.

> [!TIP]
> To find the template behind a generated line, take the output file name, strip the
> extension and look for `<name>_c.ftl` / `<name>_h.ftl` (Java family) or `<name>_c.xpt`
> (oAW family) in the module folder; the manifest's `CONFTPL` entries list the templates an
> action may use ([note 03](03_build_action_manifests.md)).

#### 3. Worked Example
**Template and data, self-written.** The pattern every Java-family generator follows, in a
FreeMarker template that writes one symbolic name per block:

```text
<#-- block_ids_h.ftl: illustrative, not from the package -->
#ifndef BLOCK_IDS_H
#define BLOCK_IDS_H
<#list blocks as b>
#define BlockId_${b.name}  (${b.index}u)
</#list>
#define BLOCK_COUNT  (${blocks?size}u)
#endif
```

The Java side only fills `blocks` (name and index per block, sorted) and calls the template.
For the reference package's NvM this yields the 79 `NvMConf_NvMBlockDescriptor_<name>`
symbols in `NvM_Cfg.h` ([note 08](08_generated_configuration_code_and_reports.md)). Changing
the format of the defines means editing one template line; changing the order of the blocks
means editing Java — and both changes regenerate a header that three quarters of the ECU's
units include ([Dependency driven builds](../../../../02_Software/05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md)).

#### 4. Elsewhere
| Role | Reference package | Open toolchain |
|---|---|---|
| Model walk and logic | Java classes, Xtend functions, Perl | Python |
| Text templates | FreeMarker `.ftl`, Xpand `.xpt` | Jinja2, Mako |
| Checks | Java validators, Check `.chk` | Python asserts, JSON Schema, pydantic |
| Orchestration | manifests + workflows (`.oaw`, `.mwe`) | CMake custom commands, Ninja |

**Related**
- [Typed accessors](07_typed_accessors.md) — how the Java code reads the model
- [Generated configuration code and reports](08_generated_configuration_code_and_reports.md) · [Build action manifests](03_build_action_manifests.md)
- [Code Generation](../../05_Code-Generation/README.md) — the generators of phase 2 (RTE, OS, data)

### Summary Section
<!-- Written by me, from memory, after practising. -->
