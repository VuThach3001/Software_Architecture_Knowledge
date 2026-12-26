---
id: ecu-simulation-and-ci-n-03-sil-build-scripts
title: SIL build scripts
kind: flow
packages: [NeoTOOLCONF, NeoSIL_Tools, NeoVBsw, NeoConf]
sources:
  code:
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/sil_vecu_toolchain.neobam" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/sil_ecu_exclude.mwa" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools/apply_vecu_patches.bat" }
    - { package: NeoSIL_Tools, path: "NeoSIL_Tools/Common_SIL/vECU_Creator.py" }
    - { package: NeoVBsw, path: "NeoVBsw/vEcu/vEcu_execVecuScripts.bat" }
    - { package: NeoVBsw, path: "NeoVBsw/vEcu/vEcu_execVecuPostBuildScript.bat" }
    - { package: NeoConf, path: "NeoConf/NeoVBsw/NeoVBswConf/lnkcmd.inv" }
status: reviewed
---

# Cornell Notes

## Topic: SIL build scripts

### Cue Column
- Why does the PC build need a finished ECU build first?
- Which three targets does the tool chain offer, and which actions does each one run?
- What changes between the two compiler calls for the same source file?
- How is a source file patched without touching the original?
- How do the two builds stay out of each other's way?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SRC["Sources and<br/>configuration"] --> E["ECU build"]
    E --> TGT["Image for<br/>the controller"]
    E -->|"generated code,<br/>A2L, address list"| T["Transform"]
    SRC --> T
    VB["Virtual BSW"] --> T
    T --> P["PC build"]
    P --> DLL["Library for<br/>the simulator"]
    classDef a fill:#cfe8ff,color:#17324d
    classDef b fill:#fff3b0,color:#4a4010
    class E,TGT a
    class VB,T,P,DLL b
```
*The PC build comes second. It uses what the ECU build has generated, so both images come from one configuration.*

A simulation is only useful if it contains the same software as the product. The simplest
way to be sure is to use the same inputs: the same sources, the same generated code and
the same description files. Only the last steps differ: another compiler, another linker
file and another set of drivers around the code.

A script that builds a virtual ECU therefore has four jobs:

1. collect the inputs from the product build;
2. leave out what cannot run on a PC;
3. add the simulation code;
4. compile, link and pack.

#### 2. In the Reference Package

```mermaid
flowchart TB
    A["1-3 · Prepare<br/>get simulation settings,<br/>create files, register patches"] --> B["4-6 · ECU build<br/>configuration run,<br/>software build"]
    B --> C["7-9 · Transform<br/>apply patches, create the<br/>second workspace, copy files"]
    C --> D["10-14 · Virtual BSW<br/>run generators,<br/>register the results"]
    D --> E["15-16 · PC build<br/>compile, link, post build"]
    E --> F["17-22 · Deliver<br/>simulator project, A2L,<br/>hooks, results, documents"]
    classDef ecu fill:#cfe8ff,color:#17324d
    classDef sim fill:#fff3b0,color:#4a4010
    class B ecu
    class A,C,D,E,F sim
