---
id: ecu-workspace-and-build-pipeline-n-05-build-logs-and-failure-triage
title: Build logs and failure triage
kind: recipe
packages: [root_files, logs, build_framework_state, Rte]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.7, 2.7.8" }
  code:
    - { package: root_files, path: "build.log" }
    - { package: logs, path: "_neolog/neobuild/build_status.log" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
    - { package: logs, path: "_neolog/neobuild/module/build/CompilerSuite.ulf" }
    - { package: logs, path: "_neolog/neobuild/filegroup/compiler/src_files" }
    - { package: logs, path: "_neolog/problems_bak.log" }
status: reviewed
---

# Cornell Notes

## Topic: Build logs and failure triage

### Cue Column
- Which two lines tell you in seconds whether the build succeeded?
- How is `build.log` laid out, from its first line to its last?
- Why can a validation log contain 1,843 entries marked ERROR while the build succeeds?
- Where is the log of one single compiled file, and where is its exact command line?
- Which four compiler warnings make up most of the 33,000 warning lines of a clean build, and why are they repeated so often?
- Why fix the *first* failure rather than the most frequent message?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    S{"Did the build<br/>succeed?"} -->|"no"| A["Find the first failed action"]
    S -->|"yes, but output wrong"| V["Compare inputs and versions<br/>with the last good build"]
    A --> B["Read that action's block<br/>and its own logs"]
    B --> C{"Error from a<br/>generator or a tool?"}
    C -->|"generator"| G["Check the configuration<br/>it read"]
    C -->|"compiler, linker"| T["Reproduce one file<br/>with its exact command"]
    G --> F["Fix, rebuild from that stage"]
    T --> F
    V --> F
```
*Triage narrows down in a fixed order: overall status → first failed action → its own logs → one reproducible command.*

A long build produces far more messages than anyone can read, so triage is a search
strategy, not a reading exercise. Three rules carry it. **Status first:** every build
tool writes a final status somewhere; read that before anything else. **First failure,
not loudest message:** later errors are often consequences of the first one, and
warnings that occur thousands of times in a successful build are background, not cause.
**Reproduce small:** once the failing step is known, rerun only that step — one
generator, one compile command — with its exact inputs. In AUTOSAR terms a failure is
either in generation (a generator rejects the configuration values it reads,
TR_Methodology 2.7.7) or in building the executable (2.7.8); the two need different
evidence. Compiler and linker diagnostics are described in general in
[Compilers / GCC, note 02](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md).

#### 2. In the Reference Package

```mermaid
flowchart LR
    ST["_neolog/neobuild/build_status.log<br/>BUILD and WRITEBACK status"] --> SUM["build.log, last 60 lines<br/>one line per action: Success?"]
    SUM --> BLK["build.log<br/>'Execute action: name' block"]
    BLK --> MOD["_neolog/neobuild/module/stage/<br/>tool logs and .ulf"]
    MOD --> ONE["_neolog/neobuild/filegroup/compiler/src_files/<br/>file.c.log + build_cmds.log"]
```
*Where to look, from the widest to the narrowest log of phase 2.*

##### The logs of one run
| Log | What it holds | Size in one full build |
|-----|---------------|------------------------|
| `build.log` (root) | Everything phase 2 printed: configuration, full clean, pre-processing, one block per action, post-processing, summary | 571,818 lines, 49 MB |
| `_neolog/neobuild/build_status.log` | Build status, write-back status, compiler type and path | 7 lines |
| `_neolog/neobuild/performanceLog.txt` | Start time and duration per action (note 04) | 47 lines |
| `_neolog/neobuild/tool_vers.log` | Every tool and the folder of the version actually used (note 07) | 80 lines |
| `_neolog/neobuild/<build tool>_status.ulf` | Messages of the build tool itself, XML | 2 warnings |
| `_neolog/neobuild/module/<stage>/` | Per-stage tool logs, e.g. `asap2/` with the A2L merger and address calculator, `build/` with `CompilerSuite.ulf`, `build_cmds.log`, `createhex.log` | — |
| `_neolog/neobuild/filegroup/compiler/src_files/<file>.c.log` | One log per compiled unit | 6,575 files |
| `_neolog/problems_bak.log` / `.ulf` | Phase-1 project validation: time, severity, tool, code, message | 1,843 ERROR, 7,667 WARN |
| `_neolog/bsw/ConfProcessLog.txt` | Phase-1 core generators, per module and phase | 109,746 lines |

`.ulf` files are XML logs with one `LOG-ENTRY` per message and a `CATEGORY` (INFO, WARN,
ERROR, SYSTEM, DEBUG); they can be filtered by category without parsing free text.

##### Reading `build.log` from the bottom
The file ends with a **summary**: one line per action with its result, then the total
time. In the run studied here all 47 lines say `Success` and the status file says
`PROJECT_BUILD_STATUS=SUCCESS`. On a failure the first action that is not `Success` is
where to start (the exact wording of a failed line is to verify, no failed run was
available). Its block is found by searching for `Execute action: <name>`.

The top of the file is worth one look too: the **pre-processing** checks every pinned
tool version against the build tool's baseline and every mandatory configuration
parameter. In this run it warns that four tools differ from the baseline — a non-blocking
warning, but the first place to look when a build that used to work changes behaviour.

##### What a clean build already prints
Knowing the background noise is half of triage.

- **Compiler:** `build.log` has 33,254 warning lines, 29,904 of them in the compile
  action, and no compile errors. Four kinds make up three quarters of all warning lines:
  a typedef declared twice with the same type (10,598), a file not ending with a
  newline (7,527), an incompatible macro redefinition (5,118) and a nested comment
  (2,630); a few of the newline and macro warnings come from preprocessing the linker
  inventories. They come from shared project and generated headers and are repeated for
  every unit that includes them — the `In file included from` lines show the chain.
- **RTE generator:** about 40,000 lines with message codes `Wnnnnnn` / `Innnnnn`; one
  warning code alone (an RTE event not mapped to a task) accounts for 32,839 of them;
  all but about 170 point at a generated description in `_neoout`.
- **Linker:** cross-unit type checks (a function declared `void` in one unit and called as
  `int` in another). The reference-adaptation step (`gvared`) adds about 3,300 warning
  lines: mostly a listed variable with no reference in the listed function, and about
  110 listed functions or objects that are not in the relocatable ELF.
- **Compiler-abstraction tool:** warnings for flags that are not in the project's list of
  authorised flags (see the compiler topic, note 02).
- **Phase 1:** 1,843 ERROR entries in `problems_bak.log` (mostly validation codes of the
  configuration tool) — and still the build ran. Severity inside a tool's report is the
  tool's opinion; whether the build stops is decided by the action's result.

> [!TIP]
> Before blaming a warning, count it in the last *good* build. A message that is in both
> is almost never the cause.

#### 3. Worked Example
A self-made scenario (not from the run studied here): a developer adds a variable to a
module and brackets it with a MemMap section name that the module's MemMap header does
not know.

1. `build_status.log` shows a failed build status (to verify the value).
2. The summary of `build.log` shows the first non-`Success` line at
   `build.compile.compile`; all actions before it succeeded.
3. In its block, the line `# Compiling source file [<Package>/<Module>/x.c] (n/6551)` is
   followed by the error. The progress counter tells how far the compile got.
4. `_neolog/neobuild/filegroup/compiler/src_files/x.c.log` has the full diagnostic: a typical
   MemMap header ends with an `#error` for an unknown section name — all 269 headers in
   `_neogen/neobuild/filegroup/includes/armemmap` do; in `NvM_MemMap.h` it reports a wrong pragma command — so
   the message names the module's header in that folder.
5. `_neolog/neobuild/module/build/build_cmds.log` has the exact command line; the special target
   `build.c_to_temps` keeps the preprocessed file, which shows which section macro reached
   the header.
6. Fix the section name (or the MemMap configuration in phase 1), rebuild.

#### 4. Elsewhere
| Need | Reference package | Open toolchain |
|------|------------------|----------------|
| Overall status | `build_status.log`, summary of `build.log` | Exit code of `ninja`/`make`, CI job status |
| One action's output | Block in `build.log`, `_neolog/neobuild/module/<stage>` | Ninja prints the failed edge with its command |
| One file's command | `build_cmds.log` | `compile_commands.json` (CMake `CMAKE_EXPORT_COMPILE_COMMANDS`) |
| Machine-readable messages | `.ulf` (XML) | SARIF output of recent GCC and Clang (option names differ by version, to verify) |
| Noise budget | — | Treat new warnings as errors only for new code (`-Werror` per target) |

**Related**
- [Build stages in order](04_build_stages_in_order.md) · [Workspace folders](02_workspace_folders.md) · [Project tool pinning](07_project_tool_pinning.md)
- [Simulation and CI](../../17_Simulation-and-CI/README.md)
- General: [Compiler flags that matter](../../../../02_Software/05_Build-System/01_Compilers-GCC/01_learning/02_compiler_flags_that_matter.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
