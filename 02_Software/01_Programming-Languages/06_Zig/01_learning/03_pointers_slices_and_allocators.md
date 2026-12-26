---
id: zig-n-03-pointers-slices-and-allocators
title: Pointers, slices and allocators
kind: concept
packages: [NeoOs, configuration_output]
sources:
  ref:
    - { title: "Zig Language Reference 0.17.1", section: "Arrays; Pointers; Slices; Optional Pointers; Memory; Report Memory Leaks", url: "https://ziglang.org/documentation/0.17.1/" }
    - { title: "Zig standard library 0.17.1", section: "std.mem.Allocator; std.heap; std.testing.checkAllAllocationFailures; std.ArrayList", url: "https://ziglang.org/documentation/0.17.1/std/" }
    - { title: "Zig 0.17.0 Release Notes", section: "SafeAllocator Introduced; ArrayList", url: "https://ziglang.org/download/0.17.0/release-notes.html" }
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Compiler.h, P2VAR] }
status: reviewed
---

# Cornell Notes

## Topic: Pointers, slices and allocators

### Cue Column
- What does each of `*T`, `[*]T`, `[]T` and `?*T` promise?
- Which pointer kind knows its length?
- Why does a function that needs memory take an `Allocator`?
- Who frees memory that a function returns?
- Which allocator fits a device with a fixed amount of RAM?
- How does a test find a leak on a path that almost never runs?

### Notes Section

#### 1. Essence
*Written for Zig 0.17.1.* C has one kind of pointer for four different things. Zig has a type for each, and it has no hidden memory: code that needs a heap gets it as a parameter.

**Pointer kinds**

| Type | Points to | Length | Can be null |
|---|---|---|---|
| `*T` | exactly one | 1 | no |
| `*[N]T` | an array | `N`, known to the compiler | no |
| `[]T` (slice) | several | in the slice, at run time | no |
| `[*]T` | unknown number | not known | no |
| `[*:0]T` | several, ends with 0 | by searching | no |
| `?*T` | one or nothing | 1 | yes, same size as `*T` |

`const` belongs to the target: `[]const u8` is a read-only view, the usual type for text. `ptr.*` reads or writes the target. Arithmetic works only with `[*]T`, which is needed for C and hardware, not for daily code.

**Array and slice.** `[4]u16` is a value: an assignment copies all elements. A slice is a pointer and a length; it borrows memory that belongs to somebody else.

```zig
var samples = [_]u16{ 85, 90, 80, 75 };
const middle: []u16 = samples[1..3]; // 90, 80; the end is not included
middle[0] = 95;                      // changes samples[1]
for (middle, 0..) |value, i| show(i, value);
```

In `debug` and `safe` each index is checked. A wrong index stops the program instead of writing into the neighbour variable.

**The compiler does not check lifetimes.** A slice of a local array is invalid after `return`, and a slice of freed memory after `free`. This is the largest difference from Rust.

**Allocators.** By convention, a library function that needs memory takes a `std.mem.Allocator`. The caller decides where the bytes come from:

```mermaid
flowchart LR
    F["library function<br/>gpa.alloc, gpa.free"] --> A["std.mem.Allocator<br/>(interface)"]
    A --> B["FixedBufferAllocator<br/>your own array"]
    A --> C["ArenaAllocator<br/>free everything at once"]
    A --> D["std.testing.allocator<br/>finds leaks"]
    A --> E["general allocator<br/>on the PC"]
    classDef app fill:#cfe8ff,stroke:#4a7ebb
    classDef api fill:#ffe4b3,stroke:#b8860b
    classDef mem fill:#e0e0e0,stroke:#666
    class F app
    class A api
    class B,C,D,E mem
```
*The function is the same in the device, on the PC and in the test. Only the caller changes.*

| Allocator | Good for |
|---|---|
| `std.heap.FixedBufferAllocator` | An upper limit is known; no heap at all, memory is an array |
| `std.heap.ArenaAllocator` | Many small pieces with the same end of life |
| `std.testing.allocator` | Tests: a leak makes the test run fail |
| `init.gpa` from `main` | Normal PC program; checks for leaks in `debug` |

| Call | Pair |
|---|---|
| `gpa.alloc(T, n)` gives `[]T` | `gpa.free(slice)` |
| `gpa.create(T)` gives `*T` | `gpa.destroy(pointer)` |
| `gpa.dupe(T, slice)` gives a copy | `gpa.free(copy)` |

Each can fail with `error.OutOfMemory`, so it needs `try`. A fixed buffer reuses only the memory that was given out last; for the rest there is `reset`.

**Ownership is a sentence in the documentation**: "the caller owns the returned memory". The pattern for two allocations:

```zig
const own_name = try gpa.dupe(u8, name);
errdefer gpa.free(own_name); // only if the next line fails
const own_samples = try gpa.dupe(u16, samples);
```

![Animation: three records are placed in a buffer of 36 bytes; the third does not fit and errdefer frees its name again](assets/03_pointers_slices_and_allocators-fixed_buffer.svg)
*The worked example below, byte by byte. The number of used bytes is what the allocator itself reports.*

**Lists.** `std.ArrayList(T)` starts with `.empty` and gets the allocator with each call: `try list.append(gpa, x)`, `list.deinit(gpa)`. `list.items` is a slice, valid only until the list grows.

> [!TIP]
> `std.testing.checkAllAllocationFailures` runs a function again and again and lets a different allocation fail each time. So it also tests the `errdefer` lines, which almost never run otherwise.

#### 2. In the Reference Package
- The operating system there is static, and nothing is created at run time (SWS_OS 7.1). These notes record no heap ([C: stack, heap and lifetime](../../01_C/01_learning/11_stack_heap_and_lifetime.md)). In Zig this
  style is visible in the code: a function without an allocator parameter does not allocate, by convention.
- The macro `P2VAR` says "pointer to variable", but on this flat target it adds nothing to the type ([C: macro layers](../../01_C/01_learning/04_macro_layers_and_compiler_abstraction.md)). The length of a buffer is a
  separate parameter or a configuration value.
- A returned pointer to a local variable is a compile error there
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).

#### 3. Worked Example
[record.zig](../02_example/03_pointers_slices_and_allocators/record.zig) copies a name and four samples into a buffer of 36 bytes and prints:

```text
record 1: 14 of 36 bytes used
record 2: 28 of 36 bytes used
record 3: OutOfMemory, 28 of 36 bytes used
largest sample: 90
```

1. A record needs 5 bytes for `speed`, 1 byte of padding, because a `u16` starts at an even address, and 8 bytes for the samples: 14.
2. Record 3 gets its name (up to byte 33), but the samples would end at byte 42. The allocation fails.
3. `errdefer` gives the name back. It was the last piece, so the buffer is at 28 again. Without this line it would stay at 33.
4. `largest` takes a slice and no allocator: it only borrows. It returns `?u16`, because an empty slice has no largest value.
5. Three tests check the copy, all failing allocations, and `largest`.

#### 4. Elsewhere

| | Zig | C | Rust | Go |
|---|---|---|---|---|
| Pointer with length | `[]T` | two parameters | `&[T]` | `[]T` |
| Index checked | by mode | no | yes | yes |
| Who frees | you, with `defer` | you | the compiler, by ownership | garbage collector |
| Lifetime checked | no | no | yes, at compile time | not needed |
| Allocator visible | parameter | hidden in `malloc` | usually a global one | no |

**Related**
- [02 Errors and defer](02_types_errors_and_optionals.md) · [04 comptime](04_comptime.md): generic containers
- [C: double and void pointers](../../01_C/01_learning/25_double_and_void_pointers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
