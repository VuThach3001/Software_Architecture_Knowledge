---
id: ecu-code-generation-n-03-memory-map-header-generation
title: "Memory map header generation: two generators, 1,341 headers"
kind: flow
packages: [NeoCel, Rte, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "5.1.2, 7.2.2" }
    - { release: R19-11, document: TR_Methodology, section: "3.1.2.7, 3.1.2.8" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap", symbols: ["<Module>_MemMap.h", Rte_MemMap.h] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neortecfggen", symbols: ["<Component>_MemMap.h"] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/project/NeoRteCfgGen_MemMap.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neoara2ltemplates" }
    - { package: NeoCel, path: "NeoCel/MemMap", symbols: [MemMap_ArTemplate.xpt, MemMap_ArUtils.ext] }
    - { package: logs, path: "build.log", symbols: [rtegen.codegen.armemmap, rtegen.conf.neortecfggen] }
status: reviewed
---

# Cornell Notes

## Topic: Memory map header generation: two generators, 1,341 headers

### Cue Column
- Which two build actions write `_MemMap.h` headers, and for which kind of software each?
- What does each generator read to know which sections a module or component has?
- Where do the compiler-specific `#pragma` lines come from?
- Why do component headers not contain a single `#pragma`?
- How many BSW headers place anything outside the compiler's default sections?
- In which order does the compiler search the MemMap folders, and can two headers collide?
- Which warning tells you that a declared memory section will not be placed as intended?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    B["BSW module description<br/>memory sections"] --> GB["Generate BSW<br/>memory mapping header"]
    S["Component implementation<br/>memory sections"] --> GS["Generate SWC<br/>memory mapping header"]
    P["Integrator's mapping<br/>section to pragma"] --> GB
    P --> GS
    GB --> HB["Module_MemMap.h"]
    GS --> HS["Component_MemMap.h"]
    HB --> CC["compiler"]
    HS --> CC
    classDef svc fill:#e6d9ff,stroke:#333
    classDef app fill:#cfe8ff,stroke:#333
    class B,GB,HB svc
    class S,GS,HS app
```
*One header per module and per component type, each generated from the sections its description declares and the integrator's mapping.*

Code that follows AUTOSAR never writes a `#pragma` itself. It defines a keyword such as
`MYMOD_START_SEC_CODE`, includes its memory mapping header, and the header turns the
keyword into whatever the compiler needs (the mechanism is in the general note
[Memory mapping](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md)).
The headers themselves are generated: one `{Mip}_MemMap.h` per BSW module description,
unless the description names its own file (SWS_MemoryMapping 5.1.2), and one
`{componentTypeName}_MemMap.h` per component type (7.2.2). Each must handle the start and
stop keyword of every memory section that the module's or component's implementation
declares. The methodology lists the two as separate tasks of the integrator: *Generate BSW
Memory Mapping Header* and *Generate SWC Memory Mapping Header* (TR_Methodology 3.1.2.7,
3.1.2.8). This note is about how the reference package runs those two tasks.

#### 2. In the Reference Package

```mermaid
flowchart TB
    subgraph SWC["Components: rtegen.conf.neortecfggen, 2 s inside a 4 min run"]
        direction LR
        RM["AUTOSAR model + OS-Application<br/>of every component instance"] --> RG["neortecfggen"]
        RG --> RH["1,072 Component_MemMap.h<br/>includes/neortecfggen"]
        RH --> RC["NeoRteCfgGen_MemMap.h<br/>includes/project"]
    end
    subgraph BSW["BSW modules: rtegen.codegen.armemmap, 1 min 34 s"]
        direction LR
        BM["565 ARXML files<br/>BSWMD memory sections"] --> AG["template engine"]
        TP["14 templates: NeoCel/MemMap profiles<br/>+ platform and customer pragma configs"] --> AG
        AG --> AH["269 Module_MemMap.h<br/>includes/armemmap"]
    end
    RC --> CC["build.compile"]
    AH --> CC
    classDef app fill:#cfe8ff,stroke:#333
    classDef svc fill:#e6d9ff,stroke:#333
    class RM,RG,RH,RC app
    class BM,AG,TP,AH svc
```
*Components and BSW modules take different routes. Only the BSW route contains real
pragmas; the component route renames keywords and leaves placement to one central header.*

##### BSW modules: `rtegen.codegen.armemmap`
The action runs last in the `rtegen` stage and took 1 min 34 s. It collects 14 template
files in `_neogen/neobuild/module/rtegen/neoara2ltemplates`. Six come from `NeoCel/MemMap`: the
generic template, its utilities and pragma profiles (a generic one and one per device
family, `MemMap_ArPragmaPf_<Device>`, one of them in a Green Hills variant). The other
eight are platform and customer pragma configurations (the customer ones for Green Hills
and for HighTec) and a second "updater" template set; the copy lists next to the folder
(`*_templates_files_copied.lst`) record which group each file belongs to. Its in-house template engine (an Eclipse application;
options in `_neogen/neobuild/module/rtegen/opt/neoara2l_memmap.opt`) then:

1. loads 565 ARXML files (76 s; schema warnings are printed but tolerated);
2. collects the memory sections of every BSW module description;
3. runs the templates once per module (about 9 s; the tool reports 85 s for the whole generation);
4. writes 269 headers to `_neogen/neobuild/filegroup/includes/armemmap` and their list to
   `_neogen/neobuild/module/rtegen/armemmap_h_files.lst`.

Each header is one `#if defined … #elif … #error` chain. Over all 269 files there are
2,010 start keywords and 3,948 `#pragma ghs section` lines. 3,626 of those lines select the
compiler's *default* section: the module's code and data stay where the compiler puts
them and the linker file decides by section name. The other 322 lines, spread over only 69
headers, name a real section. About a third tie variables to a particular reset
(`.bss.PORST.…`, `.bss.TRAPRST.…`, `.data.TRAPRST.…`); the rest are cluster-, core- or
RAM-specific data (`.bss.CLSTR.…`, `.bss.CORE…`, `.bss.SYSRAM…`), buffers shared with the
security module (`.bss.hsm…`), calibration constants, a few code sections and eight
label-only sections. The RTE's own header `Rte_MemMap.h` is one of the 269.

##### Components: inside `rtegen.conf.neortecfggen`
The RTE configuration generator of [note 01](01_rte_configuration_generation.md) writes
1,072 component headers in about two seconds, at the end of its run. They differ from the
BSW headers in two ways:

- **Code only.** Each header maps just the component's `START_SEC_CODE` and
  `STOP_SEC_CODE` keyword (in two spellings, upper and mixed case).
- **No pragma.** The keyword is renamed to one that names the OS-Applications whose tasks
  run the component, for example `NEORTECFGGEN_START_SEC_NeoApp_1_Q_1_NeoApp_2_Q_1_CODE`,
  and the header includes the central `NeoRteCfgGen_MemMap.h`. 17 different
  OS-Application combinations occur: 448 components run in one OS-Application, 501 in two,
  115 in three and eight in four to twelve.

The central header lives with the package headers in `includes/project` and has 26
branches for such keywords (one keyword appears twice), covering all 17 used ones. In this project every branch is empty, so component code lands in the
default code section. The point is preparation: memory partitioning by OS-Application
could be switched on by filling one file, without regenerating 1,072 headers (to verify
whether a build option fills it; the log shows the option for OS-Application-specific
address methods set to `n`).

##### Warnings worth reading
| Code (armemmap) | Count | Meaning (own words) |
|---|---|---|
| `AR_MEMMAP_WARN_010` | 106 | Section has no symbol; keyword built from module and section name |
| `AR_MEMMAP_WARN_002` | 15 | Module description has no memory sections; no header content |
| `AR_MEMMAP_WARN_006` | 14 | No pragma configuration for a declared section (e.g. a no-init or HSM-shared section) |

`AR_MEMMAP_WARN_006` is the one that matters: the section exists in the description, but
the generated header cannot place it, so its objects silently fall into a default section.
On the component side, `neortecfggen` warns five times that two descriptions produce a header
of the same name.

##### How the compile consumes them
The compile options (`_neogen/neobuild/filegroup/compiler/opt/_prj_c_compilegroup.opt`) list the
include folders in a fixed order: `project`, `corecfg`, `rtegen`, `data`, `neomsgcp`,
`corepost`, `armemmap`, `neortecfggen`, `swtrace`. The MemMap folders come late, and there is
no overlap: no header name appears in more than one of `project`, `armemmap` and
`neortecfggen` (checked by comparing the folder listings), so the search order cannot pick a
wrong copy today. About 3,380 of the 6,551 compiled project files include a
`*_MemMap.h` header directly (counting `#include` lines in any letter case). Placement by section name is then the linker's job; see
[Compiler and Linker](../../06_Compiler-and-Linker/README.md) (planned: section naming).

> [!TIP]
> To see where a module's variable really goes, open its header in
> `includes/armemmap`, find the keyword that the source uses before the variable, and
> read the pragma: `default` means "decided by the linker file", anything else names the
> output section directly.

#### 3. Worked Example
**A BSW module adds a no-init buffer.** The module's implementation description declares
a new section `VAR_NO_INIT_32`, and the source wraps the buffer in
`MYMOD_START_SEC_VAR_NO_INIT_32` / `…_STOP_…`.

- Next build, `armemmap` reads the section and runs the templates. If the pragma
  configuration has an entry for no-init 32-bit variables, the header gets a branch with a
  named `.bss` section.
- If not, the log prints `AR_MEMMAP_WARN_006` for that section. The header still gets a
  branch (otherwise the `#error` branch would stop the compile), but the branch holds only
  a comment saying the pragma configuration is missing. The buffer stays in whatever
  section is active, normally the default one, and is then probably cleared at start-up
  like any other variable (to verify in the start-up code).

The build stays green either way. Only the warning, or the map file, tells you the
buffer is not where the design wants it.

#### 4. Elsewhere

| Aspect | Reference package | Vector / EB tools | Hand-written (open toolchain) |
|---|---|---|---|
| Source of sections | Module and component descriptions | Same, plus a MemMap module configuration | Developer's list |
| Pragma mapping | Templates per compiler and device in `NeoCel/MemMap` | Generic and section-specific mappings configured in the tool | One header with GCC `__attribute__((section(...)))` macros |
| Component placement | Keyword renamed per OS-Application, central header | Mapped per component or per memory class | Usually not separated |
| Unmapped section | Warning, falls back to default | Usually an error (to verify) | Compile error from the `#error` branch |

**Related**
- [RTE configuration generation](01_rte_configuration_generation.md) · [RTE generator run](02_rte_generator_run.md)
- General: [Memory mapping](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md) · [Compiler abstraction](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/03_compiler_abstraction.md)
- [OS-Applications per core](../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md) — what the OS-Application names mean
- [Compiler and Linker](../../06_Compiler-and-Linker/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
