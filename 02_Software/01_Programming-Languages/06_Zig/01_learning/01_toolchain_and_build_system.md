---
id: zig-n-01-toolchain-and-build-system
title: Toolchain and build system
kind: tool
packages: [root_files, logs]
sources:
  ref:
    - { title: "Zig Language Reference 0.17.1", section: "Hello World; Zig Test; Optimization Mode; Compilation Model; Zig Build System", url: "https://ziglang.org/documentation/0.17.1/" }
    - { title: "Zig Build System guide", section: "Getting Started; The Basics", url: "https://ziglang.org/learn/build-system/" }
    - { title: "Zig 0.17.0 Release Notes", section: "Build System; Rename lang.OptimizeMode to lang.Optimize; This Release Contains Bugs", url: "https://ziglang.org/download/0.17.0/release-notes.html" }
    - { title: "Zig repository, tag 0.17.1", section: "doc/build.zig.zon.md; lib/init/build.zig", url: "https://codeberg.org/ziglang/zig/src/tag/0.17.1/doc/build.zig.zon.md" }
  code:
    - { package: root_files, path: "tool_details.json" }
    - { package: logs, path: "_neolog/neobuild/tool_vers.log" }
status: reviewed
---

# Cornell Notes

## Topic: Toolchain and build system

### Cue Column
- Which jobs does the one program `zig` do?
- Why must a Zig project name its compiler version?
- What does the function `build` in `build.zig` really do?
- What is the difference between `build.zig` and `build.zig.zon`?
- Which optimization modes keep the safety checks?
- When does `zig test` find the tests of another file?

### Notes Section

#### 1. Essence
*Written for Zig 0.17.1.* Zig has no version 1.0 yet, and every release breaks some code. The notes of 0.17.0 say it openly: a larger project may have to take part in the
development of Zig itself.

**One program for everything**

| Command | Job |
|---|---|
| `zig run file.zig` | Compile and start one file |
| `zig test file.zig` | Compile and run the tests of a file |
| `zig build` | Run the build described in `build.zig` |
| `zig init` | Create a new project |
| `zig fmt .` | Format the source code; also renames some outdated names |
| `zig cc`, `zig c++` | Use the Clang inside Zig as a C or C++ compiler ([note 05](05_c_interoperability_and_cross_compiling.md)) |
| `zig std` | Show the documentation of the installed standard library |
| `zig version` | Print the version |

**The build is a graph**

```mermaid
flowchart LR
    O["options step<br/>version"] --> C["compile crctool"]
    M["src/main.zig"] --> C
    C --> I["install<br/>zig-out/bin"]
    C --> R["run"]
    T["src/crc8.zig"] --> TC["compile tests"] --> TR["test"]
    classDef base fill:#e0e0e0,stroke:#666
    classDef step fill:#e6d9ff,stroke:#7d5fb2
    classDef goal fill:#d9f2d9,stroke:#4d8a4d
    class O,M,T base
    class C,TC step
    class I,R,TR goal
```
*The graph of the worked example. `zig build` alone asks for install; `zig build run` and `zig build test` ask for the other two goals.*

The build file is a normal Zig program. Its function `build` compiles nothing: it only describes steps and their dependencies. Zig then runs the steps that are needed, in parallel, and
takes unchanged results from the cache.

```zig
const exe = b.addExecutable(.{
    .name = "crctool",
    .root_module = b.createModule(.{
        .root_source_file = b.path("src/main.zig"),
        .target = b.standardTargetOptions(.{}),
        .optimize = b.standardOptimizeOption(.{}),
    }),
});
b.installArtifact(exe);
```

![Animation: four builds of one project; unchanged steps come from the cache, changed steps and those after them run again](assets/01_toolchain_and_build_system-cache.svg)
*Four builds in a row. Amber steps run, green steps come from the cache; `zig build --summary all` prints the same information.*

