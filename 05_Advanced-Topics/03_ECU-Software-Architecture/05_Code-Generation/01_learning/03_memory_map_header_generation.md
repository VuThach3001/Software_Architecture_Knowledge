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
- When does a header name a section itself, and when does it leave the choice to the linker file?
- In which order does the compiler search the MemMap folders, and can two headers collide?
- What must be configured when a module declares a new kind of memory section?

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
headers, name a real section. They serve data that needs a special place: variables that
are initialised only after certain resets, data for one cluster, core or RAM
(`.bss.CLSTR.…`, `.bss.CORE…`, `.bss.SYSRAM…`), calibration constants and some code. The RTE's own header `Rte_MemMap.h` is one of the 269.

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

The central header lives with the package headers in `includes/project` and has one branch
for every such keyword. A branch can select a code section for its combination of
OS-Applications, or leave the code in the default section. This is the point of the design:
the integrator decides about the placement of component code in one file, and the 1,072
generated headers stay as they are.

##### Warnings worth reading
| Code (armemmap) | Meaning (own words) |
|---|---|
| `AR_MEMMAP_WARN_010` | Section has no symbol; keyword built from module and section name |
| `AR_MEMMAP_WARN_002` | Module description has no memory sections; no header content |
| `AR_MEMMAP_WARN_006` | The pragma configuration has no entry for a declared section |

The last one is a task for the integrator. A module description and the pragma configuration
are two inputs from two people, and this message says that they do not fit together yet.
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

1. The integrator adds an entry for no-init 32-bit variables to the pragma configuration. It
   names the section `.bss.NO_INIT_32` (an invented name).
2. In the next build, `armemmap` reads the new section from the description and runs the
   templates. The header `MyMod_MemMap.h` gets a branch for the start keyword with a
   `#pragma` for `.bss.NO_INIT_32`, and one for the stop keyword that returns to the default.
3. The linker file needs a rule for `.bss.NO_INIT_32`. The rule puts the section into a RAM
   area that start-up code does not clear.
4. The map file proves the result: the buffer must lie inside this area.

So one new section touches four places: description, source, pragma configuration and linker
file. If one of them is missing, the other three still look right. This is why the check in
the map file belongs to every change of a memory section.

#### 4. Elsewhere

| Aspect | Reference package | Vector / EB tools | Hand-written (open toolchain) |
|---|---|---|---|
| Source of sections | Module and component descriptions | Same, plus a MemMap module configuration | Developer's list |
| Pragma mapping | Templates per compiler and device in `NeoCel/MemMap` | Generic and section-specific mappings configured in the tool | One header with GCC `__attribute__((section(...)))` macros |
| Component placement | Keyword renamed per OS-Application, central header | Mapped per component or per memory class | Usually not separated |
| Section without a mapping | Message of the generator | Message of the generator (to verify) | Compile error from the `#error` branch |

**Related**
- [RTE configuration generation](01_rte_configuration_generation.md) · [RTE generator run](02_rte_generator_run.md)
- General: [Memory mapping](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md) · [Compiler abstraction](../../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/03_compiler_abstraction.md)
- [OS-Applications per core](../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md) — what the OS-Application names mean
- [Compiler and Linker](../../06_Compiler-and-Linker/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
