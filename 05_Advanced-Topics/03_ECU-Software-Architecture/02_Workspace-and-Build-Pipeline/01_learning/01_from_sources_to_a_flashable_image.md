---
id: ecu-workspace-and-build-pipeline-n-01-from-sources-to-a-flashable-image
title: From sources to a flashable image
kind: flow
packages: [NeoConf, NeoOs, Rte, NeoCel, NeoBswLib]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.6, 2.7, 2.10" }
    - { release: R19-11, document: TPS_ECUConfiguration }
  code:
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay" }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
status: reviewed
---

# Cornell Notes

## Topic: From sources to a flashable image

### Cue Column
- Which two phases turn the workspace into an image, and what does the first hand to the second?
- Name the build stages in order, from `configure` to `writeback`.
- Which stages take the longest — in summed action time, and on the wall clock?
- Which folder does each stage write: `_neoout`, `_neofwd`, `_neogen/neobuild`, `_bin/neobuild`, `_neolog`?
- Why is the OS generated *after* the RTE and *before* compilation?
- Why does the link run three times?
- What are the deliverables, and who uses each one?

### Notes Section

#### 1. Essence
AUTOSAR describes ECU integration as a chain: configure the basic software, generate
the RTE and the BSW configuration code, then compile, link and produce the files a
flasher and a calibration tool need (TR_Methodology 2.6 and 2.7). The compile step
itself is ordinary C compilation — see the general note
`02_Software/05_Build-System/01_Compilers-GCC` (01): one translation unit at a time,
one section per object, then a linker script decides where everything goes. What makes
an ECU build different is how much of the C is **generated** before the compiler runs,
and how much work happens **after** the link.

#### 2. In the Reference Package

```mermaid
flowchart LR
    subgraph P1["Phase 1 · BSW configuration process"]
        direction TB
        DEF["Parameter definitions<br/>…_EcucParamDef_confrules.arxml"] --> GEN
        VAL["Project values<br/>NeoConf/Package/Module/…_EcucValues.arxml"] --> GEN
        NEOBAM["Build-action manifests<br/>one .neobam per module"] --> GEN
        GEN["Generator actions, ordered by the data they read and write<br/>register, forward, validate, generate … interleave"]
    end
    subgraph P2["Phase 2 · software build"]
        direction TB
        RTE["rtegen · data · corepost<br/>more generated C"] --> CL["compile · link"]
        CL --> PB["asap2 · exectarget · writeback"]
    end
    GEN -->|"configuration code, reports"| OUT[("_neoout")]
    GEN -->|"record of forwarded values"| FWD[("_neofwd")]
    OUT --> RTE
    PB --> BIN[("_bin/neobuild<br/>ELF · hex · A2L")]
```
*Phase 1 only configures and generates; phase 2 starts from what phase 1 left in `_neoout` and ends in `_bin/neobuild`. `_neofwd` only keeps a record of the forwarded values; phase 2 does not read it.*

##### Two phases
1. **BSW configuration process.** Each BSW module ships parameter definitions
   (`*_EcucParamDef_confrules.arxml`), the project supplies values
   (`NeoConf/<Package>/<Module>/*_EcucValues.arxml`), and a build-action manifest per
   module (`*.neobam` or `<Module>_NEOBAM.arxml`) declares the module's generator actions,
   each named after what it does (register, set globals, prepare, forward, validate,
   generate); the framework runs them in an order derived from the data they read and
   write, one action at a time. Output:
   configuration code and reports in `_neoout`, a record of the values passed between modules in `_neofwd`,
   a log in `_neolog/bsw/ConfProcessLog.txt`. Details: `03_Configuration-Process`.
2. **Software build.** A build framework runs a fixed sequence of actions on the whole
   workspace and writes `_neogen/neobuild` (intermediates) and `_bin/neobuild` (deliverables).

##### The software build, stage by stage
| # | Stage | What happens | Time in one full build |
|---|-------|--------------|------------------------|
| 1 | `configure`, `coreproc` | Read project and component list; collect headers and memory-layout inventory files of all packages | < 1 min |
| 2 | `rtegen` | Build the ECU extract and RTE configuration values, generate the RTE (`Rte.c`, one C file per OS task, ~2,700 headers) and the MemMap headers | 6.5 min |
| 3 | `data` | Validate parameter/variable descriptions, generate calibration and measurement data code and the A2L parts | 38 min |
| 4 | `corepost` | Plausibility of fault-management data, **generate and compile the OS kernel** from the OS configuration export, generate the software-trace configuration | 1.4 min |
| 5 | `build.compile` | Assemble, compile about 6,600 units, archive libraries | 19 min |
| 6 | `build.link` | Linker file from the memory layout, link relocatable → redirect references to message copies (`gvared`) → link absolute, generate hex | 1.3 min |
| 7 | `asap2` | Compute addresses, merge and extend the A2L | 2.2 min |
| 8 | `exectarget` | Patch calibration data into the hex, merge hex files and add checksums, prepare bypass hooks | 7 min |
| 9 | `writeback` | Copy results to `_bin/neobuild` | < 1 min |

