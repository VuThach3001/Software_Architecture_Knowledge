---
id: make-cmake-n-01-dependency-driven-builds
title: Dependency driven builds
kind: concept
packages: [generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2" }
    - { release: R19-11, document: TR_Methodology, section: "2.7.8" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/depends" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: logs, path: "_neolog/neofw/buildgraph_neobam.gml" }
status: reviewed
---

# Cornell Notes

## Topic: Dependency driven builds

### Cue Column
- What are the three parts of a Make rule, and when is a target "out of date"?
- Why does a rule like `main.o: main.c` miss most of the real dependencies?
- How does the compiler itself tell the build tool which headers a unit used?
- What does an order-only prerequisite do that a normal one does not?
- What does CMake do, and what does it leave to Make or Ninja?
- Why can one changed header trigger a rebuild of most of an ECU?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    H1["config.h"] --> A["a.o"]
    H1 --> C["c.o"]
    H2["util.h"] --> B["b.o"]
    H2 --> C
    SA["a.c"] --> A
    SB["b.c"] --> B
    SC["c.c"] --> C
    A --> ELF["app.elf"]
    B --> ELF
    C --> ELF
    LD[/"linker script"/] --> ELF
```
*A build is a graph of files: an arrow means "is made from". Change `config.h` and only the targets reachable from it (`a.o`, `c.o`, `app.elf`) are out of date; `b.o` is reused.*

**The rule.** Make describes a build as rules: a **target**, its **prerequisites** and a
**recipe** (the commands that make the target from the prerequisites). The rules form a
directed acyclic graph. To build a target, Make first brings every prerequisite up to
date, then runs the recipe if the target is missing or **older than any prerequisite**.
That single comparison of modification times is the whole idea of an incremental build:
work is repeated only where an input has changed since the output was written.

**Hidden dependencies.** The graph is only as good as its edges. A hand-written rule
`main.o: main.c` forgets every header `main.c` includes, so editing a header leaves stale
objects behind — the worst kind of build bug, because it does not fail, it just links old
code. Listing headers by hand does not scale either. The standard fix is to let the
compiler report what it read: with GCC or Clang, `-MMD -MP` writes a small Make fragment
(`main.d`) next to the object, listing every header the preprocessor opened, and the
makefile includes those fragments. The first build needs none of them (everything is
built anyway); every later build has exact header edges.

```make
SRCS := a.c b.c c.c
OBJS := $(SRCS:%.c=build/%.o)

app.elf: $(OBJS) app.ld
	$(CC) -T app.ld -o $@ $(OBJS)

build/%.o: %.c | build            # "| build": order-only, see below
	$(CC) $(CFLAGS) -MMD -MP -c $< -o $@

build:
	mkdir -p $@

-include $(OBJS:.o=.d)            # header edges written by the compiler
```

**Useful refinements.**
- *Phony targets* (`.PHONY: clean all`) are names, not files, so they always run.
- *Order-only prerequisites* (after `|`) must exist before the target is built, but a
  newer one does not make the target out of date — right for output folders, whose
  time stamp changes whenever a file is added.
- *Parallelism*: because the graph is explicit, `make -j8` runs independent recipes at
  the same time. A missing edge that went unnoticed in a serial build shows up here as
  an intermittent failure.
- *One graph, not many*: splitting a project into makefiles that call each other
  ("recursive make") cuts the graph into pieces that cannot see each other's edges, so
  either too little or too much is rebuilt.
- *Generated inputs* must be targets too: if a generator writes `cfg.h`, a rule must
  say so, or the compiler may run before the generator.

**CMake and Ninja.** CMake does not build anything itself. Its *configure* step reads
`CMakeLists.txt` and the toolchain file, and its *generate* step writes a build system for
another tool — Makefiles, Ninja files or an IDE project. Ninja is deliberately small:
it reads a pre-computed graph, compares time stamps, reads compiler dependency output
(`deps = gcc`) into its own database and keeps a log of every command line, so a changed
flag also triggers a rebuild. Tools such as Bazel go one step further and compare
**content hashes** instead of time stamps, which makes caching across machines possible.

> [!TIP]
> A build is correct only if every input of every step is an edge in the graph:
> sources, headers, generated files, flags and the tool itself. Speed comes second.

![An incremental rebuild: a header changes, the build tool finds the objects that depend on it, recompiles only those and links again](assets/01_dependency_driven_builds-incremental.svg)

*Animated: the changed header lights up first, then the objects whose dependency files
list it, then the link. As a still picture: the grey object is the one that is reused.*

#### 2. In the Reference Package
The reference package does not use hand-written makefiles, but it keeps the same
evidence a dependency-driven build needs. For each of the 6,575 objects in
`_neogen/neobuild/filegroup/objects` there is a Make-format dependency file in
`_neogen/neobuild/filegroup/depends` (`<unit>_depend.mak`, 6,577 files), written by the compiler
itself during the compile (`-MD -MF <file>` on every command line in `_neolog/neobuild/All_Commands.log`):
one rule per object listing the source and every header it read, by its path in the
per-stage include folders (`includes/project`, `includes/corecfg`, `includes/rtegen`,
…). A configuration unit such as `_neoout/Adc_PBcfg.c` already depends on more than a
hundred headers this way.

At the level of whole actions, the build framework keeps a second graph:
`_neolog/neofw/buildgraph_neobam.gml` (58 nodes, 341 edges) orders the 47 actions of the
software build, and AUTOSAR's build action manifest defines the same idea — actions
ordered by the data they read and create (TPS_GenericStructureTemplate 10.2). How the
framework uses the dependency files to skip unchanged units is not visible in the logs. In a
rebuild from scratch, `build.log` first shows a *Full Clean* of every
action, then an *Incremental Build* over the emptied folders. The stages and the
graph are explained in
[Build stages in order](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md).

#### 3. Worked Example
**How far does one generated header reach?** The NvM configuration generator writes
`NvM_Cfg.h`; the build copies it into `includes/corecfg`. Searching the dependency
files for that path gives the answer. The numbers are invented, for a build with 1,000 objects:

| Header | Objects whose dependency file lists it | Share of 1,000 |
|---|---:|---:|
| `includes/corecfg/NvM_Cfg.h` | 750 | 75 % |
| `includes/corecfg/Adc_Cfg.h` | 100 | 10 % |
| `includes/corecfg/ComM_Cfg.h` | 80 | 8 % |

A time-stamp build would therefore recompile three quarters of this software whenever the NvM
generator rewrites `NvM_Cfg.h` — even with identical content. Two common defences:
generators that write a file only when its content changed, and narrow headers, so that a
widely included header does not pull in configuration it does not need. Whether the
reference package's generators skip unchanged files is not visible in the logs (to verify).

#### 4. Elsewhere
| | Make | Ninja | CMake | Bazel-style |
|---|---|---|---|---|
| Graph written by | you | a generator (CMake, Meson, gn) | you, as targets | you, as targets |
| Out of date when | input newer than output | newer input, or changed command line | — (delegates) | input hash differs |
| Header edges | `-MMD -MP` fragments | `deps = gcc`, own database | generated for you | declared or scanned |
| Parallel | `-j N` | default | via the backend | default, remote possible |

**Related**
- [Generated file lists and option files](02_generated_file_lists_and_option_files.md) — the next step: lists and options instead of makefiles
- [The compile pipeline](../../01_Compilers-GCC/01_learning/01_compile_pipeline_preprocess_to_object.md) — what each recipe runs
- Specific: [Build stages in order](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md) · [Two phase build](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
