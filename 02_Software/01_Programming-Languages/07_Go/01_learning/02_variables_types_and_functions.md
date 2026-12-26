---
id: go-n-02-variables-types-and-functions
title: Variables, types and functions
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "Go specification", section: "Types; Constants; Variables; Declarations and scope; Conversions; Integer overflow; Statements; Defer statements", url: "https://go.dev/ref/spec" }
    - { title: "Effective Go", section: "Control structures; Functions; Constants", url: "https://go.dev/doc/effective_go" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Platform_Types.h] }
status: reviewed
---

# Cornell Notes

## Topic: Variables, types and functions

### Cue Column
- When do you write `var`, and when `:=`?
- Which value does a variable have if you give none?
- Why does `var f float64 = i` not compile for an `int` i?
- What happens when an integer overflows?
- What is the difference between a byte, a rune and a character?
- In which order do deferred calls run, and when are their arguments evaluated?
- How can `:=` create a second variable by mistake?

### Notes Section

#### 1. Essence

| Type | Meaning | Zero value |
|---|---|---|
| `bool` | `true`, `false` | `false` |
| `int`, `uint` | 32 or 64 bits, depending on the target | `0` |
| `int8` … `int64`, `uint8` … `uint64` | Exact width; `byte` is another name for `uint8` | `0` |
| `float32`, `float64` | IEEE 754 | `0` |
| `string` | Immutable sequence of bytes, usually UTF-8 | `""` |
| `rune` | Another name for `int32`: one Unicode code point | `0` |
| Pointer, slice, map, channel, function, interface | See the following notes | `nil` |

*Every variable has a value from the start. There is no "uninitialised" in Go.*

![The text 21 degree C is stored as five bytes, because the degree sign needs two. len counts bytes, a loop with range delivers characters.](assets/02_variables_types_and_functions-bytes-and-runes.svg)
*`len` and `[]` work on bytes, `range` works on characters. With pure ASCII text you do not see the difference.*

**Declaring**

```go
var limit int = 85     // everything written out
var name = "engine"    // type from the value
var count int          // zero value: 0
speed := 1200          // short form, only inside functions
```

All four are static: the type is fixed while compiling and never changes. `count = "ten"` is a compile error. At package level each
statement begins with a keyword, so `:=` is not allowed there.

**The trap of `:=`.** It declares *at least one* new variable and assigns to the others, but only to those of the *same* block. In an inner block all are new:

```go
func load() error {
	var err error
	if ready() {
		_, err := fetch()       // a new err; the outer one stays nil
		fmt.Println(err)
	}
	return err                  // always nil
}
```

Write `_, err = fetch()` with a plain `=` to use the outer variable.

**No silent conversion.** `int` and `int32` are different types, even where both have 32 bits. Write `float64(i)`, `uint8(x)`. A conversion to a
smaller integer cuts off the upper bits. Overflow is defined: unsigned values and signed values wrap around. There is no undefined behaviour as in
C, but also no error message.

**Constants** have no size as long as they have no type: `const kib = 1 << 10` fits every numeric type that can hold it. `iota` counts lines and makes enumerations:

```go
type State int

const (
	Off State = iota // 0
	Starting         // 1
	Running          // 2
)
```

This is not a closed set: `State(7)` compiles.

**Strings** contain bytes. `len("°C")` is 3, because the degree sign needs two bytes in UTF-8. `s[0]` is a byte. A loop with `range` steps through runes.
Strings cannot be changed; build long ones with a `strings.Builder`.

**Control flow.** There are no brackets around conditions, but braces are required. `for` is the only loop: `for i := 0; i < 5; i++`, `for x < 10`, `for { }`, and since Go 1.22 `for i := range 5`.
`if v, err := read(); err == nil { }` limits a variable to the `if`. In a `switch` each case ends by itself; `fallthrough` must be written. A `switch` without a
value replaces a chain of `if … else`.

**Functions** can return several values:

```go
func divide(a, b int) (int, error) {
	if b == 0 {
		return 0, errors.New("divide by zero")
	}
	return a / b, nil
}
```

The caller takes both: `q, err := divide(10, 2)`. Use `_` for a value you do not need. Without the test for zero, an integer division by zero causes
a *panic*, which ends the program. Functions are values: they can be stored, passed and written without a name as closures, which keep the variables
they use.

**`defer`** runs a call when the function returns, on every path. Deferred calls run in reverse order; their *arguments* are evaluated at the `defer` line.
Typical use: `defer f.Close()` directly after a successful open. In a long loop they pile up, because they wait for the end of the function, not of the block.

#### 2. In the Reference Package
No Go is recorded there. The C code has the same wish for types of known width and gets them from the AUTOSAR header `Platform_Types.h`
([C: fixed-width and platform types](../../01_C/01_learning/01_fixed_width_and_platform_types.md)). In Go they are part of the language.

#### 3. Worked Example
[basics.go](../02_example/02_variables_types_and_functions/basics.go) prints:

```text
zero values: 0 "" false
uint8 200 + 100 = 44
"21°C": 5 bytes, 4 runes
state Running
deferred: 3 2 1
```

1. *Overflow:* 200 + 100 = 300, and 300 − 256 = 44.
2. *Text:* `2`, `1`, `C` need one byte each, `°` needs two: 5 bytes, but 4 code points.
3. *Name of a state:* the type `State` has a method `String()`, and `fmt.Println` uses it ([note 04](04_methods_and_interfaces.md)).
4. *Order:* the loop defers 1, 2, 3; they run from the last to the first.

#### 4. Elsewhere

| | C | C++ | Go | Python |
|---|---|---|---|---|
| Local variable without a value | Undefined to read | Undefined to read | Zero value | Not possible |
| `int` to `double` | Silent | Silent | Written conversion | Automatic |
| Signed overflow | Undefined | Undefined | Wraps | Grows |
| Several results | Pointer or `struct` | `struct`, `tuple` | In the language | `tuple` |

**Related**
- [01 Packages](01_toolchain_packages_and_modules.md) · [03 Slices and loops](03_arrays_slices_maps_and_loops.md) · [05 Errors and files](05_errors_and_files.md)

### Summary Section
(I write this part myself, from memory, after practising.)
