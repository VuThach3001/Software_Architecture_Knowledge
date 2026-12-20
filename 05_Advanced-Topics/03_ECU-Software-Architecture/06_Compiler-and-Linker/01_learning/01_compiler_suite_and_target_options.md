---
id: ecu-compiler-and-linker-n-01-compiler-suite-and-target-options
title: Compiler suite and target options
kind: tool
packages: [NeoTOOLCONF, NeoOs, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1, 7.1.1" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/opt/_prj_c_compilegroup.opt" }
    - { package: logs, path: "_neolog/neobuild/module/build/build_cmds.log" }
    - { package: logs, path: "_neolog/neobuild/tool_vers.log" }
    - { package: NeoOs, path: "NeoOs/Os" }
status: reviewed
---

# Cornell Notes

## Topic: Compiler suite and target options

### Cue Column
- Which compiler suite builds the reference package, and which of its programs does the build actually call?
- What is the difference between the *compiler driver* and the tools behind it?
- Which four options tell the compiler what the target core is?
- What does `-fsingle` say about the floating-point unit, and why does it matter for `double`?
- Which tools in the build are *not* Green Hills, and what are they used for?
- Why does the OS kernel not go through the same compile command as everything else?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    SRC["C or assembly source"] --> DRV["Compiler driver"]
    DRV --> CC["Compiler proper"]
    DRV --> AS["Assembler"]
    DRV --> LD["Linker"]
    CC --> AS
    AS --> OBJ["Object file"]
    OBJ --> AR["Archiver"]
    AR --> LD
    LD --> ELF["ELF + map"]
    ELF --> CONV["Hex converter"]
```
*A compiler suite is a family of programs behind one driver: the driver decides which of them to run and with which options.*

A "compiler" for an ECU is really a **suite**: a driver program, the compiler proper, an
assembler, a linker, an archiver and converters for the output formats. The build talks
mostly to the driver, which runs the right back-end programs in order — the general
pipeline is in [Compilers / GCC, note 01](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md).
Two kinds of option decide how code is generated for a given chip: the **target options**
(instruction set, core type, floating-point unit, calling convention) and everything else
(language, optimisation, sections, diagnostics). AUTOSAR asks for one compiler abstraction
per compiler and platform (SWS_CompilerAbstraction 7.1, SWS_COMPILER_00003) and lists
example compiler symbols per platform (7.1.1) — a hint that a BSW stack is always built for
a *pair* of compiler and target. The methodology's last integration step, "Build Executable",
consumes object code and produces the executable and its map (TR_Methodology 2.7.8).

#### 2. In the Reference Package

```mermaid
flowchart TB
    subgraph GHS["Green Hills suite for Arm, 2023.1 line"]
        direction LR
        CCARM["ccarm<br/>driver"] --> COMP["compiler"]
        CCARM --> ELXR["elxr<br/>linker"]
        AX["ax<br/>archiver"]
        GVARED["gvared<br/>reference editor"]
        GSREC["gsrec<br/>hex converter"]
    end
    NEOCOMPABS["Compiler-abstraction tool"] --> CCARM
    NEOCOMPABS --> AX
    NEOCOMPABS --> GVARED
    NEOCOMPABS --> GSREC
    NEOCOMPABS --> OBJC["GNU objcopy<br/>(MinGW GCC 10.4)"]
    RTAOS["RTA-OS build<br/>(corepost)"] --> LIB[("RTAOS.a")]