The two `standard…` calls give every project the same options: `-Dtarget=…` and `-Doptimize=…`. Own options come from `b.option`, and `zig build --help` lists them all. A **module** is a root
file with everything it imports; target and mode belong to the module.

**Four optimization modes**

| Mode | Optimised | Safety checks | For |
|---|---|---|---|
| `debug` (default) | no | on | Daily work |
| `safe` | for speed | on | Products that should stop rather than calculate wrongly |
| `fast` | for speed | off | Measured hot spots |
| `small` | for size | off | Small flash |

Safety checks find, for example, integer overflow and an index outside of a slice, and stop the program. Without them the same mistake is unchecked illegal behaviour, like undefined behaviour in C.
Older texts use the names `Debug`, `ReleaseSafe`, `ReleaseFast` and `ReleaseSmall`.

**Tests** stand next to the code in `test "name" { … }` blocks and are left out of the normal program. `zig test` runs the tests of the root module's files that the compiler really looks at. An import that
nobody uses does not count. Give a file its own test step, or import it inside a `test` block.

**The package file `build.zig.zon`**

| Field | Meaning |
|---|---|
| `name`, `fingerprint` | Identity of the package; Zig creates the fingerprint once, then it stays |
| `version` | Version of this package |
| `minimum_zig_version` | Only a hint: the compiler does not check it yet |
| `dependencies` | Other packages, each with `url` and `hash`, or with a `path` |
| `paths` | Files that belong to the package |

`zig fetch --save <url>` adds a dependency with its hash. The hash fixes the content: if the file behind the address changes, the build stops.

> [!WARNING]
> Pin the compiler itself: write the exact version into the README and the CI, and keep the archive. An example from the internet without a version number is only a hint. Even the official
> build guide shows a test that 0.17.0 rejects, because `std.ArrayList` lost its function `init`.

Do not commit `.zig-cache` and `zig-out`; both can be made again. The very first `zig build` on a computer can take minutes: Zig compiles its own build program first and keeps it in the cache.

#### 2. In the Reference Package
These notes record no Zig there. The two ideas are the same, but in separate tools:

- The compiler version is fixed in the project's tool file, and a log lists the tools that were used
  ([Project tool pinning](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md)).
- The build is a graph too: actions ordered by the data they read and write, and dependency files from the compiler
  ([Dependency-driven builds](../../../05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md)).

#### 3. Worked Example
[crctool](../02_example/01_toolchain_and_build_system/build.zig) is a small project:

```text
01_toolchain_and_build_system/
  build.zig          the graph above
  build.zig.zon      name, version, fingerprint
  src/main.zig       reads the argument, prints the result
  src/crc8.zig       calculation and its tests
```

1. `zig build run -- 123456789` prints `crctool dev: F4`. Everything after `--` goes to the program. F4 is the known check value of the CRC-8 with polynomial `0x07`.
2. `-Dversion=1.2.0` changes `dev`. The build writes the value into a small generated module, and `main.zig` reads it with `@import("config")`.
3. `zig build test --summary all` runs two tests. They have their own root file, `src/crc8.zig`.
4. `main` takes a parameter of type `std.process.Init`. It brings the arguments, an allocator and the object `io` for input and output.
5. The output is buffered: without `flush` nothing would appear.

#### 4. Elsewhere

| | Zig | C | Rust | Go |
|---|---|---|---|---|
| Build description | `build.zig`, in Zig | Make, CMake, … | `Cargo.toml`, `build.rs` | none needed |
| Packages | URL and hash | no standard way | crates.io | module path |
| Formatter | `zig fmt` | clang-format | `rustfmt` | `gofmt` |
| Stable language | not yet | ISO standard | since 1.0 | since 1.0 |

**Related**
- [02 Types and errors](02_types_errors_and_optionals.md) · [05 C and cross-compiling](05_c_interoperability_and_cross_compiling.md)
- [C: multi-file programs and make](../../01_C/01_learning/09_multi_file_programs_and_make.md)

### Summary Section
(I write this part myself, from memory, after practising.)
