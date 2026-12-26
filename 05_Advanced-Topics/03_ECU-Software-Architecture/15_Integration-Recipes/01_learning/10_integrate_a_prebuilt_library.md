---
id: ecu-integration-recipes-n-10-integrate-a-prebuilt-library
title: Integrate a prebuilt library
kind: recipe
packages: [NeoOs, NeoConf, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_SwTrace" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_SwTrace" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/prj_libraries.lst" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/obj_linker_cmd.lcf" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/relocatable.map" }
    - { package: logs, path: "_neolog/neobuild/fileinfo.csv" }
status: reviewed
---

# Cornell Notes

## Topic: Integrate a prebuilt library

### Cue Column
- What must the supplier tell me about a library before I link it?
- Why does the example have its own module around the library?
- Which file proves that code of the library is in the image?
- Why does the linker take only some members of an archive?
- Who decides the memory region of the library sections?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Archive .a"] --> L["Linker"]
  H["Headers"] --> W["Wrapper module"]
  C["Configuration"] --> W
  W -->|"calls"| L
  M["Memory placement"] --> L
  L --> I["Image<br/>only the members that somebody needs"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef drv fill:#fff3b0,color:#4a4010
  class A,H drv
  class W,C,M,L,I app
```
*The archive is only one of four inputs. Without a caller, nothing of it reaches the image.*

A **prebuilt library** is an archive of object files without the source code. A project uses one
to protect know-how, or to keep exactly the code that somebody has tested. AUTOSAR supports the idea: a component can be
delivered as object code, together with its description (SWS_RTE 3.1.1).

You cannot recompile it. So all agreements between caller and library, such as data types, compiler options and section
names, were made on the day when the supplier built it. The general steps are in
[Compilers](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md).

#### 2. In the Reference Package

The recipe follows the six libraries of a timing measurement tool, GLIWA T1. They come as archives with headers. The module
`NeoOs/neo_SwTrace` connects them with the software. The files for the target device lie in a
separate folder beside it.

##### What you need first

Ask the supplier for this list.

| Question | Why |
|---|---|
| Which compiler, version and options? | Calling rules and data sizes must be the same on both sides |
| Which section names? | The linker file must place them |
| Which functions must the project provide? | Otherwise the link stops with unresolved symbols |
| Which interrupts, timers or stacks does it use? | It shares them with the rest |
| How do I read the version? | You must know later what is inside |

##### The steps

`libfandemo.a` and all names with *FanDemo* are invented.

| # | File | Change | Check |
|---|---|---|---|
| 1 | `<package>/FanDemoLib/` | Add the archive and its headers, unchanged, and register them in the component list | The archive has a row with class *library* in `fileinfo.csv` |
| 2 | – | Build | The archive is in `prj_libraries.lst` and in the `GROUP` of `obj_linker_cmd.lcf` |
| 3 | Wrapper module `FanDemoAd` | Write a small module that is the only caller of the library | No other file includes the header of the library |
| 4 | `NeoConf/<package>/FanDemoAd/` | Put the project settings and the functions that the library expects here | No unresolved symbol |
| 5 | Memory mapping header, linker relocation headers | Give each section of the library a place | Each section is in the intended memory in the map file |
| 6 | `neo_osarschedextn_schedcfg.neosched` | Schedule the wrapper, if it is cyclic | The task body calls it |
| 7 | – | Build and test | Members of the archive are in `relocatable.map` |

**Step 3 is the main idea of the example.** The module `neo_SwTrace` has its own parameter definition, its own
generator action and templates for the files that a project must fill in. Other software reaches the tool only through
the header of this module. If the tool changes its interface, only this module and its project files change.

**Step 5** uses the same mechanism as AUTOSAR memory mapping (SWS_MemoryMapping 7.2), but with the names of the supplier.
A header of the library contains the section switches. The relocation headers of the project then decide the
memory region. See [Linker file anatomy](../../06_Compiler-and-Linker/01_learning/07_linker_file_anatomy.md).

##### What is generated

| Output | Content |
|---|---|
| `prj_libraries.lst` | All archives of the link, with their folders. Eleven in the recorded build |
| `obj_linker_cmd.lcf` | The link input, with all archives in one group |
| `neo_SwTrace_Cfg.h`, `neo_SwTrace_Cfg_BSWMD.arxml` | Settings and description of the wrapper |
| `relocatable.map` | For each section: the archive and the member that it came from |

The linker searches the archives of a group again and again until nothing new is resolved. So the order of the
libraries in the list does not matter.

##### Verify from the end

1. Search `libfandemo.a` in `relocatable.map`. You see lines with the archive name and a member in brackets.
2. Compare the list of members with your expectation. The six libraries of the example contribute 38 members together.
3. Look at the output section of each member. Is the fast code in the fast memory?
4. Read the version of the library at run time, if it has such a function, and store it with the test result.

[Reading the map file](../../06_Compiler-and-Linker/01_learning/10_reading_the_map_file.md) explains the columns.

##### What to check

| Check | Why | Where |
|---|---|---|
| The wrapper calls the library | The linker takes only members which define a symbol that is still missing | Members in the map file |
| Each section name has a place | The region decides speed and start value | Map file, output section |
| Header and archive have the same version | Both describe the same data | Version check at start |

#### 3. Worked Example

A supplier delivers a better fan controller as `libfandemo.a`. All names and numbers are invented.

| Member | Defines | Needs | Size |
|---|---|---|---:|
| `fd_step.o` | `FD_Step` | `FD_Interp`, `FD_GetTime` | 1,200 bytes |
| `fd_interp.o` | `FD_Interp` | – | 400 bytes |
| `fd_diag.o` | `FD_Diag` | `FD_Interp` | 900 bytes |

**First build.** The library is in the list, but the wrapper is not written yet. Nobody needs a symbol,
so 0 bytes are linked.

**Second build.** The wrapper calls `FD_Step`.

1. `FD_Step` is missing. The linker takes `fd_step.o`.
2. Now `FD_Interp` and `FD_GetTime` are missing. It takes `fd_interp.o`.
3. No archive defines `FD_GetTime`. The link stops with an unresolved symbol.

This is a function that the project must provide (step 4 of the recipe):

```c
uint32 FD_GetTime(void)          /* invented: time in microseconds */
{
    return FanDemoAd_ReadTimer();
}
```

**Third build.** The link passes. The map file shows two members with 1,200 + 400 = **1,600 bytes**. The member
`fd_diag.o` is not there, and this is correct: nobody calls `FD_Diag`.

**The unit.** The supplier wrote "time in microseconds". A function that delivers milliseconds would make each time step
too small by a factor of 1,000. A C type has no unit, so the interface document belongs into the review, not only the
header.

#### 4. Elsewhere

| Question | Prebuilt archive | Source delivery | Shared library on Linux |
|---|---|---|---|
| Compiler options | Fixed by the supplier | Chosen by the project | Must follow the binary interface of the system |
| Debugging | Function names, no source lines | Complete | With debug package |
| Missing function | Error at link time | Error at link time | Error at start or at the first call |
| Exchange without a new build | No | No | Yes |

A small ECU has no loader, so a shared library is not an option there. The choice is between
source and archive. Source is easier to integrate, an archive is easier to keep identical.

**Related**
- [Assemble, compile, archive](../../06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md) · [Three-step link](../../06_Compiler-and-Linker/01_learning/09_three_step_link.md)
- [Memory map header generation](../../05_Code-Generation/01_learning/03_memory_map_header_generation.md)
- First note of this topic: [Add an application component](01_add_an_application_component.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