The action times add up to about 77 minutes, but some data-stage actions run in
parallel, so the software build takes about 57 minutes of wall-clock time (see
[note 04](04_build_stages_in_order.md)). Generation weighs as much as compilation: in
summed action time the **data stage** — thousands of parameter and variable descriptions
validated and turned into code and A2L fragments — takes 38 min, twice the compile
stage's 19 min; on the wall clock its parallel actions bring it down to 17.5 min, just
under the 19.8 min of compiling.

```mermaid
gantt
    title Software build of the reference package, wall clock
    dateFormat HH:mm:ss
    axisFormat %H:%M
    section Generate
    configure and coreproc 0.3 min :s1, 14:11:11, 14:11:29
    rtegen 6.6 min                 :s2, 14:11:29, 14:18:03
    data 17.5 min                  :crit, s3, 14:18:03, 14:35:32
    corepost 1.5 min               :s4, 14:35:32, 14:36:59
    section Build
    compile 19.8 min               :crit, s5, 14:36:59, 14:56:48
    link 1.3 min                   :s6, 14:56:48, 14:58:06
    section After the link
    asap2 2.3 min                  :s7, 14:58:06, 15:00:22
    exectarget 6.9 min             :s8, 15:00:22, 15:07:15
    writeback 0.6 min              :s9, 15:07:15, 15:07:49
```
*The nine stages to scale, from the start times in `_neolog/neobuild/performanceLog.txt`: data and compile dominate. The table adds up action times (about 77 min); the wall clock is about 57 min because four of the data stage's actions run in parallel — see note 04.*

##### Why this order
- The RTE comes first because it decides which runnables run in which OS task and
  generates the task bodies; the OS configuration must agree with it.
- The OS kernel is generated in `corepost`, after the RTE and the data stage, because
  it reads results of both: the post-process step first scans the RTE's task files and
  reads the message-copy configuration written in the data stage
  (`_neogen/neobuild/module/data/neomsgcp/neomsgcp_coprocinfo_conf.xml`), and the OS generator's options
  name the RTE generation's IOC needs (`_neogen/neobuild/module/rtegen/iocNeeds.arxml`) as an input
  besides the OS export (post-process log in `_neolog/neobuild/module/corepost/os_postproc`, options
  file `_neogen/neobuild/module/corepost/os_postproc/neo_OsShell_RTAOS.opt`).
- Everything generated must exist before `build.compile`, which only compiles.
- Post-link stages need final addresses: the A2L and the calibration patching read
  the ELF and the map.

##### Where things land
- `_neogen/neobuild/filegroup/src_files/<stage>` and `…/includes/<stage>`: generated sources and
  headers per generator folder (`rtegen`, `armemmap`, `neortecfggen`, `neomsgcp`, `data`, `corepost`; `neomsgcp` is filled by the message-copy step inside the `data` stage).
- `_neogen/neobuild/module/build`: the generated linker file.
- `_bin/neobuild`: ELF (~120 MB with debug information), hex (~40 MB), A2L (~95 MB), a
  variant of the A2L without bypass hooks and two internal A2L variants, plus two Green
  Hills debugger files (`.dla`, `.dnm`).

#### 3. Worked Example
Follow the OS through the build. Its configuration lives in
`NeoConf/NeoOs/Os/Os_EcucValues.arxml`; during the configuration process the scheduling
extension combines it with the converted schedule (the input file in `_neofwd`) and exports
the complete OS configuration to `_neoout/neo_OsArSchedExtn_OsConfigExport_EcucValues.arxml`.
In `corepost`, the OS generator reads that export and writes 102 C files — roughly one
per OS service — and 7 assembler files into `src_files/corepost`, and `Os.h`, `Os_Cfg.h`,
`Os_ConfigInterrupts.h` and `Ioc.h` into `includes/corepost`. It then compiles the
kernel itself into `_neogen/neobuild/module/corepost/libs/RTAOS.a`; `build.compile` does not
compile these C files (no compile list names them) and only makes a reduced copy of the
library, `_reduced_rtaos.a`, without eight objects. The link places the kernel code and
each task's stack where the memory layout says; the map file then shows every OS
object's address. The package itself is described in the atlas page
`18_Package-Atlas/15_System-Services` (07 `NeoOs`).

#### 4. Elsewhere
- The phases are tool-independent: *configure → generate → compile → link → post-process*.
- An open toolchain can use **CMake/Ninja** for the sequence, **Python or Jinja templates**
  for configuration generators, **GCC/LLVM** for compile and link, **objcopy/srec_cat**
  for hex files and checksums, and an open A2L library for the calibration description.
- What must survive the change of tools: generated code before compilation, a linker
  script generated from one memory-layout source, and post-link steps that read the ELF.
  See `06_Product_Concepts/01_Open-Toolchain-ECU-Platform`.

### Summary Section
<!-- Written by me, from memory, after practising. -->