```
*The 22 actions of the tool chain, in six groups. Only the blue group builds the real ECU.*

##### One chain, several targets
The chain is one [build action manifest](../../03_Configuration-Process/01_learning/03_build_action_manifests.md),
`sil_vecu_toolchain.neobam`. Each action has a condition that says for which target it runs.

| Target | Actions | Use |
|---|--:|---|
| `full` | 22 | Everything, from the sources to the simulator project |
| `ecu` | 4 | The ECU build and its preparation (2, 4, 5, 6) |
| `vecu` | 19 | Only the PC part; the ECU build must already be there |
| Single-purpose names | 1 each | Repeat one step: settings, simulator project, hooks, patch document, interface list |

This split saves time. When only a simulation file has changed, `vecu` is enough. It uses the
files of the last ECU build, so that build must be up to date.

##### The second workspace
The *transform* action creates a new workspace next to the first one, with `_SIL` at the
end of its name. The two builds do not share output folders. The transform copies:

- all sources and headers of the ECU workspace, including the generated ones, except files
  that carry an "ignore for the simulation" mark;
- the virtual BSW and its configuration;
- the patch folder and the shared-software libraries for the PC;
- the final A2L file and the address list of the ECU build.

The other direction is closed too. `sil_ecu_exclude.mwa` keeps the virtual BSW out of the
ECU build.

##### Same source, two compilers
| Setting | ECU build | PC build |
|---|---|---|
| Compiler | Commercial compiler for the controller | MinGW GCC, 32-bit |
| Optimisation | Options of the controller compiler | `-Os`; the build tool's default `-O1` is removed |
| Debug information | As the project needs it | Always on |
| Simulation switches | Not set | Several, for drivers, router and virtual BSW |
| Linker file | [Memory map of the controller](../../06_Compiler-and-Linker/01_learning/07_linker_file_anatomy.md) | `lnkcmd.inv`, a GNU linker script for a Windows image |
| Result | ELF and hex | DLL, map file, A2L |

One added option is `-fshort-enums`. With it GCC gives an enumeration only as many bytes as its
values need. Such options matter when two compilers build the same source: the size of a
structure depends on the size of its members. A 32-bit image also keeps pointers at four bytes.

##### Work before and after the compiler
One batch script runs before the PC build. It reduces the address list, patches
direct memory accesses, replaces functions (note 02) and starts the generators of the
virtual modules. The script checks the result of each step and stops with a message if one fails.

A second script runs after the link. It makes lists of RAM and
saved data, extends the A2L file for the new addresses, and packs the FMU.

The Python scripts in `NeoSIL_Tools` prepare all this. One of them fills the manifest
and the tool settings from the project data, so nobody edits them by hand for each version.
Other scripts copy files, adapt the A2L file and write an Excel list of the interfaces.

##### Patches that leave the original alone
Sometimes a source file cannot run on a PC. Then the project adds a patch file.
The patch script works in this order:

```mermaid
flowchart TB
    P["Patch file"] --> K{"File name fits<br/>the content?"}
    K -->|"no"| ERR["Remember the error"]
    K -->|"yes"| F{"Source is part<br/>of the build?"}
    F -->|"no"| N["Next patch"]
    F -->|"yes"| S["Copy the source<br/>without comments"]
    S --> G["Apply the patch<br/>to the copy"]
    G -->|"does not fit"| ERR
    G --> X["Put the original<br/>on the ignore list"]
    X --> N
    ERR --> N
    N --> R["At the end: failed<br/>if any error"]
```
*All patches are tried before the script fails, so one run shows every problem.*

Comments are removed first. So a changed comment in the original does not break the patch.
If the patched copy is the same as last time, the script restores the old file time.
The build tool then sees no change and compiles nothing again.

#### 3. Worked Example
**Which target do I need?** Three changes on one day:

| Change | Target | Why |
|---|---|---|
| A model in `NeoVBsw` | `vecu` | The ECU build does not contain this file |
| A new BSW parameter | `full` | Generated code changes, so the ECU build must run first |
| Only the product, no simulation | `ecu` | The PC part is not needed |

Now the time, with invented numbers: the ECU build takes 110 minutes and the PC part 40
minutes. A person changes a model five times.

- With `full`: 5 × 150 = 750 minutes.
- With `full` once and `vecu` four times: 150 + 4 × 40 = 310 minutes.
- Saved: 440 minutes.

The saving is real only if no configuration changed in between. When you are not sure, compare
the date of the ECU build with the date of the last change.

#### 4. Elsewhere
| Need | Reference package | Alternatives |
|---|---|---|
| Two images from one source tree | Second workspace, second build | CMake presets with one toolchain file each |
| Choose the driver | Compile switch and exclude list | CMake target `hal_host` or `hal_target` |
| Changes for one platform | Patch files on copies | Zephyr: `native_sim` board; device tree overlays |
| Keep patches small | `git apply` with checks | `quilt`, Yocto `.patch` files in a recipe |
| Exchange format | FMU | A plain shared library with an own C interface |

**Related**
- [Virtual ECU](01_virtual_ecu.md) · [Virtual BSW stubs](02_virtual_bsw_stubs.md) · [CI reports](04_ci_reports.md)
- [Two-phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md) · [A2L extension](../../07_Post-Build/01_learning/04_a2l_extension.md)
- General: [Compiler flags that matter](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
