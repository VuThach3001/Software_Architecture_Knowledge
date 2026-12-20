---
id: ecu-architecture-overview-n-06-anatomy-of-a-bsw-module
title: Anatomy of a BSW module
kind: concept
packages: [Mem, NeoBSMM, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.2, 5.1.4, 5.1.6.1, 5.1.7.1" }
    - { release: R19-11, document: TPS_BSWModuleDescriptionTemplate, section: "3.2" }
    - { release: R19-11, document: TR_Methodology, section: "3.5.2.5, 3.5.2.9, 3.5.2.11, 3.5.2.19" }
  code:
    - { package: Mem, path: "Mem/NvM", symbols: [NvM_MainFunction] }
    - { package: NeoBSMM, path: "NeoBSMM/BswM" }
    - { package: NeoConf, path: "NeoConf/Mem/NvM" }
status: reviewed
---

# Cornell Notes

## Topic: Anatomy of a BSW module

### Cue Column
- Which parts does AUTOSAR's "BSW module delivered bundle" contain?
- What are the three layers of a BSW module description, and in which files does the reference package deliver them for `NvM`?
- In `Mem/NvM`, which files are static code, which are the configuration definition, which are the generator?
- What does `NvM_Prot_EcucValues.arxml` hold, and what does `NvM_NEOBAM.arxml` tell the framework?
- Which template files does the project copy into `NeoConf`, and why?
- How do the Java/FreeMarker generators of `NvM` differ from the Xpand generators of `BswM`?
- Which files does `NvM` leave in `_neoout`?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  D["BswModuleDescription: provided and required interfaces, dependencies"]
  B["BswInternalBehavior: schedulable entities, events, exclusive areas"]
  I["BswImplementation: code, vendor, version, vendorApiInfix"]
  D --> B --> I
```
*The three layers of a BSW module description: what the module offers, how it must be scheduled, and one concrete implementation.*

AUTOSAR delivers a BSW module as a *bundle*: core source code and headers, the interlink
header to the BSW scheduler, the module description in ARXML, optionally a generator,
pre-configured or recommended configurations, vendor-specific parameter definitions and
a build action manifest (TR_Methodology 3.5.2.5 and the artifacts 3.5.2.9–3.5.2.19). The
module description has three layers: the interface (`BswModuleDescription`), the
scheduling-relevant behaviour (`BswInternalBehavior`) and the implementation
(`BswImplementation`) (TPS_BSWModuleDescriptionTemplate 3.2). Source files are named
`<Mip>[_<Ie>].c`, include their own header, the MemMap header and, if scheduled, the
interlink header `SchM_<Mip>.h` (SWS_BSWGeneral 5.1.6.1); the public header `<Mip>.h`
declares the API (5.1.7.1). *Pre-configured* values are fixed by the supplier and cannot
be changed in integration (TR_Methodology 3.5.2.11). General topic:
[BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/).

#### 2. In the Reference Package
The NV memory manager `Mem/NvM` is a complete example. Its folder has about 200 files:

```mermaid
flowchart LR
  subgraph CODE["Static code"]
    C1["85 .c: NvM_Init.c, NvM_MainFunction.c, NvM_Job*.c ..."]
    C2["61 .h: NvM.h, NvM_Cbk.h, NvM_Prv*.h"]
  end
  subgraph DEF["Configuration definition"]
    P1["NvM_EcucParamDef_confrules.arxml"]
    P2["NvM_EcucParamDef.policy"]
    P3["NvM_Prot_EcucValues.arxml"]
  end
  subgraph GEN["Generator"]
    G1["NvM_NEOBAM.arxml"]
    G2["nvm/: 20 Java classes"]
    G3["nvm/templates: 24 .ftl"]
  end
  subgraph TPL["Templates for the project"]
    T1["NvM_Cfg_SchM.h_tpl"]
    T2["NvM_Prj_MainFunctionWrapper.c_tpl"]
  end
  M["NvM_MetaInfo.yaml"]
```
*Four kinds of content in one module folder: code that is compiled as is, the definition of what may be configured, the generator, and templates the project completes.*

##### Static code
- `NvM.h` is the implementation header with the public API; `NvM_Cbk.h` declares the
  callbacks that lower layers call.
- 85 C files split the module into one file per service or job (`NvM_ReadBlock.c`,
  `NvM_WriteBlock.c`, `NvM_JobRead.c`, `NvM_JobWrite.c`, `NvM_MainFunction*.c`), a typical vendor
  choice under the `<Mip>_<Ie>.c` rule.
- 58 private headers `NvM_Prv*.h`, with `_Inl.h` (inline functions), `_Types.h`
  (internal types) and `_Var.h` variants. See [08 Header suffix roles](08_header_suffix_roles.md).

##### Configuration definition
- `NvM_EcucParamDef_confrules.arxml` (about 6,000 lines) defines every container and
  parameter a project may set, with the supplier's rules attached.
- `NvM_EcucParamDef.policy` is a structured text file that walks the same containers
  (`Module NvM { Container NvMCommon { … } }`) and sorts their parameter names into named
  groups (general features, queue sizes, notifications, unsupported features kept only
  for AUTOSAR compatibility, …). It holds no values and no permissions; which tool reads
  the grouping is not visible in the package (to verify).
- `NvM_Prot_EcucValues.arxml` holds two complete block descriptors that the module needs
  for itself, `NvM_MultiBlock` and `NvM_ConfigId`, with all their properties set by the
  supplier — close to AUTOSAR's pre-configured configuration (whether the tool enforces
  them as such is to verify).

##### Generator
- `NvM_NEOBAM.arxml` is the module's build action manifest. It declares five actions:
  two *forwarders*, `NvM_GenerateArxml`, `NvM_GenerateCode` and `NvM_Export`, each with
  its input objects, Java classes and template patterns. Both forwarders write into NvM's
  own configuration: `NvM_ForwardServiceNeeds` turns the NV block needs that software
  components declare into NvM block descriptors (with the RTE callback names), and
  `NvM_ForwardWriteMon` adds a block for the write monitor when that feature is on.
- The Java packages under `Mem/NvM/nvm/` (`codegen`, `forward`, `arxmlgen`, `utils`,
  `validateSw`) read the configuration and fill 24 FreeMarker templates
  (`NvM_Cfg_c.ftl`, `NvM_Cfg_h.ftl`, `NvM_Report_txt.ftl`, …). `NvM.javapath` is an empty
  marker file; the reference package has 156 of them next to Java generators, and the few
  non-empty ones explain in a comment that the file marks its folder as Java source so
  that the configuration tool can process it.
- `NeoBSMM/BswM` shows the second generator style in the package: openArchitectureWare
  with 17 Xpand templates (`BswM_Cfg_c.xpt`, …), Xtend helpers (`.ext`), Check
  validations (`.chk`) and workflow files (`.mwe`).

##### Templates and output
The project copies `NvM_Cfg_SchM.h_tpl` to `NeoConf/Mem/NvM/NvM_Cfg_SchM.h` and fills in how
the module's exclusive areas are protected; `NvM_Prj_MainFunctionWrapper.c_tpl` is a
starting point for project code that calls the main function. After the configuration
process `_neoout` holds 17 `NvM_*` files: configuration C and headers, a generated
`NvM_Cfg_BSWMD.arxml` and `NvM_Static_Cfg_BSWMD.arxml`, a service-component description
`NvM_Cfg_SWCD.arxml` for the RTE, and `NvM_Report.txt`.

> [!NOTE]
> In the reference package the BSW module description is **generated** by
> `NvM_GenerateArxml`, not shipped as a fixed file: `NvM_Static_Cfg_BSWMD.arxml` holds the
> implementation and 51 module entries, `NvM_Cfg_BSWMD.arxml` the internal behaviour (the
> main function as schedulable entity, 38 called entities) and measurement data types.
> Why it is generated rather than shipped is not stated (to verify).

#### 3. Worked Example

```mermaid
sequenceDiagram
  participant F as Configuration framework
  participant B as NvM_NEOBAM.arxml
  participant J as NvM Java generator
  participant C as NeoConf/Mem/NvM
  participant O as _neoout
  F->>B: read declared actions
  F->>J: run forwarders
  J->>C: read block configuration
  J->>F: block descriptors added to NvM's own configuration
  F->>J: run GenerateArxml and GenerateCode
  J->>O: NvM_Cfg_*.c/h, BSWMD, SWCD, report
  Note over F,O: later: rtegen reads the SWCD and BSWMD, compile builds static plus generated code
```
*One module through the configuration process. The action logs show this order in this run: both forwarders, then GenerateArxml, GenerateCode and Export, all within 40 s (13:56–13:57).*

Adding an NV block shows every part at work: the block is a new container in
`NeoConf/Mem/NvM/NvM_EcucValues.arxml` (or, for a software component, an NV block need that
`NvM_ForwardServiceNeeds` turns into such a container), its allowed parameters come from
the confrules file, the code generator writes it into `NvM_Cfg.c`, and the static code in
`NvM_Job*.c` handles it at run time without any change.

#### 4. Elsewhere
| Part | Reference package | Open alternative |
|---|---|---|
| Static code | `<Mip>_*.c`, `<Mip>.h`, private headers | Same, in any C project |
| Configuration definition | `_EcucParamDef_confrules.arxml` | Kconfig, JSON Schema, YAML schema |
| Generator | Java + FreeMarker, or Xpand/Xtend | Python + Jinja2 |
| Build actions | `_NEOBAM.arxml` | CMake custom commands, Ninja rules |
| Module description | Generated BSWMD | Hand-written header comment or none |

**Related**
- General: [BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/), [Memory Stack](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/)
- Track: [03 Configuration Process](../../03_Configuration-Process/), [11 Basic Software / Memory Stack](../../11_Basic-Software/02_Memory-Stack/), [Atlas: Memory Stack](../../18_Package-Atlas/14_Memory-Stack/)
- This unit: [05 Anatomy of a package](05_anatomy_of_a_package.md), [07 Anatomy of an application component](07_anatomy_of_an_application_component.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
