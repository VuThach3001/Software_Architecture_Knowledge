---
id: go-n-10-cross-compiling-and-embedded-tools
title: Cross-compiling and Go around embedded products
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "Go documentation", section: "Installing Go from source: environment variables (GOOS and GOARCH)", url: "https://go.dev/doc/install/source" }
    - { title: "Go standard library", section: "Package go/build/constraint and go/build: Build Constraints", url: "https://pkg.go.dev/go/build" }
    - { title: "Go command documentation", section: "Compile packages and dependencies; Build constraints; Environment variables", url: "https://pkg.go.dev/cmd/go" }
    - { title: "Go wiki", section: "Minimum Requirements", url: "https://go.dev/wiki/MinimumRequirements" }
    - { title: "TinyGo documentation", section: "Overview; Language support", url: "https://tinygo.org/docs/" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Cross-compiling and Go around embedded products

### Cue Column
- Which two variables choose the target?
- Why does cross-compiling need no extra toolchain, and when does it after all?
- What is in a Go program file, and what follows for its size?
- How do you write code for only one operating system?
- How does the version number get into the program?
- Why does the normal Go compiler not work for a Cortex-M?
- What can TinyGo do, and what does it cost?

### Notes Section

#### 1. Essence

![On one PC the same source is built for Windows, for a Raspberry Pi and for a 32-bit board. File names and build lines choose the fitting file. The result is one file that is copied and started.](assets/10_cross_compiling_and_embedded_tools-targets.svg)
*One compiler for all targets, one file as the result. This is the reason why Go is popular for tools and gateways.*

| Target | `GOOS` | `GOARCH` | Extra |
|---|---|---|---|
| Raspberry Pi, 64-bit system | `linux` | `arm64` | |
| Cortex-A board, 32-bit | `linux` | `arm` | `GOARM=7`; `5` works without a floating-point unit |
| RISC-V board with Linux | `linux` | `riscv64` | |
| Service PC | `windows` | `amd64` | |
| Mac with Apple chip | `darwin` | `arm64` | |

`go tool dist list` shows all pairs. In PowerShell set the variables first: `$env:GOOS = "linux"; $env:GOARCH = "arm64"; go build`.

**Why it is so easy.** The Go tool contains the code generators for all targets, and the standard library is compiled for the target as needed. No C library is
involved. That changes with **cgo**: if a package contains C code, a C cross-compiler and the target's libraries are needed. When cross-compiling, cgo is off unless you switch it on. `CGO_ENABLED=0` makes this explicit, and on Linux it gives a
program without shared libraries, which also starts on a very small system. Look for libraries in pure Go before you use cgo.

**Size.** The program contains the runtime: scheduler, garbage collector, type information. A program that only prints a line with `fmt` has about 2.1 MiB (Go 1.27, `linux/arm`). `-ldflags="-s -w"` leaves out symbol table and debug information; then it is 1.4 MiB. For a gateway with
megabytes of flash that is no problem, for a microcontroller it is.

**Code for one system.** Two ways, both decided at build time:

| Way | Example |
|---|---|
| File name | `port_linux.go`, `port_windows.go`, `port_linux_arm64.go` |
| First line in the file | `//go:build linux && !arm`, followed by an empty line |

Each variant defines the same function, and the compiler takes the file that fits. There is no `#ifdef` inside a function, so each file can be read as a whole.

**Build information**

- *Version:* `go build -ldflags="-X main.version=1.2.0"` sets a string variable of package `main`.
- *What is inside:* `go version -m tool` prints the Go version, modules and build settings of a finished program.
- *Same input, same file:* `-trimpath` removes the folder names of the build PC.
- *Data files:* `//go:embed firmware.bin` puts a file into the program.

**Where Go fits in an embedded project**

| Task | Good fit? |
|---|---|
| Flash tool, log decoder, test server, generator of source code | Yes: one file for each PC, quick to start |
| Gateway or update service on embedded Linux | Yes, if some MiB of RAM and flash are free |
| Hard real time, below a millisecond | No: garbage collector and scheduler give no guaranteed time |
| Boot loader, kernel driver, small microcontroller | No |

**Minimum.** The normal Go compiler needs an operating system below it. Go 1.24 and later need Linux 3.2 or newer. There is no bare-metal target for a Cortex-M.

**TinyGo** is a second compiler for the same language, based on LLVM. It supports many microcontroller boards and WebAssembly. The package `machine` gives access to pins and buses:

```go
led := machine.LED
led.Configure(machine.PinConfig{Mode: machine.PinOutput})
for {
	led.Set(!led.Get())
	time.Sleep(500 * time.Millisecond)
}
```

Goroutines and channels work. Memory is still collected automatically, with a slower collector than that of the normal Go, so code that allocates in the main loop has pauses. Some parts of `reflect` and of the packages that build on it are missing. Try TinyGo for
prototypes and learning; check the support for your chip before planning a product.

#### 2. In the Reference Package
Cross-compiling is the normal case there too, but with a vendor's C compiler and a long fixed command line per compile group
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)). No Go is recorded. It would fit
beside the package, for example for checking build logs or decoding measurements.

#### 3. Worked Example
[devinfo](../02_example/10_cross_compiling_and_embedded_tools/main.go) has one file for Linux and one for all other systems:

| Built with | Output |
|---|---|
| `go run .` on Windows | `devinfo dev, windows/amd64, uptime: not available` |
| `GOOS=linux GOARCH=arm64 go build -ldflags="-X main.version=1.2.0"`, started on the board | `devinfo 1.2.0, linux/arm64, uptime: 5321 s` (example value) |

1. `uptime_linux.go` reads `/proc/uptime`. The file name alone limits it to Linux.
2. `uptime_other.go` starts with `//go:build !linux`. Without this line there would be two functions `uptime` on Linux.
3. `version` has the value `dev` in the source, and the linker replaces it.
4. The parsing is in its own function `parseUptime(text string)`, which can be tested on every PC.

#### 4. Elsewhere

| Language | Cross-compiling |
|---|---|
| C, C++ | Own toolchain and system root for each target |
| Rust | `rustup target add …`, usually plus a linker; also for bare metal |
| Zig | Contains C libraries for many targets, also usable as a C cross-compiler |
| Python | Not compiled; interpreter and packages must be on the target |

**Related**
- [01 Toolchain](01_toolchain_packages_and_modules.md) · [05 Files](05_errors_and_files.md) · [09 Goroutines](09_goroutines_and_channels.md)
- [C: sockets](../../01_C/01_learning/37_sockets.md)

### Summary Section
(I write this part myself, from memory, after practising.)
