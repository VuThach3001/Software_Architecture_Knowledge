---
id: ecu-post-build-n-07-hooks-preparation
title: Hooks preparation
kind: flow
packages: [NeoCalSup, Rte, NeoOs, NeoTOOLCONF, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.9, 4.9.5" }
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.31" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/ehooks" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/ehooks_preperations.ini" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/swbuild_config.xml" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: logs, path: "_neolog/neobuild/module/ehooks" }
status: reviewed
---

# Cornell Notes

## Topic: Hooks preparation

### Cue Column
- What is a bypass, and how do internal, external and service-based bypass differ?
- Why can hooks be added to a *finished* binary, and what must the build prepare for that?
- Which inputs does `exectarget.ehooks` read, and what does it write?
- How many A2L variables and ECU processes are available for hooking, and why not all?
- What is the difference between `_no_ehooks.a2l` and the final A2L?
- Why is this the slowest post-link action?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant In as input (sensor, bus)
    participant F as original function
    participant H as hook
    participant P as prototype (in ECU or on a bypass unit)
    participant Out as consumer
    In->>F: inputs
    F->>H: writes its result
    H->>P: hand inputs to the prototype
    P-->>H: new result
    H->>Out: replaced value (if the hook is enabled)
    Note over H: hook off: original value passes unchanged
```
*A bypass replaces chosen outputs of the original software with values from a prototype algorithm, at run time, without removing the original function.*

**Rapid prototyping** tests a new control algorithm on a real vehicle before it is
written into the series code. With **bypass**, the series ECU stays in the loop and only
the algorithm under test runs elsewhere: on an external rapid-prototyping unit
(**external bypass**) or inside the same ECU (**internal bypass**). The run-time
mechanism is always the same: at a defined point, a value written by the original
software is replaced by the prototype's value (SWS_RTE 4.9). AUTOSAR adds
**service-based** prototyping, where the ECU offers bypass as a service with
standardised hooks (SWS_RTE 4.9.5), and lists "Refine Rapid Prototyping Scenario" as an
ECU integration task (TR_Methodology 3.6.1.31).

Hooks can be placed in the source and compiled in, or added to a **finished binary**: a
hook tool finds every write to a variable in the machine code and redirects it, and
needs free RAM and flash for its own code and data. The second way only works if the
build **prepares** the software: it must state which variables and processes may be
hooked, where free memory is, what the OS schedule looks like and which addresses must be
patched afterwards. That preparation is this step.

#### 2. In the Reference Package

```mermaid
flowchart LR
    subgraph IN["13 inputs"]
        A["_no_ehooks.a2l"]
        H["final hex, ELF"]
        O["OS scheduling export,<br/>measurement copies,<br/>core configuration export"]
        R["Rte.c, RTE objects,<br/>RTE MC support data"]
        X["final ADX, bypass reports"]
    end
    IN --> P["exectarget.ehooks<br/>5 min 46 s"]
    CFG["ehooks_preperations.ini<br/>NeoTOOLCONF/NeoMake"] --> P
    P --> D["ELF and DWARF dumps<br/>292 MB"]
    P --> T["hook tool project<br/>tier1_project.xml, headers,<br/>post-build patch scripts"]
    P --> F[("_bin/neobuild/&lt;project&gt;.a2l<br/>+ ECU-internals block for the hook tools")]
