---
id: ecu-description-formats-n-01-arxml-kinds-in-the-package
title: ARXML kinds in the package
kind: concept
packages: [NeoConf, Rte, NeoCanStack, NeoESC, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "3, 10" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3, 2.4" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "4, 7.2" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3" }
    - { release: R19-11, document: TPS_SystemTemplate, section: "12" }
    - { release: R19-11, document: TPS_TimingExtensions, section: "7.7" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf" }
    - { package: NeoESC, path: "NeoESC/NeoESC_TaskLink" }
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild" }
status: reviewed
---

# Cornell Notes

## Topic: ARXML kinds in the package

### Cue Column
- Every ARXML file has the same root. How do you tell a parameter definition from a value file or a component description?
- Which file-name suffixes does the reference package use for each kind, and how reliable are they?
- Roughly how many ARXML files does the workspace hold, and where do the generated ones land?
- Which build stage reads which kind, and what does it write?
- Why does the configuration process *write* BSWMD, SWCD and EOC files as well as read them?
- How would you read an `*_EcucValues.arxml` file by hand?

### Notes Section

#### 1. Essence

![Description formats through the build: eight kinds of description files on the left, six build stages in the middle, their products on the right; one stage lights up at a time](assets/01_arxml_kinds_in_the_package-formats-through-the-build.svg)

*Animated: each step lights up one build stage, the description files it reads and what it writes; dashed arrows are products of earlier stages read again. As a still picture it is the map of this whole topic: the eight notes are the eight boxes on the left.*

ARXML is the XML serialization of the AUTOSAR meta-model. Every file has an `AUTOSAR`
root with `AR-PACKAGES`; each package holds `ELEMENTS`, and every element has a
`SHORT-NAME` that is unique in its package, so an element is addressed by its path
(`/Pkg/Sub/Name`) — TPS_GenericStructureTemplate chapter 3. A file is therefore not "a
kind": the *elements* in it are. Five element families matter for integration:

```mermaid
flowchart LR
    DEF["ECUC-MODULE-DEF<br/>parameter definition"] -->|"DEFINITION-REF"| VAL["ECUC-MODULE-CONFIGURATION-VALUES<br/>project values"]
    BSWMD["BSW-MODULE-DESCRIPTION<br/>+ BSW-IMPLEMENTATION"] -->|"vendor-specific module definition"| DEF
    SWC["SW-COMPONENT-TYPE<br/>+ SWC-IMPLEMENTATION"] --> EXT["ECU-EXTRACT<br/>which instances on this ECU"]
    EOC["EXECUTION-ORDER-CONSTRAINT<br/>order of runnables / entities"] --> EXT
    NEOBAM["BUILD-ACTION-MANIFEST<br/>how to run the generator"] -.-> VAL
```
*Definitions say what may be configured, values say what is configured; component and module descriptions say what exists; the extract says what is on this ECU; a build-action manifest says how a generator runs.*

- **Parameter definitions** (`ECUC-MODULE-DEF`) and **values**
  (`ECUC-MODULE-CONFIGURATION-VALUES`), linked by `DEFINITION-REF` paths
  (TPS_ECUConfiguration 2.3 and 2.4).
- **BSW module descriptions**: interface, behaviour and implementation of a basic-software
  module; the implementation points to its vendor-specific parameter definition
  (TPS_BSWModuleDescriptionTemplate 4 and 7.2).
- **Software-component descriptions**: component types, ports, interfaces, internal
  behaviour (TPS_SoftwareComponentTemplate 3).
- **ECU extract**: the part of the system description that concerns one ECU
  (TPS_SystemTemplate 12).
- **Execution-order constraints** (TPS_TimingExtensions 7.7) and **build-action manifests**
  (TPS_GenericStructureTemplate 10).

The general view — the methodology and what each template is for — is in
[Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md).

#### 2. In the Reference Package

##### How many, and of which kind
Outside the build intermediates the workspace holds 1,618 `.arxml` files: 1,203 inside the
packages, 413 in `_neoout` (written by the configuration process) and 2 in `_neofwd`; `_neogen` adds 13
more. Counting the package files that contain at least one element of a kind (a file may hold
several; comments ignored):

| Kind (element) | Files | Typical name |
|---|---|---|
| `ECUC-MODULE-DEF` | 369 | `<Module>_EcucParamDef_confrules.arxml` |
| `ECUC-MODULE-CONFIGURATION-VALUES` | 419 | `<Module>_EcucValues.arxml`, also lower case |
| `BSW-MODULE-DESCRIPTION` / `BSW-IMPLEMENTATION` | 98 / 79 | `<Module>_BSWMD.arxml` |
| Application / service / complex-driver component types | 68 / 15 / 21 | `<Comp>_SWCD.arxml`, `_swcd.arxml`, `_swc.arxml` |
| Compositions, implementations | 26 / 85 | in the same files |
| Sender-receiver / client-server interfaces | 58 / 50 | in the same files |
| `BUILD-ACTION-MANIFEST` | 74 | `<Module>_NEOBAM.arxml` (plus 179 plain `.neobam`) |
| `EXECUTION-ORDER-CONSTRAINT` | 45 | `<Module>_EOC.arxml` |
| `SYSTEM` of category `ECU_EXTRACT` | 1 | `NeoConf/__CONFIG/config_ecu_extr.arxml` |
| Data types, compu methods | 120 implementation, 75 application / 55 | in the SWCD files |
| System constants, value sets, predefined variants | 6 / 8 / 8 | `_SwSystemconsts`, `_PredefinedVariants` ([note 04](04_system_constants_and_conditions.md)) |

The suffix is a convention, not a rule: 371 files end in `_confrules.arxml` but only 187 spell
`EcucParamDef` in exactly that case, and values appear as `_EcucValues`, `_ecucvalues` or
`_ecuvalues`. When a count matters, look at the elements, not the name.

A typical BSW module folder such as `NeoCanStack/CanIf` carries the four together: parameter
definition, BSWMD, EOC and NEOBAM, with the project's values in `NeoConf/<Package>/<Module>`. A
component folder such as `NeoESC/NeoESC_TaskLink` adds an SWCD next to them.

##### Who reads what
- **Phase 1, the configuration process**, reads definitions, values and build-action
  manifests, runs one generator per module, and writes configuration code and reports to
  `_neoout` — see [Configuration Process](../../03_Configuration-Process/README.md).
- It also **writes descriptions**: `_neoout` holds 176 BSWMD, 91 EOC, 75 SWCD and 31 documentation
  parts (`_DocPart`), plus 9 `_EcucValuesPro` files. A generated module (a configured
  communication layer, a diagnostic service) only knows its runnables, ports and schedulable
  entities after configuration, so its description is generated with its code.
- **`rtegen.conf.neortecfggen`** reads, by its file lists in `_neolog/neofw/debug`, 296 package
  descriptions (component and module descriptions, the extracts in `NeoConf/__CONFIG`), 268
  descriptions generated into `_neoout`, 413 value files and the 371 parameter-definition files.
  It writes, under `_neogen/neobuild/module/rtegen/neortecfggen`, `NeoRteCfgGen_Ecu_Extract.arxml`, a flat
  view and flat map of all component instances, `NeoRteCfgGen_Rte_EcucValues.arxml` (the RTE's own
  configuration) and `NeoRteCfgGen_EcucPartition_EcucValues.arxml`. No stage's file list names the
  `*_EOC.arxml` files (who reads them: to verify).
- **`rtegen.codegen.rtegen`** generates the RTE, `osNeeds.arxml` / `iocNeeds.arxml` (what the
  OS must provide) and `Rte_McSupportData.arxml`, the measurement and calibration description
  that the A2L step reads later ([note 05](05_a2l.md)).

The project's extract `NeoConf/__CONFIG/config_ecu_extr.arxml` (about 96 KB) holds 68
component-to-implementation mappings and three sender-receiver-to-signal mappings; a
companion `config_sys_extr.arxml` holds the system side.

> [!NOTE]
> The packages also hold 40 ARXML *templates* (`.arxml_tpl`, `.arxmlt`): skeletons that a
> generator completes. They are not read as descriptions; see
> [note 07](07_templates_and_module_metadata.md).

#### 3. Worked Example
**Reading a value file by hand.** A self-written, minimal value file for an invented module
`Demo` (its own `SHORT-NAME` left out to keep it short):

```xml
<ECUC-MODULE-CONFIGURATION-VALUES>
  <DEFINITION-REF DEST="ECUC-MODULE-DEF">/Vendor/Demo</DEFINITION-REF>
  <CONTAINERS>
    <ECUC-CONTAINER-VALUE>
      <SHORT-NAME>DemoGeneral</SHORT-NAME>
      <DEFINITION-REF DEST="ECUC-PARAM-CONF-CONTAINER-DEF">/Vendor/Demo/DemoGeneral</DEFINITION-REF>
      <PARAMETER-VALUES>
        <ECUC-NUMERICAL-PARAM-VALUE>
          <DEFINITION-REF DEST="ECUC-INTEGER-PARAM-DEF">/Vendor/Demo/DemoGeneral/DemoTimeoutMs</DEFINITION-REF>
          <VALUE>20</VALUE>
        </ECUC-NUMERICAL-PARAM-VALUE>
      </PARAMETER-VALUES>
    </ECUC-CONTAINER-VALUE>
  </CONTAINERS>
</ECUC-MODULE-CONFIGURATION-VALUES>
```

Read it outside-in: (1) the module and the definition it claims to follow, (2) each container
and its definition path, (3) each value with the path of its parameter definition. The
`DEST` attribute names the *kind* of the target, so a reader can check the type without
opening the definition. To validate the value you open the definition file at `/Vendor/Demo`
and find `DemoTimeoutMs`: its type, range and multiplicity. That is exactly what phase 1's
validate step does for every module before it generates.

#### 4. Elsewhere

| Need | Reference package | Open / public alternative |
|---|---|---|
| Schema | AUTOSAR XSD of the release | The same XSD is published with each AUTOSAR release |
| Validate a file | Configuration framework | `xmllint --schema` against the XSD; `lxml` in Python |
| Read the model | Vendor tool chain | Artop (for AUTOSAR members); Python libraries that parse ARXML (to verify) |
| Count kinds | Root elements | `grep -l '<ECUC-MODULE-DEF'` over the tree, as done for this note |

The lesson carries over to any toolchain: name files by kind, but count and check by element.

**Related**
- General: [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md) · [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md)
- Build: [From sources to a flashable image](../../02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md) · [Build stages in order](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md)
- This topic: [Parameter/variable description](02_parameter_variable_description.md) · [System constants and conditions](04_system_constants_and_conditions.md) · [Templates and module metadata](07_templates_and_module_metadata.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
