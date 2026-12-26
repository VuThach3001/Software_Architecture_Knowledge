---
id: rust-n-01-toolchain-cargo-and-crates
title: Toolchain, Cargo and crates
kind: tool
packages: [generated_intermediates]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Hello, Cargo!; Packages, Crates, and Modules; Writing Automated Tests", url: "https://doc.rust-lang.org/book/" }
    - { title: "The Cargo Book", section: "The Manifest Format; Specifying Dependencies; Features; Profiles; Cargo.toml vs Cargo.lock; Build Scripts", url: "https://doc.rust-lang.org/cargo/" }
    - { title: "The rustup book", section: "Concepts; Overrides; Cross-compilation; MSVC prerequisites", url: "https://rust-lang.github.io/rustup/" }
    - { title: "The Rust Edition Guide", section: "What are Editions?; Rust 2024", url: "https://doc.rust-lang.org/edition-guide/" }
    - { title: "The rustc book", section: "Platform Support", url: "https://doc.rust-lang.org/rustc/platform-support.html" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
status: reviewed
---

# Cornell Notes

## Topic: Toolchain, Cargo and crates

### Cue Column
- What are the jobs of `rustup`, `cargo` and `rustc`?
- What is the difference between a package, a crate and a module?
- What does the version `"1.2"` in `Cargo.toml` allow?
- Why does `Cargo.lock` belong in version control?
- What does an edition change, and what does it leave alone?
- How do a debug and a release build differ?
- Which commands should run before every commit?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    U["rustup<br/>installs toolchains and targets"] --> C["cargo<br/>build, test, dependencies"]
    T["Cargo.toml<br/>what I want"] --> C
    L["Cargo.lock<br/>what was used"] <--> C
    C -->|"one call per crate"| R["rustc<br/>compiler"]
    R --> K["linker"]
    K --> B["program or library"]
```
*You call only Cargo. It picks the compiler, the dependencies and the order.*

**Three levels of structure**

| Word | Meaning | In files |
|---|---|---|
| Package | What one `Cargo.toml` describes | A folder |
| Crate | What `rustc` compiles in one go: a library or a program | `src/lib.rs`, `src/main.rs`, `src/bin/*.rs` |
| Module | A named part of a crate, and the border of privacy | `mod x { }` or `src/x.rs` |

A package has at most one library crate and any number of programs. Everything in a module is private until `pub` opens it; `pub(crate)` opens it only inside
the crate. There are no headers: `mod name;` tells the compiler to read the file, `use` only shortens a path.

![Five steps of cargo run: Cargo reads the manifest, rustc compiles the library crate and then the program crate, the linker joins them; after a change in main.rs only the program crate is compiled again](assets/01_toolchain_cargo_and_crates-build.svg)
*One call of rustc per crate. What did not change is not compiled again.*

**Daily commands**

| Command | Job |
|---|---|
| `cargo new tool` | New package, with a Git repository |
| `cargo check` | Checks types and borrows, makes no program: the fastest answer |
| `cargo run -- ARGS` | Builds and starts; everything after `--` goes to the program |
| `cargo test` | Unit tests, integration tests, and the examples in doc comments |
| `cargo clippy` | Several hundred extra checks for mistakes and style |
| `cargo fmt` | One layout for everybody |
| `cargo doc --open` | HTML documentation from `///` comments |

**The manifest**

```toml
[package]
name = "crctool"
edition = "2024"
rust-version = "1.85"

[dependencies]
embedded-hal = "1.0"

[profile.release]
overflow-checks = true
```

`"1.0"` means "1.0.0 or newer, but below 2.0.0". Cargo notes the exact versions in `Cargo.lock`. With this file in version control everybody builds the same;
`cargo update` moves it forward on purpose. In CI use `--locked`: the build then stops instead of changing the file.

**Features** are named switches of a package, read in the code with `#[cfg(feature = "x")]`. Cargo normally builds a dependency once, with *all* features that anybody
in the program asks for. So a feature must only add something. "Feature A or feature B, never both" does not work well.

**Profiles**

| | `cargo build` (`dev`) | `cargo build --release` |
|---|---|---|
| Optimisation | None (`opt-level = 0`) | `opt-level = 3`; `"s"` or `"z"` for size |
| Overflow of integers | Panic | Wraps silently |
| Debug information | Yes | No |

A bug in arithmetic can therefore behave differently in the two builds. `overflow-checks = true` keeps the check in the release build ([note 03](03_types_enums_and_pattern_matching.md)).

**Editions** (2015, 2018, 2021, 2024) allow small breaks in syntax. Each crate chooses its own, and crates of different editions work together in one program. An edition is not a compiler
version: a new compiler still builds old editions. Edition 2024 needs Rust 1.85.

**Toolchains and targets**

- A new stable version appears every six weeks. A file `rust-toolchain.toml` in the project pins the version for everybody.
- `rustup target add thumbv7em-none-eabihf` fetches the library for another processor, here a Cortex-M4F. `cargo build --target …` uses it.
- For bare-metal Arm and RISC-V targets the linker comes with Rust. For Windows with the MSVC toolchain, the linker comes from
  Visual Studio; the `windows-gnu` toolchain does without it.

**Code that runs while building.** A `build.rs` in the package folder is compiled and started before the crate, for example to generate code or to compile C files. Macros of dependencies run on the
PC too. So a dependency is trusted code even before the program starts; read `cargo tree` and keep the list short.

#### 2. In the Reference Package
No Rust is recorded there. The jobs that Cargo combines are separate steps in its C build: generated file lists and option files, one flat folder for all objects, and archives before the link
([C: multi-file programs](../../01_C/01_learning/09_multi_file_programs_and_make.md),
[Assemble, compile, archive](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md)). Because of the flat folder, base names must be
unique there. In Rust the crate and module path make a name unique.

#### 3. Worked Example
[crctool](../02_example/01_toolchain_cargo_and_crates/src/main.rs) is one package with two crates: the library has the checksum and its tests, the program reads the command line.

| Command | Output |
|---|---|
| `cargo run -- 123456789` | `F4` |
| `cargo run --features hex-prefix -- 123456789` | `0xF4` |
| `cargo test` | 3 unit tests and 1 documentation test pass |

1. `0xF4` is the published check value of this CRC-8 for the text `123456789`, so the test does not only compare the code with itself.
2. The unit tests are in the same file under `#[cfg(test)]`. They may call the private function `step`, and they are not part of the normal program.
3. The example in the `///` comment is compiled and run as a test, so the documentation cannot become wrong unnoticed.

#### 4. Elsewhere

| Need | C | Go | Python |
|---|---|---|---|
| Build | make, CMake | `go build` | – |
| Dependencies with exact versions | By hand, submodules | `go.mod`, `go.sum` | `pyproject.toml` and a lock file |
| Cross-compiling | One toolchain per target | `GOOS`, `GOARCH` | – |
| Format and static checks | clang-format, separate tools | `gofmt`, `go vet` | Ruff and others |

**Related**
- [03 Types](03_types_enums_and_pattern_matching.md) · [07 C code in a Rust build](07_unsafe_and_c_interoperability.md) · [08 Bare-metal targets](08_no_std_and_bare_metal_startup.md)

### Summary Section
(I write this part myself, from memory, after practising.)
