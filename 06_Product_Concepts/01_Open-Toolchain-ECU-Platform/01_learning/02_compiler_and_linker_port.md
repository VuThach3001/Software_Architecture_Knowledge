---
id: open-toolchain-ecu-platform-n-02-compiler-and-linker-port
title: Compiler and linker port
kind: recipe
packages: [NeoCel, NeoConf, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1.1, 7.1.3" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.2" }
    - { release: R19-11, document: SWS_PlatformTypes, section: "7.5, 8.2" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/prj_linker_cmd.lcf" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/locate.inv" }
    - { package: logs, path: "_neolog/neobuild/module/build/build_cmds.log" }
status: reviewed
---

# Cornell Notes

## Topic: Compiler and linker port

### Cue Column
- What must two compilers agree on before their object files may be linked?
- Why is an enum the classic trap when a prebuilt library is reused?
- Which AUTOSAR files hide the compiler, and which part do they not hide?
- What does the three-step link do that GNU tools cannot do directly?
- In which order would you port?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["1 · Data and call rules<br/>type sizes, enums, float"] --> B["2 · Compiler.h and types"]
  B --> C["3 · Section placement<br/>MemMap headers"]
  C --> D["4 · Linker script<br/>regions, load addresses, symbols"]
  D --> E["5 · Start-up code<br/>and OS port"]
  E --> F["6 · Compare with<br/>the old image"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef mcal fill:#ffd6d6,color:#512321
  class A,B svc
  class C,D,E mcal
```
*The order of a compiler port. Step 1 comes first because its mistakes link without an error and fail at run time.*

C source code moves to another compiler with few edits. The surroundings do not. A port has two parts:
an **agreement on binary rules** (the application binary interface, ABI) and a **translation of
placement**, which says where code and data go.

The ABI fixes the size and alignment of types, how arguments are passed, and which registers a function
must preserve. As long as *all* code is compiled again with *one* set of options, most ABI choices do not
matter. They matter as soon as one library arrives as object code.

| ABI point | What the public documentation says |
|---|---|
| Enum size | The Arm procedure call standard permits two variants: a full word, or the smallest type that fits. GCC can switch with `-fshort-enums`, and its manual warns that the result is not binary compatible with code built without it. The default depends on the target: small enums for bare-metal Arm, a full word for Arm Linux. |
| Packed structures | `-fpack-struct` changes the layout of every structure and breaks compatibility in the same way. |
| Floating point | Code that passes floats in FPU registers cannot be linked with code that passes them in core registers. |
| Common blocks | GCC uses `-fno-common` by default. A variable defined in two files is then a link error. |

Links to these pages are in [03_resources/links.md](../03_resources/links.md).

#### 2. In the Reference Package

The package compiles for the Arm Cortex-R52 with Green Hills. `-mcpu=cortex-r52` is a
documented GCC option. The LLVM-based Arm Toolchain for Embedded lists the architecture of this core, Armv8-R in
32-bit state.

| Item | Today | After a port to GCC or Clang |
|---|---|---|
| Command line | About 70 vendor flags, written by an abstraction tool | A new profile in that tool, or a CMake toolchain file |
| `Compiler.h` | One compiler symbol and macros (SWS_CompilerAbstraction 7.1.1, 7.1.3) | Another symbol. The pointer macros stay plain C on a 32-bit target |
| Platform types | Fixed names such as `uint16`, and `boolean` as the shortest native unsigned type (SWS_PlatformTypes 7.5, 8.2) | Same names. Check each size once with an assertion |
| 1,383 MemMap headers | 244 generated ones hold a block pragma of the vendor. The 1,072 component headers only forward to a common header | Generate the 244 with another template. The forwarding headers can stay |
| Linker files | Directives file with memory regions and sections | GNU ld script. Region by region, by hand or from the same inventory. Count the regions of the old file first: the invented skeleton of [note 07](07_minimal_skeleton.md) has 3 |
| Prebuilt libraries | Built for one compiler | Ask for another delivery, or check every ABI point |
| OS port | One port per core **and** compiler | Another port ([note 03](03_os_alternatives.md)) |

##### Section placement is the difference between GCC and Clang

AUTOSAR wants the objects *declared after* the include of a MemMap header to land in the chosen section
(SWS_MemoryMapping 7.2.2). That is a block rule. Clang has a block pragma, `#pragma clang section`, so the
header template only needs another spelling. GCC documents a `section` attribute for one object and no
section pragma. In a test, GCC 15.2.0 ignored `#pragma GCC section` and only warned about an unknown pragma, so the
objects land in the default section. With GCC you have two ways:

1. keep the modules untouched, compile with `-fdata-sections` and `-ffunction-sections`, and let the
   linker script choose by file name and symbol name;
2. put an attribute macro in front of each object, which changes the modules.

The general note [Commercial and open compilers](../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/05_commercial_vs_gcc_llvm_compilers.md)
shows one MemMap entry for all three compilers.

##### The step without a direct replacement

The build links in three steps. The middle step edits the merged object: *inside a named function*, it
redirects references from a variable to a copy of it ([Three-step link](../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/09_three_step_link.md)).
GNU `ld -r` can do the first step. `objcopy --redefine-sym` renames a symbol, but in the whole file, not in
one function. A port must therefore replace the *idea*: generate the copies in source code, as an RTE does for
implicit access. This moves work from the linker to the generator ([note 04](04_rte_alternatives.md)).

##### Contracts in the linker file

Some symbols and addresses are read by other parts, and a new script must keep them:

- the start and the end of each RAM area, for the start-up code;
- the place of the calibration data, for the A2L file;
- the entry of the application, for the hardware or the program that starts it.

The last line needs care. A processor reads its vector table by address. A **boot stage** is a program of its own that runs first
and then starts the application. Both are outside the link of the application, so its linker does not see this use.
With `--gc-sections` it may remove a table to which no kept code or data refers. A GNU script protects such a section with
`KEEP(…)`, as the linker script of the skeleton does for its vectors.

#### 3. Worked Example

**The enum trap, compiled and run.** Two files share this header. One plays the prebuilt library, the
other the application:

```c
typedef enum { MODE_OFF, MODE_RUN, MODE_LIMP } Mode_e;
typedef struct { uint8_t id; Mode_e mode; uint16_t val; } Msg_t;
```

| | Enum as a word | Smallest enum |
|---|---|---|
| Offset of `mode` | 4 (3 bytes of padding before it) | 1 |
| Offset of `val` | 8 | 2 |
| Size | 8 + 2 + 2 padding = **12** | **4** |
| Array of 100 | 1,200 bytes | 400 bytes |

The library fills `{1, MODE_LIMP, 500}`. All four combinations compiled and linked without a message on a PC
(GCC 15.2.0, x86-64, files in `02_example/minimal_skeleton/checks/`):

| Library | Application | Application reads |
|---|---|---|
| word | word | id 1, mode 2, val 500 |
| word | smallest | id 1, mode **0**, val **0** |
| smallest | word | id 1, mode **0**, val **0** |
| smallest | smallest | id 1, mode 2, val 500 |

`id` is right in every case, which makes the fault look like a logic error. On Arm, GNU ld compares an
attribute in the object files and warns about mixed enum sizes. Do not switch this warning off, and do not count
on it with another linker: lld 23.1.5 linked two Arm objects with different enum attributes without a message. A
second guard costs one line per shared structure and stops the compile:

```c
_Static_assert(sizeof(Msg_t) == 12u, "Msg_t: layout differs from the library");
```

#### 4. Elsewhere

| Choice | For | Against |
|---|---|---|
| Clang with lld | Block section pragma, GNU-style script | lld documents deviations from GNU ld, among them the load address after `AT>`. Check the map |
| GCC with GNU ld | Widest use, many examples | No block section pragma |
| Commercial compiler based on GCC or LLVM | Vendor support and a qualification kit for named targets | Licence, frozen version |

Without hardware you can still test a part of the result: QEMU has a board model with one or two Cortex-R52 cores
(`mps3-an536`), and Renode lists generic Cortex-R52 platforms. Neither is a model of your chip.

**Related**
- [01 · What is tool independent](01_what_is_tool_independent.md)
- [Memory mapping](../../../02_Software/19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md)
- [Linker and linker scripts](../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md)
- [Compiler abstraction tool](../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/04_compiler_abstraction_tool.md)
- [Startup and Shutdown](../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