```
*Who calls which program: almost everything goes through the compiler-abstraction tool; only the OS kernel library is built by the OS tooling itself.*

##### The suite and its programs
The compiler is Green Hills for Arm, a 2023.1 release (the map file's header names patch
level 2023.1.4), installed as a pinned tool folder `c:/toolbase/greenhills_arm/<version>`
(pinning: [Project tool pinning](../../02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md)).
`_neolog/neobuild/module/build/build_cmds.log` shows which of its programs the build calls:

| Program | Role in the build | Seen in |
|---|---|---|
| `ccarm` | Driver: compiles 6,574 C files and assembles one `.s` file, updates archives, preprocesses the two linker inventories, runs both links | compile, libgen, link |
| `ax` | Archiver: deletes eight objects from the OS archive | libgen |
| `elxr` | Linker, started by `ccarm`; its messages appear as `[elxr]` | link |
| `gvared` | Rewrites variable references inside the relocatable ELF | link, middle step |
| `gsrec` | Turns the ELF into an Intel HEX file | hexgen |

Two tools from outside the suite complete the chain: a GNU `objcopy` from a MinGW GCC 10.4
package writes a second hex file from the same ELF, and the hex-modification tool compares
the two ("Two files are same" in `hexcomparereport.log`). Using an independent tool to
re-derive an output is a cheap check that the vendor's converter did not drop anything.

##### Target options
The target is the `<Device>` microcontroller with six Arm Cortex-R52 cores arranged in three
clusters of two (the linker file defines peripheral symbols for `CLUSTER_0` … `CLUSTER_2`,
`CORE_0` and `CORE_1`). The compile options file names the target with one generic key,
`--cpu_type`, whose value encodes the device type and its core variant. The command written
for the compiler expands it into four target options:

| Option | Meaning |
|---|---|
| `-cpu=cortexr52` | Generate code and schedule instructions for the Cortex-R52 core |
| `-thumb` | Use the Thumb instruction set (16/32-bit mixed encoding, denser than A32) |
| `-thumb_lib` | Link the Thumb variants of the compiler's run-time libraries (implies `-thumb`) |
| `-fsingle` | Hardware floating point for single precision, software routines for double precision |
| `-DCORE_R52` | A macro the sources can test, not a code-generation option |

With `-fsingle` (meaning as in the Green Hills build manual for Arm, floating-point options),
`double` arithmetic always becomes a software call, so a stray `double` constant in `float`
code is expensive; whether the device's FPU could do double precision in hardware is not
visible in the package (to verify). The relocatable link's options file also sets
`--spfp_math_lib_enable yes`. The abstraction tool's user guide says this adds
`-lspfpmath` only for a few older compiler suites of other device families; the link command
of this build contains no such switch, so here the key has no effect.

##### Two compile paths
- **Everything except the OS kernel**: generated and hand-written C from all packages,
  compiled by `ccarm` through the compiler-abstraction tool in three compile groups
  ([note 03](03_compile_groups_and_flag_authorisation.md)).
- **The OS kernel**: in the `corepost` stage the RTA-OS generator writes 109 C files to
  `_neogen/neobuild/filegroup/src_files/corepost` and builds them itself into
  `_neogen/neobuild/module/corepost/libs/RTAOS.a` (1.6 MB, with a signature file next to it). The
  build only takes that archive and trims it ([note 05](05_assemble_compile_archive.md)).
  Which options the OS build uses is not visible in the compile logs (to verify in the OS
  build's own log).

##### One compiler, chosen by a selector
`tool_vers.log` lists the same compiler twice, once per compile-group selector of the
project's tool file; every compile and link call of this build goes to the selector for
group 1. The abstraction tool receives it as a "compiler home" argument, not as a path,
so the options files never contain a compiler path.

#### 3. Worked Example
**What does `-fsingle` do to this line?** `y = x * 0.5;` with `float x, y`.

```c
float scale_half(float x)
{
    return x * 0.5;     /* 0.5 is a double constant */
}
```

In C, `0.5` is a `double`, so `x` is promoted, multiplied in double precision and
converted back. With a single-precision FPU this becomes two conversions and a call to a
software double-multiply — dozens of cycles instead of one `VMUL.F32`. Writing `0.5f` keeps
the whole expression in `float`. A good compiler may fold the constant and narrow the
operation itself when the result is provably identical, but the reference package does
not rely on that: its flag set warns about implicit `int` and shadowing, not about
promotion, so the habit of `f` suffixes is the real protection (to verify whether the
coding rules require it).

#### 4. Elsewhere
| | Reference package | GCC for Arm | LLVM/Clang |
|---|---|---|---|
| Driver | `ccarm` | `arm-none-eabi-gcc` | `clang --target=arm-none-eabi` |
| Core | `-cpu=cortexr52` | `-mcpu=cortex-r52` | `-mcpu=cortex-r52` |
| Instruction set | `-thumb` | `-mthumb` | `-mthumb` |
| FPU | `-fsingle` | `-mfpu=… -mfloat-abi=hard` | same as GCC |
| Linker | `elxr` | `ld` / `gold` | `lld` |
| Archiver | `ax` | `ar` | `llvm-ar` |
| Hex | `gsrec` | `objcopy -O ihex` | `llvm-objcopy` |

What a change of suite would cost is discussed in
[Commercial vs GCC/LLVM compilers](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/05_commercial_vs_gcc_llvm_compilers.md).

**Related**
- [Compiler flags explained](02_compiler_flags_explained.md) · [Compiler abstraction tool](04_compiler_abstraction_tool.md) · [Assemble, compile, archive](05_assemble_compile_archive.md)
- [Project tool pinning](../../02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md) · [Target port layer](../../09_OS-and-Scheduling/01_learning/06_target_port_layer.md)
- General: [Compilers / GCC](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
