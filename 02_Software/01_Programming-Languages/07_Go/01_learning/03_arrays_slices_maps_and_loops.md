---
id: go-n-03-arrays-slices-maps-and-loops
title: Arrays, slices, maps and loops
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "Go specification", section: "Array types; Slice types; Map types; Slice expressions; Appending to and copying slices; For statements with range clause", url: "https://go.dev/ref/spec" }
    - { title: "The Go Blog", section: "Go Slices: usage and internals", url: "https://go.dev/blog/slices-intro" }
    - { title: "Go 1.22 release notes", section: "Changes to the language", url: "https://go.dev/doc/go1.22" }
  code:
    - { package: configuration_output, path: "_neoout/NvM_Cfg_RequestQueue.h" }
status: draft
---

# Cornell Notes

## Topic: Arrays, slices, maps and loops

### Cue Column
- `[5]int{}`, `[...]int{}`, `[]int{}`: which of them is a slice?
- Which three values are in a slice?
- What is copied when you pass a slice to a function?
- When does `append` change the original array, and when not?
- Why must you write `s = append(s, x)`?
- What does a read of a missing map key return?
- What changed for loop variables in Go 1.22?

### Notes Section

#### 1. Essence

```text
array a   [10][20][30][40][50]        type [5]int, the size is part of the type
               ^
slice s   { pointer, len 2, cap 4 }   s := a[1:3]  sees 20 30
                                      up to cap it could grow over 40 50
```
*An array holds the data. A slice is a small description of a part of an array. Several slices can describe the same data.*

| Written | Is |
|---|---|
| `[5]int{1, 2, 3, 4, 5}` | Array of 5 |
| `[...]int{1, 2, 3}` | Array; the compiler counts: 3 |
| `[]int{1, 2, 3}` | **Slice**; the array behind it has no name |
| `make([]int, 3, 10)` | Slice with length 3 and capacity 10, filled with zeros |
| `var s []int` | `nil` slice, length 0; `append` works on it |

**Arrays are values.** `b := a` copies all elements, and so does a function call. `[4]int` and `[5]int` are different types. Arrays are used for
fixed things such as a check sum of 32 bytes; everything else is a slice.

**Slices share.** Passing a slice copies only pointer, length and capacity. The function can change the *elements*, and the caller sees it. If the
function appends, the caller's length stays as it was. So return the new slice.

**`append` and its trap.** If there is capacity, `append` writes into the existing array, also over elements that another slice sees. If not, it takes a new,
larger array and copies:

```go
a := [5]int{10, 20, 30, 40, 50}
s := a[1:3]            // 20 30, capacity 4
s = append(s, 99)      // capacity is left: a[3] is now 99
t := a[1:3:3]          // the third index limits the capacity to 2
t = append(t, 77)      // no room: new array, a stays unchanged
```

Always assign the result: `s = append(s, x)`. To be independent, copy: `c := slices.Clone(s)` (Go 1.21), or `copy(dst, src)`, which copies as many
elements as the shorter one has.

A small slice of a huge array keeps the whole array in memory. Clone the part if you want to keep it for long.

**Access is checked.** An index outside `len` causes a panic, never a silent access to foreign memory. `s[a:b]` goes from `a` up to `b-1`; both ends can be left
out: `s[:2]`, `s[2:]`.

**Byte slices.** Files and networks deliver `[]byte`. `[]byte("hi")` and `string(b)` convert and copy. A string cannot be changed, a byte slice can.

**Maps** are hash tables:

```go
baud := map[string]int{"uart1": 115200}
baud["uart2"] = 9600
v, ok := baud["uart9"]   // 0, false: a missing key reads as zero
delete(baud, "uart1")
```

Reading a missing key creates nothing; the second result tells whether the key exists. Writing into a `nil` map panics, so use `make` or a literal. The
order of a loop over a map is *not defined* and changes from run to run; sort the keys for stable output. A map is not safe if one goroutine writes while others
use it.

**Loops**

```go
for i, v := range s { fmt.Println(i, v) }   // index and copy of the value
for _, v := range s { fmt.Println(v) }      // only the value
for i := range s { s[i] *= 2 }              // change through the index
```

`v` is a copy: `v *= 2` changes nothing in the slice. Up to Go 1.21 the loop had *one* variable for all rounds, so closures and `&v` all saw the last
value. Since 1.22 each round has its own, if `go.mod` says `go 1.22` or later.

**Ready-made functions** are in the packages `slices` and `maps` (Go 1.21): `slices.Sort`, `slices.Contains`, `slices.Max`, `slices.BinarySearch`.

#### 2. In the Reference Package
No Go, and no arrays that grow: the size of each table is fixed when the code is generated, such as the eight standard slots of the NvM request queue
([NVRAM manager](../../../19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)). A Go slice takes new memory during operation, which is fine for a tool on the PC.

#### 3. Worked Example
[slices.go](../02_example/03_arrays_slices_maps_and_loops/slices.go) follows the array through the two `append` calls:

| Step | `a` | Slice | len, cap |
|---|---|---|---|
| `s := a[1:3]` | `10 20 30 40 50` | `20 30` | 2, 4 |
| `s = append(s, 99)` | `10 20 30 99 50` | `20 30 99` | 3, 4 |
| `t := a[1:3:3]` | unchanged | `20 30` | 2, 2 |
| `t = append(t, 77)` | `10 20 30 99 50` | `20 30 77` | 3, at least 3 |

1. The first `append` overwrites the 40 in the array although nobody wrote to `a`.
2. The capacity of `s` is 4, because from index 1 to the end of the array there are four places.
3. The new capacity in the last row is the library's choice; do not depend on it.
4. A function `double(v []int)` multiplies through the index, and the caller sees `40 60 198`.

#### 4. Elsewhere

| | View on data | Growing array |
|---|---|---|
| C | Pointer and length by hand | `realloc` |
| C++ | `std::span` | `std::vector`, owns its data |
| Rust | `&[T]`; the compiler forbids writing through two views | `Vec<T>` |
| Python | `memoryview`; a list slice is a copy | `list` |

Go uses one type for both jobs. That is short to write, and the reason for the `append` trap.

**Related**
- [02 Types](02_variables_types_and_functions.md) · [07 Structs](07_structs_and_embedding.md) · [08 Pointers and value semantics](08_pointers_and_value_semantics.md)
- [C: flexible array members](../../01_C/01_learning/13_vla_flexible_arrays_and_complex.md)

### Summary Section
(I write this part myself, from memory, after practising.)
