---
id: zig-n-04-comptime
title: comptime
kind: concept
packages: [NeoCel, generated_intermediates]
sources:
  ref:
    - { title: "Zig Language Reference 0.17.1", section: "comptime; inline for; Function Parameter Type Inference; @typeInfo; @compileError; @setEvalBranchQuota; @embedFile; File and Declaration Discovery", url: "https://ziglang.org/documentation/0.17.1/" }
    - { title: "Zig 0.17.0 Release Notes", section: "Struct-Of-Arrays Style for std.lang.Type; Array Multiplication Syntax Removed; @hasDecl Returns true Only for Public Declarations", url: "https://ziglang.org/download/0.17.0/release-notes.html" }
  spec:
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.2" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap", symbols: ["<Module>_MemMap.h"] }
status: reviewed
---

# Cornell Notes

## Topic: comptime

### Cue Column
- What does `comptime` promise about a value?
- How does Zig write a generic function and a generic type?
- Where does code run at compile time without the keyword?
- How does a configuration check become a compile error?
- What does `@typeInfo` give you, and why does the loop over it need `inline`?
- Which kinds of mistakes does the compiler not find in generic code until it is used?

### Notes Section

#### 1. Essence
*Written for Zig 0.17.1.* Zig has no macros, no preprocessor and no template language. Instead, the compiler can run normal Zig code while it compiles. Types are values at that time, so
generic code is a function that takes or returns a type.

| C needs | Zig uses |
|---|---|
| `#define SIZE 8` | `const size = 8;` |
| `#if`, `#ifdef` | `if` with a value known at compile time |
| `#error` | `@compileError("…")` |
| Function-like macro for several types | A function with `comptime T: type` |
| Script that writes a table | A function called at file level |
| `_Static_assert` | `comptime { … }` |

**Known at compile time.** A `comptime` parameter must be known when the call is compiled:

```zig
fn max(comptime T: type, a: T, b: T) T {
    return if (a > b) a else b;
}
```

`max(u16, x, y)` creates a version for `u16`. With `anytype` as the parameter type, the compiler takes the type from the argument, and `@TypeOf` names it.

![Animation: the compiler makes one version of max for u16 and one for i32, and uses the first one again](assets/04_comptime-versions.svg)
*Three calls, two functions: the object file really contains `max` twice, once for each type.*

An `if` or `switch` whose condition is known is decided by the compiler, and the other branch is not even checked. This replaces `#if`, but both branches must still be valid syntax.

**Where code runs at compile time**

- After the keyword: `comptime f(7)` or a `comptime { … }` block. If it is not possible, for example because it calls an external function, you get an error.
- At file level, always. A table is therefore just a call:

```zig
const crc_table = makeCrcTable(0x07);
```

The same function can also be called at run time; it needs no marking. Overflow or a wrong index at compile time is always a compile error, whatever the mode.

The compiler stops after 1000 backward jumps (loop rounds and calls), so that a mistake cannot run forever. `@setEvalBranchQuota(5000)` raises the limit.

**A generic type** is a function that returns a `struct`:

```zig
fn RingBuffer(comptime T: type, comptime capacity: usize) type {
    if (capacity == 0 or !std.math.isPowerOfTwo(capacity))
        @compileError("capacity must be a power of two");
    return struct {
        items: [capacity]T,
        head: usize,
        count: usize,
    };
}
```

`RingBuffer(u16, 4)` and `RingBuffer(u16, 8)` are two types. The same arguments give the same type again. By convention, such a function has a name like a type.

**Look into a type.** `@typeInfo(T)` returns a description: for a struct among others `field_names` and `field_types`. A list of types exists only in the compiler, so the loop over it is an `inline for`:
it is unrolled, one round for each field. `@field(value, name)` reads the field with that name. This is enough to write a printer, a comparison or a check for any struct. The layout of this
description changed in 0.17, so older examples with `.fields` do not compile.

**Files.** `@embedFile("logo.bin")` puts the content of a file into the program as a constant.

**Costs**

- Every combination of arguments can create its own machine code. Watch the size on a small chip.
- Generic code is checked only for the types it is used with. A mistake for `f32` stays hidden until somebody writes `max(f32, …)`. The same is true for each function that nobody calls: write a test for it.
- Compile-time code cannot read files or start programs. That is the job of a step in `build.zig`.

> [!TIP]
> Use `inline for` when the loop needs types, not to make a loop faster. The language reference advises to unroll by hand only after a measurement.

#### 2. In the Reference Package
C has only the preprocessor, so the work moves to generators outside of the compiler:

- **Checks.** Each generated `<Module>_MemMap.h` header ends in an `#error` for an unknown section name
  ([Memory map header generation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/03_memory_map_header_generation.md)). `@compileError` has the same job.
- **Constants.** System constants are repeated in the header of each user, with a guard that stops the build if two values differ
  ([C: conditional compilation](../../01_C/01_learning/22_conditional_compilation_and_checks.md)).
- **Tables** of the operating system and the modules are generated as C files from the configuration.

`comptime` could replace small generators and macros. It would not replace those that read ARXML files.

#### 3. Worked Example
[tables.zig](../02_example/04_comptime/tables.zig) prints:

```text
crc: F4
full at 5
10 20 30 40
minimum: u16 = 10
maximum: u16 = 85
enabled: bool = true
```

1. `makeCrcTable` fills 256 entries with 8 rounds each: 2048 inner and 256 outer rounds, more than 1000. Without the higher quota the compiler gives up.
2. At run time `crc8` only reads the table. It is a constant, so on a microcontroller it can stay in flash.
3. The ring buffer has room for 4 items; the fifth `push` returns `error.Full`.
4. `RingBuffer(u16, 5)` would not compile and would show the message from `@compileError`.
5. The `comptime` block compares the limits. Swap 10 and 85, and there is no program.
6. `printFields` knows nothing about `Limits`. Add a field, and it appears in the output.

#### 4. Elsewhere

| Language | Work at compile time |
|---|---|
| C | Preprocessor, `_Static_assert`, generators outside of the compiler |
| C++ | Templates, `constexpr`, `consteval`, concepts |
| Rust | Generics with traits, `const fn`, macros |
| Go | Type parameters; `go generate` starts tools by hand |

Rust checks a generic function once against its traits, so a wrong type gives an error at the call. In Zig, as in C++ templates without concepts, the error appears inside the generic code.

**Related**
- [03 Allocators](03_pointers_slices_and_allocators.md) · [06 Bare metal](06_bare_metal_and_microzig.md): registers as types
- [C: macro layers](../../01_C/01_learning/04_macro_layers_and_compiler_abstraction.md)

### Summary Section
(I write this part myself, from memory, after practising.)
