---
id: ecu-architecture-overview-n-08-header-suffix-roles
title: Header suffix roles
kind: concept
packages: [NeoAirMod, Mem, NeoCdGen, NeoCel, generated_intermediates, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.3, 5.1.6.1, 5.1.7.1, 5.1.7.2" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.2" }
    - { release: R19-11, document: SWS_RTE, section: "5.3.3, 5.3.6" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon", symbols: [NeoEGRClgLP_Mon_Proc] }
    - { package: Mem, path: "Mem/NvM" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes" }
status: reviewed
---

# Cornell Notes

## Topic: Header suffix roles

### Cue Column
- Which headers must every AUTOSAR BSW source file include, and why each?
- What do the legacy suffixes `_pub`, `_inf`, `_prot` and `_priv` mean, and who may include each?
- What do `_Prv`, `_Inl`, `_Types`, `_Cbk` and `_Cfg` mean in BSW modules?
- Which header suffixes are always generated, and in which folder or stage?
- Why does a legacy `.c` file include its `_priv.h` several times?
- Given a header name you have never seen, how do you guess its role in five seconds?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  C["Mip.c"] --> H["Mip.h: public API"]
  C --> MM["Mip_MemMap.h: sections"]
  C --> S["SchM_Mip.h: BSW scheduler"]
  C --> CF["Mip_Cfg.h: configuration"]
  H --> ST["Std_Types.h"]
  O["Other module"] --> H
```
*The AUTOSAR rule set for one BSW source file: its own header, the memory-mapping header, the interlink header if scheduled, and configuration; users include only the public header.*

AUTOSAR fixes a few header roles for BSW modules. The *implementation header*
`<Mip>.h` declares the API and is what other modules include (SWS_BSWGeneral 5.1.7.1);
it includes `Std_Types.h`. Every implementation source includes its own header, the
memory-mapping header `<Mip>_MemMap.h` (5.1.6.1; rules for that header in
SWS_MemoryMapping 7.2.2) and, if it uses the BSW scheduler, the *module interlink
header* `SchM_<Mip>.h`. A module that offers AUTOSAR services also includes its
generated application header `Rte_<swc>.h`, but only in files that no other module
includes (5.1.7.2; SWS_RTE 5.3.3). Underneath all of it sits one principle: import only
what you need and export only what others need (5.1.3). Everything else — private
headers, inline headers, type headers — is left to the supplier. General topic:
[BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/).

#### 2. In the Reference Package
Two naming families meet: the legacy application convention (lower-case,
`_pub/_inf/_prot/_priv`) and the BSW convention (module prefix, `_Prv/_Inl/_Types/_Cfg`).
Counts are header files in package folders, case variants together.

Why two families? The basic software follows the AUTOSAR file rules and adds private,
inline and type headers per module, because one module is split over dozens of C files
that must share internal declarations without exposing them. The legacy application
grew up with one C file per function component, so its problem is different: keeping a
function's imports in one place and its state invisible to everyone else. Both answer
the same principle — export as little as possible — at a different scale. A third group
is not written by anyone: configuration, RTE, memory-mapping, data and message headers
come out of generators and must be read, never edited.

##### Legacy application headers
| Suffix | Count | Role | Included by |
|---|---|---|---|
| `_pub.h` | about 590 | **Public**: prototypes of the component's processes and exported functions | the module or package header, the scheduler side |
| `_inf.h` | about 560 | **Interface/import list**: includes everything the component uses — services, other packages' headers, its own generated `_dat.h` and `_msg.h`, its `_prot.h` | only the component's own `.c` |
| `_prot.h` | about 280 | **Protected**: constants shared by the parts of one component (bit positions, limits) | the component's files |
| `_priv.h` / `_private.h` | about 260 | **Private**: static variables and local functions, split into code sections | only the component's own `.c`, several times |
| `<name>.h` without suffix | — | Module or package aggregate: re-exports the `_pub.h` files below it | other packages |

The private header is included more than once on purpose: each inclusion selects a
different `CODE_SECTION`, so the static data and the local functions land in the right
place of the `.c` file. This is why the rule "include guards on every header" has an
exception here (an `#elif` branch of the guard).

##### BSW headers
| Suffix | Count | Role |
|---|---|---|
| `<Mip>.h` | one per module | Public API (AUTOSAR implementation header) |
| `_Types.h` | about 190 | Types of the module, shared with users or internal |
| `_Cbk.h` | 32 | Callback prototypes for lower modules |
| `_Prv*.h` / `_Priv.h` | about 590 | Private to the module (NvM alone: 58) |
| `_Inl.h` / `_inl.h` | about 220 | Inline functions, included by private headers |
| `_Cfg_SchM.h` | about 100 | Project-filled protection of exclusive areas (template `_tpl`, copy in `NeoConf`) |
| `_MemMap.h` | about 50 static | Memory sections of the module |

##### Always generated
| Header | Where | Made by |
|---|---|---|
| `<Mip>_Cfg.h` | `_neoout` (194) | module generator in the configuration process |
| `SchM_<Mip>.h` | `_neogen/neobuild/filegroup/includes/rtegen` (338) | RTE generator, BSW scheduler part |
| `Rte_<swc>.h`, `Rte_<swc>_Type.h` | same folder (about 2,350 `Rte_*` headers) | RTE generator |
| `<x>_MemMap.h` | `…/includes/armemmap` (269) | MemMap generation in `rtegen` |
| `<fc>_dat.h` | `…/includes/data` (about 1,775) | data stage, from `_neoparvar.xml` |
| `<module>_msg.h` | `…/includes/neomsgcp` (368) | data stage (`data.data`) |

> [!TIP]
> Five-second rule: lower-case with `_pub/_inf/_prot/_priv` → legacy application;
> module prefix with `_Prv/_Inl/_Types` → BSW internals; `_Cfg`, `SchM_`, `Rte_`,
> `_MemMap`, `_dat`, `_msg` → generated, look in `_neoout` or `_neogen`, never in the package.

`NeoCdGen` adds its own family for model code: `_limit.h` / `_nolimit.h` and `_sat.h`
variants of arithmetic helpers, chosen by whether the generated code needs saturation.

#### 3. Worked Example

```mermaid
flowchart TB
  C["neoegrclglp_mon.c"] --> INF["neoegrclglp_mon_inf.h"]
  C --> PRIV["neoegrclglp_mon_priv.h (x5)"]
  INF --> SRV["service headers: neosrvb.h, neodsm.h ..."]
  INF --> OWN["neoegrclglp.h"] --> PUB["neoegrclglp_mon_pub.h"]
  INF --> MSG["neoegrclglp_msg.h (generated, data.data)"]
  INF --> DAT["neoegrclglp_mon_dat.h (generated, data)"]
  INF --> PROT["neoegrclglp_mon_prot.h"]
```
*The include graph of one legacy component: one import list, one private header used per code section, and two generated headers that carry messages and data.*

`neoegrclglp_mon.c` includes `common.h`, then `neoegrclglp_mon_inf.h`, then
`neoegrclglp_mon_priv.h` five times. The `_inf.h` pulls in the service headers it needs (base
services, fault management, bypass), the package's own aggregate `neoegrclglp.h` (which
re-exports `neoegrclglp_mon_pub.h` with the three process prototypes), the generated
message header `neoegrclglp_msg.h`, the generated data header `neoegrclglp_mon_dat.h` and the
protected header with bit positions. During the build, the project headers are copied
to `_neogen/neobuild/filegroup/includes/project` (about 4,700 files), next to the generated ones,
so the compiler finds all of them through a handful of include paths.

#### 4. Elsewhere
| Role | Reference package | Common C practice |
|---|---|---|
| Public API | `_pub.h`, `<Mip>.h` | `include/<lib>/x.h` |
| Internal shared | `_prot.h`, `_Prv.h` | `src/x_internal.h` |
| File-local | `_priv.h` sections | `static` in the `.c` file |
| Import list | `_inf.h` | ordinary includes at the top of the `.c` |
| Generated | `_Cfg.h`, `_dat.h`, `_msg.h`, `Rte_*` | `config.h` from CMake or Kconfig `autoconf.h` |

The reference package spells out with suffixes what ordinary projects leave to folder
layout and to `static`. That makes the role of a header visible in every include line,
which helps when thousands of headers are copied into one include folder for the build
and the folder structure no longer tells you anything.

**Related**
- General: [BSW General](../../../../02_Software/19_AUTOSAR/05_BSW-General/), [RTE](../../../../02_Software/19_AUTOSAR/04_RTE/)
- Track: [05 Code Generation](../../05_Code-Generation/), [06 Compiler and Linker](../../06_Compiler-and-Linker/)
- This unit: [06 Anatomy of a BSW module](06_anatomy_of_a_bsw_module.md), [07 Anatomy of an application component](07_anatomy_of_an_application_component.md), [10 Naming and prefixes](10_naming_and_prefixes.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