```
*The step reads almost every artefact the build produced, writes a project for the hook tool, and turns the A2L without hooks into the final A2L.*

##### Switches and configuration
`NeoTOOLCONF/NeoMake/swbuild_config.xml` enables the step (`ENABLE_EHOOKS_PROCESSING`),
asks for a final A2L with hook information (`ENABLE_FINAL_EHOOKS_A2L`), selects the
service-based bypass flavour (`EHOOKS_BYPASS_MODE`) and uses the normal, not the cleaned,
hex (`ENABLE_CLEANED_HEX_FOR_EHOOKS = n`). The project's rules are in
`NeoTOOLCONF/NeoMake/ehooks_preperations.ini` (215 lines): about 30 memory-protection
ranges, 29 additional memory sections for hook code and data, 24 process settings,
9 patch addresses and a few single settings. The hook tool is ETAS **EHOOKS**; a
preparation front end of the build runs first, then the vendor's preparation tool.

##### What happens, in order
1. **Validate inputs.** The A2L without hooks, the final hex, the ELF, the OS scheduling
   export of the scheduling extension (`neo_OsArSchedExtn_OsOverallConf.xml`), the
   measurement-copy information, the merged core configuration export, the bypass
   reports, `Rte.c`, the RTE object list, the RTE MC support data and the final ADX. One
   RTE hooks file is missing, so support for the AUTOSAR part is reported as incomplete.
2. **Dump the ELF** and parse it; read A2L variables, OS processes and rasters,
   measurement copies, diagnostic information.
3. **Dump DWARF** (`_neolog/neobuild/module/ehooks/elf_dwarf.dat`, 292 MB) and generate function
   pointer prototypes for bypass functions into `Tier1ExternalBypass.h` and
   `Tier1PlatformSupport.h`.
4. **Check bypass paths.** Hook-based XCP bypass is not configured (its hook table symbol
   is missing from the ELF); the RAM for hooks is taken from the calibration RAM.
5. **Write patch scripts**: Ruby files for patching the hex after a hook build
   (`tier1_postbuild*.rb`) and for memory protection (`memory_protection*.rb`).
6. **Create memory sections** for hook code and data; several user-defined free sections
   are not found in the ELF or have start above end and are skipped with warnings.
7. **Write the hook tool project** `tier1_project.xml` (24 MB) and call the vendor tool,
   which writes the final A2L with an extra block that only the hook tools read.

##### Result
| Item | Value |
|---|---|
| A2L variables available for hooking | 78,942 of 78,944 |
| ECU processes available for hooking | 31,584 of 46,504 |
| Bytes patched after a hook build | 8 |
| Supported bypass kinds | internal; external over the ETK; service-based bypass |
| Final A2L vs. A2L without hooks | 95.0 MB vs. 91.8 MB, same object counts, one more `IF_DATA` (ECU internals) |
| Hex written by the step | `_neogen/neobuild/module/ehooks/<project>_neoout.hex`, byte-for-byte the same content as the final hex |

The logs name the limits: processes of size 0 are removed, a process whose task cycle
is not a whole number of milliseconds is ignored, many processes are not patchable and
cannot be dispatch points, functions with more than ten arguments get no on-target
bypass, and functions that are not void-void get no "post dispatch".

> [!NOTE]
> The final deliverable A2L is the *hooks-prepared* one; `_no_ehooks.a2l` stays in
> `_bin/neobuild` for tools that cannot handle that block. Without the hook tool,
> both describe the same software.

#### 3. Worked Example
**Why 5 min 46 s?** The post-link actions run from 14:58:01 to 15:07:49, 588 seconds.
The hooks preparation alone takes 346 s, **59 %**. It is the only post-link step that
dumps and parses the whole debug information (a 292 MB text dump) and cross-references
it with the A2L, the OS schedule and the RTE. Switching the step off in a build that
needs no bypass saves almost six minutes.

**Hookable share.** 31,584 / 46,504 = 67.9 % of the ECU processes and
78,942 / 78,944 = 99.997 % of the variables. A variable is almost always hookable because
the tool only needs its writes; a process needs a clean call interface.

#### 4. Elsewhere

| Approach | How the hook gets in | Build preparation |
|---|---|---|
| Source hooks (RTE wrapper or CDD) | compiled in (SWS_RTE 4.9.2 component wrapper) | none after the link, but a rebuild per change |
| AUTOSAR service-based bypass | standard hook points in the software | RTE and BSW configuration |
| ETAS EHOOKS (reference package) | binary patched by the hook tool | this step: A2L, free memory, patch info |
| dSPACE ECU Interface Manager | binary patched (to verify) | similar preparation via its own interface files (to verify) |
| XCP stimulation | XCP STIM writes values in raster events | XCP configuration only, no code hooks |

**Related**
- [A2L extension](04_a2l_extension.md) (input A2L) · [Hex merge and checksums](06_hex_merge_and_checksums.md) (input hex) · [Final deliverables](09_final_deliverables.md)
- [Calibration and Measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md) (bypass packages) · [OS and Scheduling](../../09_OS-and-Scheduling/README.md)
- General: [XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md) · [AUTOSAR measurement and calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
