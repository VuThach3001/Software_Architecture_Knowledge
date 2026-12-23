---
id: zig-n-05-c-interoperability-and-cross-compiling
title: C interoperability and cross-compiling
kind: concept
packages: [NeoCel, generated_intermediates]
sources:
  ref:
    - { title: "Zig Language Reference 0.17.1", section: "C; C Pointers; extern struct; extern enum; Exporting a C Library; Mixing Object Files; Targets", url: "https://ziglang.org/documentation/0.17.1/" }
    - { title: "Zig 0.17.0 Release Notes", section: "Target Support; C Translation Moving to External Package; Toolchain", url: "https://ziglang.org/download/0.17.0/release-notes.html" }
    - { title: "Zig overview", section: "Cross-compiling is a first-class use case; Zig ships with libc", url: "https://ziglang.org/learn/overview/" }
    - { title: "translate-c, README", section: "Usage; Options", url: "https://codeberg.org/ziglang/translate-c" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: draft
---

# Cornell Notes

## Topic: C interoperability and cross-compiling

### Cue Column
- What do `extern` and `export` mean on a function?
- Why must a struct shared with C be an `extern struct`?
- What replaced `@cImport`?
- What does `zig cc` do, and which parts come with it?
- How is a target written, and what is the third part for?
- What can still go wrong if both languages compile without an error?

### Notes Section

#### 1. Essence
*Written for Zig 0.17.1.* Zig can call C and be called from C without a layer in between, because both follow the C ABI of the target. The Zig program also contains a C compiler and C libraries for many targets. So you can
use Zig for one new file in a C project, or only as a cross-compiler.

```mermaid
flowchart LR
    H["filter.h"] -. "read by a person<br/>or by translate-c" .-> Z["main.zig"]
    C["filter.c"] --> CC["Clang inside zig"]
    Z --> ZC["Zig compiler"]
    CC --> L["linker"]
    ZC --> L
    LIBC["C library<br/>shipped with zig"] --> L
    L --> P["program for the target"]
    classDef src fill:#cfe8ff,stroke:#4a7ebb
    classDef tool fill:#e6d9ff,stroke:#7d5fb2
    classDef out fill:#d9f2d9,stroke:#4d8a4d
    class H,C,Z,LIBC src
    class CC,ZC,L tool
    class P out
```
*One command builds both languages. The dotted line is the weak point: a hand-written declaration is not compared with the header.*

**Two keywords**

| | Meaning |
|---|---|
| `extern fn filter_step(…) i32;` | Defined somewhere else, for example in C; found by the linker |
| `export fn on_limit(value: i32) void { … }` | Defined here, visible to C under exactly this name |

**Types that fit**

| C | Zig |
|---|---|
| `int32_t`, `uint8_t` | `i32`, `u8` |
| `int`, `unsigned long` | `c_int`, `c_ulong` (their size depends on the target) |
| `struct` | `extern struct`; a normal `struct` has no fixed layout |
| `enum` | `enum(c_int)`, with an explicit integer type |
| `const char *` with a 0 at the end | `[*:0]const u8` |
| `T *` to one object, never null | `*T` |
| `T *` that can be null | `?*T` |
| `T *` to an array, plus a length | `[*]T`; make a slice at once: `ptr[0..len]` |
| `void *` | `*anyopaque` |

Write the wrapper once: take the raw pointer and the length, check them, and give the rest of the program a slice. A return code becomes an error in the same place.

**Read a header by machine.** The tool **translate-c** turns a C header into Zig declarations. The builtin `@cImport`, which most older examples use, was removed in 0.17. Now there are two ways:

| Way | For |
|---|---|
| `zig translate-c filter.h` on the command line | A look at the result, or a file that you keep |
| Package `translate-c`, a dependency in `build.zig.zon` | Translation in each build |

Give the same target and the same C flags as in the real build. The size of `long` or of an enum depends on them, and a difference shows only at run time. Check the result: in my test with 0.17.1, `zig translate-c -cflags -fshort-enums --`
still made the enum a `c_uint`, although the language reference shows `u8`, while `zig cc -fshort-enums` used one byte. Some C cannot be translated: a struct with bit-fields becomes an opaque type,
and a complicated macro becomes a compile error at the place where it is used. A `[*c]T` in the result is a "C pointer", which stands for all kinds; do not write it in your own code.

**Zig as a C cross-compiler**

```powershell
zig cc -target arm-linux-musleabihf -o logger logger.c
```

A target has the form *processor-system-ABI*. The third part also chooses the C library: `gnu` is glibc, `musl` is musl, which allows a program without shared libraries. The headers and the sources of these libraries come with
Zig. The library for the target is built at the first use and then taken from the cache. So no system root and no second toolchain are needed.

| Target | For |
|---|---|
| `aarch64-linux-musl` | 64-bit Arm with Linux, one file without shared libraries |
| `arm-linux-gnueabihf` | 32-bit Arm with Linux and glibc |
| `x86_64-windows-gnu` | Windows PC |
| `thumb-freestanding-eabi` | Cortex-M, no system and no C library ([note 06](06_bare_metal_and_microzig.md)) |

`-mcpu=…` selects the processor. In a project with `build.zig` the same is `-Dtarget=…` and `-Dcpu=…`. `zig targets` lists everything. "Can build" is not "well tested": the release notes sort the targets into four tiers.

**What the compiler cannot see.** Each side is checked alone. A wrong parameter type or field order links without a message. Keep the interface small, prefer translate-c for large headers, and compare size and offsets in a `comptime`
block.

> [!WARNING]
> A Zig error, slice or optional number must not cross the border: C does not know them. An `export` function returns a number and takes pointer and length.

#### 2. In the Reference Package
There, one vendor compiler builds everything for the target, with one fixed command line for all C files
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)). The linker compares how a global is declared in different files, which is the check that is missing
between Zig and C. Some of these flags change the layout of data, so an object file from another compiler would have to match them.
Hiding the compiler behind macros is described in [C: macro layers](../../01_C/01_learning/04_macro_layers_and_compiler_abstraction.md). No Zig is recorded.

