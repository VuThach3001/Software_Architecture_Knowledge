---
id: ecu-description-formats-n-07-templates-and-module-metadata
title: Templates and module metadata
kind: concept
packages: [Mcal, NeoComVeh, NeoComDia, NeoCanStack, NeoBSMM, NeoBootCtrl, NeoSrvLibs, logs, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "7.1, 8.2, 8.9" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "4.1" }
  code:
    - { package: NeoBSMM, path: "NeoBSMM/BswM" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf" }
    - { package: NeoBootCtrl, path: "NeoBootCtrl/neo_NeoBootCtrl" }
    - { package: logs, path: "_neolog/bsw" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data" }
status: reviewed
---

# Cornell Notes

## Topic: Templates and module metadata

### Cue Column
- Which template languages does the package use, and how can you tell them apart from the file alone?
- Which generator runs which kind of template, and where does each write its log?
- What are `.h_tpl` and `.c_tpl` files for, and are they all used?
- What is special about `.hxt`, `.xt`, `.arxml_tpl`?
- What does a `*_MetaInfo.yaml` say about a module, and what is its AUTOSAR counterpart?
- Why does AUTOSAR standardise descriptions but not templates?

### Notes Section

#### 1. Essence
A generator is a program plus templates: the program loads the configuration model, the
templates say what text to write for it. Template languages differ in syntax but share three
constructs — substitution of a value, a loop over a list, a condition. AUTOSAR standardises what
goes *into* a generator (parameter definitions and values, TPS_ECUConfiguration) and how a
generator is called (the build-action manifest, TPS_GenericStructureTemplate 10 and
TPS_BSWModuleDescriptionTemplate 8.9), but not the template language: that is the vendor's
choice. TPS_ECUConfiguration 4.1 describes how a vendor derives its own module definitions from
the standardised ones, which is what each generator then reads.

A module also carries **metadata**: name, version, vendor, which AUTOSAR release it implements.
AUTOSAR keeps these in the implementation description — `BswImplementation` with `swVersion`,
`vendorId` and `arReleaseVersion` (TPS_BSWModuleDescriptionTemplate 7.1 and 8.2). Package
management needs the same facts outside the AUTOSAR model, in a form a script can read.

#### 2. In the Reference Package

```mermaid
flowchart LR
    FTL[".ftl · FreeMarker<br/>717 files"] --> J["Java generators<br/>(.java, .class)"]
    XPT[".xpt Xpand + .ext Xtend<br/>954 + 583 files"] --> OAW["oAW workflows<br/>.oaw, .mwe"]
    PM[".pm Perl modules<br/>265 files"] --> PERL["Perl generators"]
    J --> OUT[("_neoout: C, H, ARXML")]
    OAW --> OUT
    PERL --> OUT
    J -.-> L1["_neolog/bsw/*_FTL.log"]
    OAW -.-> L2["_neolog/bsw/oaw.log"]
    PERL -.-> L3["_neolog/bsw/perl.log"]
```
*Three generator families in phase 1, each with its own template language and its own log. When a generated file looks wrong, the log of its family is the place to start.*

##### Template kinds, by extension
| Extension | Files | Engine / role | Where most are |
|---|---|---|---|
| `.ftl` | 717 | FreeMarker (`${…}`, `<#list>`) for Java generators | Mcal (194), Mem, NeoIoExtDev, NeoSftyHw |
| `.xpt` | 954 | Xpand (`«FOREACH»`, `«IF»`) | NeoComVeh (212), NeoSecServices, NeoComServices, NeoE2EServices |
| `.ext` | 583 | Xtend helper functions for Xpand | NeoComVeh, NeoComServices, NeoFrStack, NeoComDia |
| `.oaw` / `.mwe` | 187 / 92 | workflow files that wire model, checks and templates | NeoSysB, NeoComServices, NeoComVeh |
| `.h_tpl` / `.c_tpl` | 220 / 141 | C integration skeletons for the project to adopt | NeoIoSrv, NeoComDia (86 `.c_tpl`) |
| `.ht` / `.ct` / `.xt` / `.rt` | 151 / 172 / 234 / 41 | header, C, description and text templates of three library packages (roles to verify) | NeoDELib, NeoIoSrv, NeoIoExtDev |
| `.arxml_tpl` / `.arxmlt` | 11 / 29 | ARXML skeletons | NeoDELib (29 `.arxmlt`) |
| `.hxt` | 41 | Intel HEX templates (binary patterns) | NeoBootCtrl (35), NeoSecuMgr |

The syntax gives the engine away: `${` and `<#` mean FreeMarker; guillemets `«…»` mean Xpand.
The engines are confirmed by the logs in `_neolog/bsw`: `oaw.log` (5.2 MB), `perl.log` (3.8 MB) and
generator logs named `…_Generator_FTL.log`. An example of Xpand is
`NeoBSMM/BswM/BswM_Cfg_BSWMD_arxml.xpt`, a template that, judging by its name, writes the BSW mode manager's
*own* module description — one source of the BSWMD files in `_neoout`
([note 01](01_arxml_kinds_in_the_package.md)).

The data stage has its own template set: `_neogen/neobuild/module/data/icetemplates` holds 15 `.xpt`
and 2 `.ext` files (code syntaxes, pragma configurations per target) copied from a platform set
(15 files) and a customer set (2 files) before the run.

> [!WARNING]
> Not every template is used. Only 8 of the 141 `.c_tpl` names have a same-named `.c` file under
> `NeoConf` or `_neoout`. A `.c_tpl` such as `NeoCanStack/CanIf/CanIf_Integn.c_tpl` is a skeleton the
> integrator *may* copy and complete; changing the template changes nothing in this build.

##### Module metadata
**119 `*_MetaInfo.yaml`** files (in 14 packages, most in NeoSrvLibs, Mcal, Mem, NeoCalSup, NeoCel) and
**23 `*_Changelog.yaml`** (all in Mcal) describe building blocks. The files share one commented
layout, with keys such as `name` (package or package.component), `label` (human-readable),
`version` with `major`, `minor`, `patch`, `domain` (the product line — one public BSW product name
in 118 of 119 files) and an `alternative` block for customer- or
generation-specific variants. No build log mentions them, so they are most likely read by
packaging and delivery tools rather than by the build (to verify). Versions of every component
as built are listed in `ProjectComponents.json` — see
[Component list and versions](../../02_Workspace-and-Build-Pipeline/01_learning/06_component_list_and_versions.md).

#### 3. Worked Example
**The same output in two template languages.** Wanted: one `#define` per configured channel.
FreeMarker, as a Java generator would use it (self-written):

```text
<#-- Demo_Cfg.h.ftl -->
#ifndef DEMO_CFG_H
#define DEMO_CFG_H
<#list channels as ch>
#define DEMO_CH_${ch.name?upper_case}  (${ch.index}u)
</#list>
#endif
```

Xpand, as an oAW workflow would use it (self-written):

```text
«DEFINE cfgHeader FOR DemoModule»
«FILE "Demo_Cfg.h"»
«FOREACH channels AS ch»
#define DEMO_CH_«ch.name.toUpperCase()»  («ch.index»u)
«ENDFOREACH»
«ENDFILE»
«ENDDEFINE»
```

With two channels `Inlet` (0) and `Outlet` (1), both write `#define DEMO_CH_INLET (0u)` and
`#define DEMO_CH_OUTLET (1u)`. The model is the same; only the notation differs — which is why
a vendor can mix engines in one product, and why the log, not the output, tells you which one
ran.

A self-written metadata file in the package's style:

```yaml
name: Demo.DemoCore
label: "Demo core functions"
version: { major: 2, minor: 4, patch: 1 }
domain: "Demo BSW"
```

#### 4. Elsewhere

| Need | Reference package | Open alternatives |
|---|---|---|
| Template engine | FreeMarker, Xpand/Xtend, Perl | Jinja2 (Python), Mako, Xtend 2 templates, Mustache |
| Generator call | build-action manifest + workflow | CMake `add_custom_command`, a Python CLI |
| Module metadata | `*_MetaInfo.yaml`, `BswImplementation` | `pyproject.toml`, `Cargo.toml`, `west.yml` (Zephyr), CMake `project(VERSION …)` |
| Change history | `*_Changelog.yaml` | `CHANGELOG.md` (Keep a Changelog) |

An open toolchain usually settles on one engine (Jinja2 is the common choice) — simpler to learn,
but every generator then shares one failure mode.

**Related**
- General: [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md) · [BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/README.md)
- Specific: [Configuration Process](../../03_Configuration-Process/README.md) (generators and templates, build-action manifests) · [Code Generation](../../05_Code-Generation/README.md)
- This topic: [ARXML kinds](01_arxml_kinds_in_the_package.md) · [Memory layout inventory](06_memory_layout_inventory.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
