---
id: go-n-08-pointers-and-value-semantics
title: Pointers and value semantics
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "Go specification", section: "Pointer types; Address operators; Calls; Method values; Allocation", url: "https://go.dev/ref/spec" }
    - { title: "Go FAQ", section: "Pointers and Allocation", url: "https://go.dev/doc/faq" }
    - { title: "Go code review comments", section: "Receiver Type; Pass Values; Copying", url: "https://go.dev/wiki/CodeReviewComments" }
    - { title: "Go documentation", section: "A Guide to the Go Garbage Collector", url: "https://go.dev/doc/gc-guide" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Compiler.h, P2VAR] }
status: reviewed
---

# Cornell Notes

## Topic: Pointers and value semantics

### Cue Column
- What does a function get when you pass a struct?
- Why can a function change the elements of a slice without a pointer?
- When does a method need a pointer receiver?
- Why may a function return the address of a local variable?
- What decides whether a variable is on the stack or on the heap?
- What can a Go pointer not do that a C pointer can?
- When is a pointer slower than a copy?

### Notes Section

#### 1. Essence

| Type | What a copy contains | Does the callee change the caller's data? |
|---|---|---|
| Number, `bool`, array, `struct` | The whole value | No |
| `string` | Address and length | No, strings cannot be changed |
| Pointer | The address | Yes |
| Slice | Address, length, capacity | Elements yes, length no |
| Map, channel | A reference to the inner structure | Yes |
| Interface | Type and a reference to the value | Only through a pointer or map inside |

*Go always passes by value. The question is only what the value is.*

![byValue gets a copy of the struct. Its number is separate, but the slice in the copy points to the same array. byPointer changes the original.](assets/08_pointers_and_value_semantics-copy.svg)
*A copied slice still leads to the same array. That is why `byValue` changes the name but not the limit.*

**Two operators.** `&x` gives the address of `x`, `*p` the variable behind `p`. In a declaration `*T` is the type "pointer to `T`".

```go
func reset(c Config)     { c.Limit = 0 }  // changes the copy: no effect outside
func resetPtr(c *Config) { c.Limit = 0 }  // changes the original
```

For `c.Limit` through a pointer no `->` is needed. The zero value of a pointer is `nil`, and `*p` on `nil` panics.

**What a Go pointer cannot do:** no arithmetic (`p++` does not compile), no conversion between unrelated types, no address of a map element, and no pointer to memory that is already released. Only the package
`unsafe` opens these doors.

**A method with a pointer receiver** is needed when it changes the object, or when the object must not be copied, such as one with a `sync.Mutex`. For large structs it also saves the copy.
Small, unchanging values take a value receiver. Do not mix both kinds for one type. The call is comfortable: for a variable `c`, `c.Reset()` is short for `(&c).Reset()`. This works only for things that
have an address, so not for a map element or the result of a function.

**Slices look like an exception, but are not.** The slice header is copied, and both headers point to the same array:

```go
func update(names []string) {
	names[0] = "changed"            // visible outside
	names = append(names, "new")    // not visible outside
}
```

The same is true for a slice *inside* a struct that is passed by value. "Reference type" is a common word for this, but the specification does not use it; think of the header.

**Stack or heap is the compiler's choice.** This is correct Go:

```go
func NewConfig() *Config {
	c := Config{Limit: 85}
	return &c        // fine: c lives as long as somebody needs it
}
```

The compiler sees that the address leaves the function and puts `c` on the heap (*escape analysis*). `go build -gcflags=-m` prints its decisions. `new(T)` and `&T{}` do not mean "heap", and `var x T` does not mean
"stack". Correctness never depends on it, only speed.

**The garbage collector** frees heap memory that nobody can reach. It runs mostly at the same time as the program and stops it only for short moments. A "leak" is still possible: a global map that only grows, or a
goroutine that waits for ever and holds its data. For files and connections the collector is no help; close them with `defer`.

**Pointer or copy?** A copy of a small struct is a few machine instructions. A pointer may force the value onto the heap, which costs an allocation and later the collector's time. So the
rule is:
- *Meaning first:* must the callee change it, or must there be only one? Then a pointer.
- *Size second:* several hundred bytes, or a hot path that you have measured.
- *"May be missing":* a pointer can be `nil`; often a second result `ok` is clearer.

#### 2. In the Reference Package
In C the caller sees the `&` and the programmer is responsible for the lifetime. The compiler abstraction there even writes the kind of a pointer as a macro, `P2VAR`, which on this flat 32-bit target adds
nothing to the type ([C: macro layers](../../01_C/01_learning/04_macro_layers_and_compiler_abstraction.md)). Go removes the lifetime question with a garbage collector, and so
gives up the fixed timing that an ECU needs.

#### 3. Worked Example
[values.go](../02_example/08_pointers_and_value_semantics/values.go) calls three functions with the same struct `{Limit: 85, Names: [a b]}`:

```text
start        : {85 [a b]}
by value     : {85 [X b]}
by pointer   : {0 [X b]}
append inside: {0 [X b]}
two configs  : 85 and 90
```

1. *By value:* the function sets `Limit` to 99 and `Names[0]` to `X`. The number stays 85 outside, but the text changes, because the copied header points to the same array.
2. *By pointer:* `Limit` becomes 0.
3. *`append` inside:* a function gets only the slice and appends. The caller's length is still 2.
4. *Two configs:* `NewConfig` returns the address of a local variable twice; these are two different variables.

#### 4. Elsewhere

| Language | Parameters | Lifetime |
|---|---|---|
| C | Always by value; pointers by hand | By hand |
| C++ | By value or by reference (`&`) | RAII, smart pointers |
| Rust | Move, copy or borrow, visible at the call | Checked by the compiler |
| Python, Java | A copy of the reference to the object | Garbage collector |

**Related**
- [03 Slices](03_arrays_slices_maps_and_loops.md) · [04 Method sets](04_methods_and_interfaces.md) · [07 Structs](07_structs_and_embedding.md) · [09 Sharing between goroutines](09_goroutines_and_channels.md)
- [C: stack, heap and lifetime](../../01_C/01_learning/11_stack_heap_and_lifetime.md)

### Summary Section
(I write this part myself, from memory, after practising.)
