---
id: ecu-workspace-and-build-pipeline-n-07-project-tool-pinning
title: Project tool pinning
kind: tool
packages: [root_files, logs, NeoTOOLCONF, NeoOs]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2.3" }
  code:
    - { package: root_files, path: "proj_properties.txt" }
    - { package: root_files, path: "tool_details.json" }
    - { package: logs, path: "_neolog/neobuild/tool_vers.log" }
    - { package: logs, path: "_neolog/neobuild/build_status.log" }
status: reviewed
---

# Cornell Notes

## Topic: Project tool pinning

### Cue Column
- Which file decides which compiler version builds the reference package?
- What is the difference between the build tool's *baseline* and a project's *custom* pin?
- What happens when a pinned version differs from the baseline — error, warning or nothing?
- Where can you see, after a build, which folder each tool was really taken from?
- How many tools does one build use, and how many tool versions had to be present on the machine?
- Why does pinning matter more for an ECU than for a desktop program?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    PIN["Pin file in the project<br/>tool → version"] --> RES["Resolver<br/>tool + version → folder"]
    BASE["Baseline of the build tool<br/>default versions"] --> RES
    RES --> CHK{"Pinned = baseline?"}
    CHK -->|"no"| W["Warn, record the deviation"]
    CHK -->|"yes"| OK["Use silently"]
    W --> USE["Build uses exactly<br/>these folders"]
    OK --> USE
    USE --> REC["Record of used versions<br/>next to the deliverables"]
```
*Tool pinning: the project names versions, a resolver turns them into folders, deviations from the default are reported, and the versions actually used are written down.*

The same sources compiled by two compiler releases are not the same software: code
generation, optimisation and even warnings change between versions, and so do the
outputs of generators, A2L tools and hex tools. For a production ECU every released image
must be traceable to the exact tools that produced it — that is part of tool
qualification in functional-safety processes. The usual answer is **pinning**: the project
states a version for every tool, the build resolves each to an installed folder, and the
build records what it really used. AUTOSAR's build action manifest has a place for this:
every build action can name the *build action environment* it requires, with free-form
properties meant to support installing and testing that environment
(TPS_GenericStructureTemplate 10.2.3). The compiler side of the story —
why a compiler version change can change the image — is in
[Compilers / GCC, note 05](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/05_commercial_vs_gcc_llvm_compilers.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant CI as CI job
    participant TB as Local tool folder
    participant B as Build tool
    participant A as Build actions
    CI->>TB: every tool + version in the pin files present?
    TB-->>CI: 508 checks, all available (tool_details.json)
    CI->>B: start phase 2
    B->>B: pre-processing: compare pins with baseline
    Note right of B: 4 deviations reported as warnings
    B->>A: configure.configure: version check
    A-->>B: versions match
    B->>A: run actions with resolved tool folders
    B-->>CI: tool_vers.log, build_status.log
```
*Who checks the tool versions, and when: before the build (presence), at its start (baseline), and in the logs afterwards (what was used).*

##### The pin file
The workspace root holds a short tools `.ini` file (`<Family>_tools.ini`, 25 lines of
`KEY=VALUE`, two of them commented out). In own words, it says:

| Key (pattern) | Meaning |
|---------------|---------|
| `PRJ_BUILD_NAME`, `PRJ_BUILD_VERSION` | Which build tool, which version — the tool that runs phase 2 |
| `PRJ_WORKBENCH_NAME`, `…_VERSION` | The Eclipse-based workbench used for configuration |
| `PRJ_BSWTOOLSET_NAME`, `…_VERSION` | The BSW tool set |
| `CUSTOM_TOOL` (several lines) | Project-specific pins `<tool>/<version>` that override the build tool's defaults: here the Green Hills compiler for Arm, the hex-modification tool, the A2L extension tool and the A2L merger |
| `#CUSTOM_TOOL` | Commented-out pins — an older RTE-generator version and another compiler build — kept as history |
| `PRJ_TOOL_BSW`, `PRJ_TOOL_SEL` | Selectors: which OS target port and OS compiler, which compiler for compile groups 1 and 2 |
| `PRJ_EHOOKS_PREP_…` | Versions of the bypass-hook preparation tools |
| `PRJ_SILVER_VERSION`, `PRJ_TOOLCHAIN_DEF` | Simulation: the virtual-ECU tool version and a `.neobam` that defines its tool chain |
| `PRJ_CFG_NAME`, `PRJ_CONTAINER` | The build configuration file and the workspace container |

