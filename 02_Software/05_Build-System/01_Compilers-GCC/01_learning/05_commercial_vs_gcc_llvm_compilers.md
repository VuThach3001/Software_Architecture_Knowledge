---
id: compilers-gcc-n-05-commercial-vs-gcc-llvm-compilers
title: Commercial vs GCC LLVM compilers
kind: concept
packages: [NeoCel, NeoOs, NeoTOOLCONF]
sources:
  spec:
    - { release: R19-11, document: SWS_CompilerAbstraction, section: "7.1.3, 7.1.4" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.1" }
  code:
    - { package: NeoCel, path: "NeoCel", symbols: [FUNC, P2VAR] }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/CompileGroups" }
status: reviewed
---

# Cornell Notes

## Topic: Commercial vs GCC LLVM compilers

### Cue Column
- What does a commercial embedded compiler offer that GCC or LLVM do not, out of the box?
- What is tool qualification, and why does it matter more than raw code quality for an ECU?
- Which files of an AUTOSAR stack are compiler-specific, and which are not?
- Why is section placement the hardest part of a compiler change in an AUTOSAR project?
- What else changes with the compiler: OS port, libraries, diagnostics?
- What would an open toolchain have to provide to replace the reference package's compiler?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph PORT["Portable: same for every compiler"]
        MOD["BSW and application module code<br/>uses FUNC(), P2VAR(), START_SEC/STOP_SEC"]
    end
    subgraph SPEC["Compiler-specific: rewritten per compiler"]
        direction LR
        CH["Compiler.h<br/>Compiler_Cfg.h"]
        MM["MemMap headers<br/>section pragmas"]
        LS["Linker script"]
        SU["Start-up code,<br/>intrinsics, inline asm"]
        OSP["OS port<br/>context switch, interrupts"]
    end
    MOD --> CH
    MOD --> MM
    MM --> LS
    classDef portable fill:#f4f4f4,stroke:#666666
    classDef specific fill:#fff0e0,stroke:#c77700
    class MOD portable
    class CH,MM,LS,SU,OSP specific
```
*AUTOSAR pushes everything compiler-specific into a few headers and files; module code only uses their macros. A compiler change rewrites the orange boxes and leaves the grey one alone.*

**What commercial compilers sell.** Green Hills, TASKING, IAR, Wind River Diab and Arm
Compiler (armclang, built on LLVM) generate code for the same instruction sets as GCC and
Clang. What they add is mostly around the compiler: support for many automotive
derivatives, linkers with powerful placement languages, debuggers and trace, run-time
libraries made for embedded use, long-term support of one frozen version, and above all
**safety certification** — a certificate or qualification kit for ISO 26262 that states
the tool may be used for safety-related software. ISO 26262-8 (clause 11, confidence in the use of software tools)
asks the user to gain confidence in every tool whose error could introduce a fault:
classify it, then qualify it if needed. With a certified compiler much of that work is
bought; with GCC or LLVM the project (or a third-party kit) must provide it.

**What open compilers offer.** No licence cost and no licence server, the same compiler on
every developer PC and CI runner, the full source, fast support for new language
standards, excellent diagnostics and sanitisers (on the host), and a huge user base.
Several vendors ship qualified builds of LLVM- or GCC-based compilers for automotive
targets (to verify which ones are current).

**Where it hurts to switch.** AUTOSAR anticipated compiler changes: `Compiler.h` holds the
compiler-specific keywords, `Compiler_Cfg.h` the memory-class settings per module
(SWS_CompilerAbstraction 7.1.3, 7.1.4), and the MemMap headers hold the section pragmas
(SWS_MemoryMapping 7.1). Module code is untouched. The hard part is that compilers do not
share a section mechanism: some have a *block* pragma that applies to all following
definitions — which fits AUTOSAR's START/STOP bracketing — while GCC on Arm only has a
per-object attribute.

#### 2. In the Reference Package
The reference package compiles with Green Hills for Arm (a 2023 release), selected twice —
once per compile-group selector — and pinned in the project's tool file (see
[Project tool pinning](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md)).
Three things tie it to that compiler: the vendor's flags in the generated command (see
[note 02](02_compiler_flags_that_matter.md)), the Green Hills linker file
([note 03](03_linker_and_linker_scripts.md)), and the OS target port, which exists per core
type *and* compiler. Two things loosen the tie: the build never calls the compiler directly
but through a compiler-abstraction tool with generic options, and GNU tools are already in
use — a GNU `objcopy` rebuilds the hex for comparison. `-Dasm=__asm__` together with the
vendor's GNU-asm option suggests inline assembly is written in GNU style (to verify).
Details: [Compiler and Linker](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/README.md).

#### 3. Worked Example
**One MemMap entry, three compilers** (self-written, for a cleared 32-bit variable of a
module `Nvm`):

```c
#if defined(NVM_START_SEC_VAR_CLEARED_32)
  #undef  NVM_START_SEC_VAR_CLEARED_32
  #if defined(__ghs__)          /* block pragma: applies until reset */
    #pragma ghs section bss = ".bss.nvm_cleared_32"
  #elif defined(__clang__)      /* block pragma as well */
    #pragma clang section bss = ".bss.nvm_cleared_32"
  #else                         /* GCC on Arm: no block pragma */
    #define NVM_VAR_CLEARED_32 __attribute__((section(".bss.nvm_cleared_32")))
  #endif
#elif defined(NVM_STOP_SEC_VAR_CLEARED_32)
  #undef  NVM_STOP_SEC_VAR_CLEARED_32
  /* GHS / Clang: reset to the default section here */
#endif
```

With Green Hills and Clang, every variable between START and STOP lands in the section
without touching the module. With GCC the module would have to tag each object with the
attribute — or the project keeps the module untouched, compiles with `-fdata-sections`,
and lets the linker script pick objects by file and section name. That choice, multiplied
by thousands of MemMap pairs, is the real cost of a compiler change (pragma spellings to
verify against each compiler's manual).

#### 4. Elsewhere
| | Green Hills (MULTI) | Arm Compiler 6 | TASKING | IAR | GCC (`arm-none-eabi`) | LLVM / Clang |
|---|---|---|---|---|---|---|
| Base | Own | LLVM | Own | Own | GNU | LLVM |
| Safety certificate | Yes (to verify scope) | Functional-safety edition | Yes (to verify scope) | Functional-safety editions | No (user or third-party qualification) | No (vendor builds exist) |
| Section placement in source | Block pragma | Attributes, `#pragma clang section` | Pragmas (to verify) | `#pragma location`, segments | Attribute per object | `#pragma clang section`, attributes |
| Linker language | Directives file | Scatter file | LSL | `.icf` | GNU ld script | GNU ld script (lld) |
| Cost | Licence | Licence | Licence | Licence | Free | Free |

For an open AUTOSAR-style platform the practical path is Clang with lld: block section
pragmas keep MemMap headers simple, the GNU-style linker script is shared with GCC, and
the same compiler can build for the target, the host and a virtual ECU. See
[Open-Toolchain ECU Platform](../../../../06_Product_Concepts/01_Open-Toolchain-ECU-Platform/README.md).

**Related**
- [Compiler flags that matter](02_compiler_flags_that_matter.md) · [Linker and linker scripts](03_linker_and_linker_scripts.md) · [The compile pipeline](01_compile_pipeline_preprocess_to_object.md)
- Specific: [Compiler and Linker](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/README.md) · [Project tool pinning](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
