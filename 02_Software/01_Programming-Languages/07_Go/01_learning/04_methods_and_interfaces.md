---
id: go-n-04-methods-and-interfaces
title: Own types, methods and interfaces
kind: concept
packages: [NeoOs]
sources:
  ref:
    - { title: "Go specification", section: "Type definitions; Method declarations; Method sets; Interface types; Type assertions; Type switches; Type parameter declarations", url: "https://go.dev/ref/spec" }
    - { title: "Effective Go", section: "Methods; Interfaces and other types", url: "https://go.dev/doc/effective_go" }
    - { title: "Go FAQ", section: "Why is my nil error value not equal to nil?", url: "https://go.dev/doc/faq" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c", symbols: [Os_Cbk_Set_SystemTimer] }
status: reviewed
---

# Cornell Notes

## Topic: Own types, methods and interfaces

### Cue Column
- What does `type Celsius float64` create?
- What is a receiver?
- For which types can you write methods, and for which not?
- How does a type say that it implements an interface?
- Which methods does a value `T` have, and which only a pointer `*T`?
- How can an interface that holds a nil pointer be different from `nil`?
- Why should interfaces be small, and who should define them?

### Notes Section

#### 1. Essence

![The variable s of the interface type Sensor holds a type and a value. The call s.Read goes to the method of the type that is inside. A type without the method is refused by the compiler.](assets/04_methods_and_interfaces-dispatch.svg)
*No type names the interface. If the methods are there, it fits. So you can write an interface for a type that somebody else has made.*

**Own types.** `type Celsius float64` creates a *new* type with the same memory layout. `Celsius` and `float64` do not mix without a written conversion, so units
are checked by the compiler. Every kind of type can be the base: a number, a slice, a function, a `struct`.

**Methods** are functions with a *receiver* in front of the name:

```go
type Samples []int

func (s Samples) Max() int {
	m := s[0]
	for _, v := range s {
		if v > m {
			m = v
		}
	}
	return m
}
```

The call is `data.Max()`. The receiver is an ordinary parameter with a short name of one or two letters; Go has no `this`. You can write methods only
for types that are defined *in the same package*. For `int` or a type from another package, define your own type first. There are no classes: data and
methods stand side by side, and there is no inheritance.

**Value or pointer receiver?** `func (s Samples)` works on a copy, `func (c *Counter)` on the original
([note 08](08_pointers_and_value_semantics.md)). The *method set* follows from it:

| Variable of type | Methods it brings to an interface |
|---|---|
| `T` | Those with receiver `T` |
| `*T` | Those with receiver `T` and `*T` |

So if `Read` has a pointer receiver, `var s Sensor = Adc{}` does not compile, but `= &Adc{}` does.

**Interfaces** list methods. A type implements them without saying so:

```go
type Sensor interface {
	Read() (int, error)
}
```

Good interfaces are small; many in the standard library have one method: `io.Reader`, `io.Writer`, `error`, `fmt.Stringer`. Define an interface where it is
*used*, not where the type is made. A common rule: accept interfaces, return concrete types.

**`fmt.Stringer`** is the first one you will write: a type with `String() string` prints itself in `fmt.Println`. Do not call `fmt.Sprint(x)` on the same value inside
`String()`, because it would call itself for ever.

**What an interface value is:** a pair of *type* and *value*. The call goes through a table, similar to a virtual function in C++. From this follows a famous trap:

```go
func check() error {
	var e *MyError          // nil pointer
	return e                // the interface holds (*MyError, nil)
}
// check() == nil is false
```

An interface is only equal to `nil` if type *and* value are missing. Return the word `nil` itself when there is no error.

**Back to the concrete type**

```go
if a, ok := s.(*Adc); ok { a.Calibrate() }   // type assertion
switch v := x.(type) {                        // type switch
case int:
	fmt.Println("number", v)
case fmt.Stringer:
	fmt.Println("text", v.String())
}
```

Without the second result `ok`, a wrong assertion panics. `any` is another name for the empty interface `interface{}`: everything fits, and the compiler
can no longer help. Use it rarely.

**Generics** (Go 1.18) are for the same algorithm over many types: `func Max[T cmp.Ordered](a, b T) T`. Interfaces are for different behaviour behind the same call.

#### 2. In the Reference Package
C connects by name there: the OS calls `Os_Cbk_Set_SystemTimer`, and the OS shell provides a function of this name
([C: function pointers and callbacks](../../01_C/01_learning/26_function_pointers_and_callbacks.md)). As with a Go interface, the provider does not
refer to the caller. The difference is the time: the linker connects them once, while a Go interface can hold another type in each call.

#### 3. Worked Example
[sensor.go](../02_example/04_methods_and_interfaces/sensor.go) calculates an average from any `Sensor` and prints:

```text
average of adc: 21.5°C
average of broken: read 1: no signal
max of [3 9 4] is 9
```

1. `*Adc` returns raw values 860, 861, 859, 860; their average is 860. With 40 steps per degree that is 21.5 °C.
2. The type `Celsius` has a `String()` method with one digit after the point, so the unit appears without extra code at the print.
3. `broken` is a function turned into a `Sensor` by a small type `ReadFunc` with a `Read` method. It needs no `struct` for a test.
4. `Samples` shows methods on a slice type.

#### 4. Elsewhere

| Language | Interface | Connection |
|---|---|---|
| C++ | Class with pure virtual functions | Named in the class; concepts check a template by its use |
| Java, C# | `interface` | Named in the class |
| Rust | `trait` | `impl Trait for Type`, may be written later |
| Python | Any object with the method, or `Protocol` | Looked up at run time |

**Related**
- [07 Structs and embedding](07_structs_and_embedding.md) · [08 Pointers](08_pointers_and_value_semantics.md) · [05 The interface error](05_errors_and_files.md) · [06 Testing with fakes](06_testing.md)

### Summary Section
(I write this part myself, from memory, after practising.)