#### 3. Worked Example
[cfilter](../02_example/05_c_interoperability_and_cross_compiling/src/main.zig) calls a low-pass filter in C, which calls back into Zig. Output on a 64-bit Windows PC:

```text
x86_64-windows: 20 35 46
above the limit: 1 time(s)
```

1. The input is always 80. Each step adds a quarter of the distance: 0 + 20, 20 + 15, 35 + 11 (45 / 4, rounded down).
2. `Filter` is an `extern struct`: 4 bytes, 1 byte, 3 bytes of padding. The `comptime` block checks the size 8 and the offset 4.
3. 46 is above 40, so `filter.c` calls `on_limit`. The linker finds it because of `export`.
4. `build.zig` adds the C file with `addCSourceFile` and its own warning flags. `link_libc = true` links the C library of the target.
5. `zig build -Dtarget=aarch64-linux-musl` builds the same program for a 64-bit Arm board. This was built, but not started on a board.

#### 4. Elsewhere

| Language | Calls C | Cross-compiling |
|---|---|---|
| C++ | Includes the header, `extern "C"` | Own toolchain and system root |
| Rust | `extern "C"`, `bindgen` reads headers | `rustup target add …`, usually plus a linker |
| Go | `cgo`, with extra cost for each call | Built in without cgo |
| Python | `ctypes`, `cffi` | Not compiled |

**Related**
- [01 Build system](01_toolchain_and_build_system.md) · [03 Pointers](03_pointers_slices_and_allocators.md)
- [C: static and shared libraries](../../01_C/01_learning/27_static_and_shared_libraries.md) · [Commercial and free compilers](../../../05_Build-System/01_Compilers-GCC/01_learning/05_commercial_vs_gcc_llvm_compilers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
