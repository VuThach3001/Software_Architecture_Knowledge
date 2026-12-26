---
id: go-n-01-toolchain-packages-and-modules
title: Toolchain, packages and modules
kind: concept
packages: [Mem]
sources:
  ref:
    - { title: "Go specification", section: "Packages; Program initialization and execution; Exported identifiers", url: "https://go.dev/ref/spec" }
    - { title: "Go command documentation", section: "go build, go run, go install, go get, go vet", url: "https://pkg.go.dev/cmd/go" }
    - { title: "Go modules reference", section: "Modules, packages, and versions; go.mod files", url: "https://go.dev/ref/mod" }
    - { title: "Go documentation", section: "Organizing a Go module", url: "https://go.dev/doc/modules/layout" }
  code:
    - { package: Mem, path: "Mem/NvM/nvm" }
status: reviewed
---

# Cornell Notes

## Topic: Toolchain, packages and modules

### Cue Column
- Which file makes a folder a module, and what is in it?
- What is special about `package main`?
- How does Go decide what other packages can see?
- What is the difference between `go run`, `go build` and `go install`?
- What does `go get` do today, and what does it no longer do?
- Why does an unused import stop the build?
- What does the folder name `internal` mean?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    M["Module: go.mod<br/>module example.com/crctool, go 1.22"] --> A["Folder crctool/<br/>package main<br/>becomes a program"]
    M --> B["Folder internal/crc8/<br/>package crc8<br/>only for this module"]
    A -->|"import example.com/crctool/internal/crc8"| B
    A -->|"import fmt"| S["Standard library"]
```
*A module is what you publish and version. A package is a folder. A file is only a part of its package.*

![The go command reads go.mod, finds the packages through the imports, compiles each package, links one program and starts it. It prints F4.](assets/01_toolchain_packages_and_modules-go-run.svg)
*One command walks the whole way: from `go.mod` over the imports to a program that runs.*

**One command does everything.** There is no separate make file, formatter or test program:

| Command | Does |
|---|---|
| `go mod init example.com/tool` | Creates `go.mod` |
| `go run .` | Compiles to a temporary place and starts the program |
| `go build` | Compiles; for `package main` it writes the executable |
| `go install` | Compiles and puts the program into `GOBIN` |
| `go test ./...` | Tests all packages below this folder |
| `go vet ./...` | Looks for typical mistakes that compile |
| `go fmt ./...` | Formats the files; there is one official style, with tabs |
| `go mod tidy` | Adds missing dependencies, removes unused ones |

`go get example.com/lib@v1.4.0` changes a *dependency* in `go.mod`. Since Go 1.18 it does not install programs any more; that is the job of
`go install example.com/cmd/tool@latest`.

**A package is all `.go` files of one folder.** Each file starts with the same `package` line. The files see each other's names without an import, and the
order of functions does not matter. There are no header files. The usual order in a file: package, imports, constants and types, functions.

**`package main`** with a function `main()` becomes a program. `main` takes no parameters and returns nothing: arguments are in `os.Args`, and
`os.Exit(1)` sets the exit code. A function called `main` in another package is a normal function; that package compiles, but `go run` refuses it, because it
is not a command. All other packages are libraries.

**Exported or not: the first letter.** `crc8.Sum` starts with a capital letter and is visible outside. `table` is private to its package. The unit of privacy is the package, not the type:
two types in one package can access each other's small-letter fields.

**Imports** name the *path* of a package; the code then uses its *name*, normally the last part of the path:

```go
import (
	"fmt"
	"os"

	"example.com/crctool/internal/crc8"
)
```

An unused import is a compile error, as is an unused local variable. This keeps dependencies honest. Two packages must not import each other; a
cycle is an error, so shared types go into a third package.

**`internal/`** has a meaning for the tool: only code below the parent folder of `internal` may import it. Use it for everything that is not
a promise to other projects.

**Modules and versions.** `go.mod` holds the module path, the Go version and the required modules. `go.sum` holds check sums of their contents.
Commit both. If several modules ask for different versions of the same dependency, Go takes the *highest minimum* that is asked for, not the newest that exists. So a
build gives the same result tomorrow. From version 2 on the major version is part of the path: `example.com/lib/v2`.

**Initialisation.** Before `main` runs, all imported packages are initialised: first their variables, then their `init()` functions. A package
is initialised once. Avoid `init()` where a normal function would do; it is hard to test.

**Installing Go.** Linux distributions often package an older version. The official archive from go.dev is current, and `go version` shows what is active.

#### 2. In the Reference Package
These notes record no Go there. Its generators are written in Java, with some Xpand and Perl, for example under `Mem/NvM/nvm`
([Anatomy of a BSW module](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/06_anatomy_of_a_bsw_module.md)). Go is a candidate for this kind
of work: tools on the PC and on servers, not code in the ECU.

#### 3. Worked Example
[crctool](../02_example/01_toolchain_packages_and_modules/main.go) is a module with a program and one internal package:

```text
01_toolchain_packages_and_modules/
  go.mod                   module example.com/crctool
  main.go                  package main
  internal/crc8/crc8.go    package crc8
```

1. `go run . 123456789` prints `F4`. This is the known check value of the CRC-8 with polynomial `0x07`.
2. `crc8.Sum` is exported, the constant `poly` is not: `crc8.poly` in `main.go` is a compile error.
3. `go build` writes the executable `crctool`, named after the last part of the module path.
4. Another module that imports `example.com/crctool/internal/crc8` gets an error from the `go` command.

#### 4. Elsewhere

| Language | Unit of code | Dependencies |
|---|---|---|
| C, C++ | Translation unit plus headers | Outside the language: CMake, Conan, vcpkg |
| Rust | Module in a crate | Cargo, `Cargo.toml` |
| Python | Module file, package folder | pip, `pyproject.toml` |
| Java | Class in a package | Maven, Gradle |

**Related**
- [02 Variables, types and functions](02_variables_types_and_functions.md) · [06 Testing](06_testing.md) · [10 Cross-compiling](10_cross_compiling_and_embedded_tools.md)
- [C: multi-file programs and make](../../01_C/01_learning/09_multi_file_programs_and_make.md)

### Summary Section
(I write this part myself, from memory, after practising.)