`proj_properties.txt` repeats the same settings with numbered keys (`CUSTOM_TOOL_1` …
`_4`) plus the project type and the path of a log, apparently as a machine-readable copy
for other tools (to verify).

##### Baseline versus custom pins
The build tool comes with a **baseline**: one tested version of each tool it calls. A
`CUSTOM_TOOL` line overrides it. During pre-processing, `build.log` compares both and in
this run reports four deviations — the compiler build, the hex-modification tool (pinned
newer than the baseline) and the two A2L tools (pinned older). Each warning states that
the deviation does **not** switch the build into a "non-productive" mode, so deviations
are allowed but visible. Then `configure.configure` runs a version check of the build
itself ("versions match").

##### What was really used
`_neolog/neobuild/tool_vers.log` lists about 70 tools, each with the folder it was taken from,
`c:\toolbase\<tool>\<version>`: the build tool and 13 plug-ins of the same version, about
25 Eclipse platform components, about 20 generators and converters (RTE configuration,
address calculation, A2L generation, signature tools, the RTE generator RTA-RTE 12.2),
the compiler (twice, once per selector, same build), Java 11 and Perl 5.14, the BSW tool
set, and the OS tools (RTA-OS 12.3 with a target port for the `<Device>` Cortex-R52 cores
and Green Hills). `build_status.log` repeats the compiler path next to the build result.

Before the build, the CI job checked the whole tool set: `tool_details.json` has 508
records — 238 distinct tool-and-version pairs of 222 tools — and every one says
"already available". Some tools appear in two versions, probably because phase 1
(workbench) and phase 2 (build tool) bring different dependencies (to verify).

> [!WARNING]
> A deviation from the baseline is only a warning. If a build suddenly behaves
> differently, compare `tool_vers.log` of the good and the bad build *before* reading any
> source diff.

#### 3. Worked Example
**Moving the A2L merger to the baseline version.**

1. In the tools `.ini`, change the merger's `CUSTOM_TOOL` line to the baseline version —
   or remove it, so the baseline applies (to verify that removal falls back to the baseline).
2. Let CI provision the tool: the version must exist in the local tool folder, which
   `tool_details.json` will show as available.
3. Build. The pre-processing warning for the merger disappears; three remain.
4. Check `_neolog/neobuild/tool_vers.log`: the merger's folder now ends in the new version.
5. Compare the new A2L in `_bin/neobuild` with the previous one. Only the merger changed, so
   any difference in the A2L is the tool's doing — review it before release.

One change, one tool, one comparison: that is the point of pinning.

#### 4. Elsewhere
| Mechanism | Pins | Records |
|-----------|------|---------|
| Reference package | Tools `.ini` + build-tool baseline | `tool_vers.log`, `tool_details.json` |
| Docker image by digest | The whole tool set as one image | Image digest in the CI log |
| `rust-toolchain.toml`, `.tool-versions` (asdf) | Compiler or tool versions per project | Lock files |
| Nix flakes | Every tool and library, by hash | `flake.lock` |
| CMake toolchain file | Compiler paths and flags | `CMakeCache.txt` |

An open ECU platform would most likely combine a container image (all tools, by digest)
with a toolchain file (which compiler and flags) — the same split as the reference
package's pin file and selectors. See
[Open-Toolchain ECU Platform](../../../../06_Product_Concepts/01_Open-Toolchain-ECU-Platform/README.md).

**Related**
- [Component list and versions](06_component_list_and_versions.md) · [Build logs and failure triage](05_build_logs_and_failure_triage.md) · [Workspace folders](02_workspace_folders.md)
- [Tool Inventory](../../16_Tool-Inventory/README.md) · [Simulation and CI](../../17_Simulation-and-CI/README.md)
- General: [Commercial vs GCC/LLVM compilers](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/05_commercial_vs_gcc_llvm_compilers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
