---
id: go-n-07-structs-and-embedding
title: Structs and embedding
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "Go specification", section: "Struct types; Composite literals; Selectors; Comparison operators; Size and alignment guarantees", url: "https://go.dev/ref/spec" }
    - { title: "Effective Go", section: "Embedding", url: "https://go.dev/doc/effective_go" }
    - { title: "Go 1.27 release notes", section: "Changes to the language", url: "https://go.dev/doc/go1.27" }
    - { title: "Go standard library", section: "Package encoding/binary", url: "https://pkg.go.dev/encoding/binary" }
  code:
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
status: draft
---

# Cornell Notes

## Topic: Structs and embedding

### Cue Column
- Why are field names in a struct literal safer than the order?
- Which values do fields have that you do not mention?
- What is the difference between a normal field and an embedded one?
- Is embedding inheritance?
- When can two structs be compared with `==`?
- What are the tags behind a field for?
- How do you turn a struct into the bytes of a frame?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Sensor<br/>Device (embedded)<br/>Unit string<br/>offset int"] -->|contains| D["Device<br/>Name string<br/>Port int<br/>func Label() string"]
    U["s.Name, s.Label()"] -.->|"short for s.Device.Name, s.Device.Label()"| D
```
*Embedding is a field without a name. Its fields and methods can be used as if they belonged to the outer struct.*

**Defining and creating**

```go
type Device struct {
	Name string
	Port int
}

a := Device{Name: "ntc1", Port: 3} // with names: order does not matter
b := Device{Name: "ntc2"}          // Port is 0
var c Device                       // all zero values, ready to use
```

`Device{"ntc1", 3}` without names is allowed, but breaks when a field is added, and swaps two fields of the same type silently if somebody changes their order. Use names, always for types from another
package. Design types so that the zero value is useful: a `bytes.Buffer` or a `sync.Mutex` needs no constructor. If something must be set, write a function `NewDevice(…)`; that is only a convention, not a language feature.

**Access** uses a dot, also through a pointer: `p.Port` means `(*p).Port`. `a.Port = 4` changes the field. `fmt.Printf("%+v", a)` prints with field names.

**A struct is a value.** `d := a` copies all fields. A slice or map inside is copied as a description only, so both structs then share its elements
([note 08](08_pointers_and_value_semantics.md)).

**Nested or embedded?**

```go
type Sensor struct {
	Device        // embedded: only the type
	Unit   string
	offset int    // small letter: private to the package
}

s := Sensor{Device: Device{Name: "ntc1"}, Unit: "°C"}
s.Name = "ntc9"   // instead of s.Device.Name
```

Up to Go 1.26 the inner struct has to be written with its type name in the literal; the short form works only for access. Since Go 1.27 `Sensor{Name: "ntc1", Unit: "°C"}` is
allowed as well, if `go.mod` says `go 1.27` or later. The methods of `Device` are *promoted*: `s.Label()` works, and `Sensor` also fits
interfaces that need `Label`.

**It is not inheritance.** `Sensor` *has* a `Device`. A function with a parameter `Device` does not accept a `Sensor`; pass `s.Device`. If `Label` calls another method, it calls that of
`Device`, even if `Sensor` has a method with the same name. An outer name hides an inner one. Two embedded types with the same name at the same depth are
an error only when you use this name. A common use is embedding an interface or a `sync.Mutex`; note that an embedded mutex also makes `Lock` public.

**Comparison.** `==` compares all fields. It compiles only if every field can be compared: numbers, strings, pointers, arrays, but not slices, maps or
functions. A comparable struct can be the key of a map: `map[CanID]Handler`. For the others use `reflect.DeepEqual` or an own method.

**Tags** are texts for other packages, read at run time:

```go
type Limits struct {
	Max  int    `json:"max"`
	Note string `json:"note,omitempty"` // left out if empty
}
```

`encoding/json` sees only exported fields. A small letter at the start is the most frequent reason for an empty JSON object.

**Memory and frames.** The compiler adds padding, so the order of fields matters for size: `uint8, uint32, uint8` needs 12 bytes, `uint32, uint8, uint8` needs 8. Never send the memory of a struct
as it is. Write each field in a defined order:

```go
buf := binary.BigEndian.AppendUint16(nil, id)
buf = append(buf, length)
buf = binary.BigEndian.AppendUint32(buf, time)
```

This code gives the same bytes on every CPU. `binary.Read` and `binary.Write` do it for a whole struct of fixed-size fields, more slowly.

**Empty struct.** `struct{}` needs no memory. `map[string]struct{}` is a set, and `chan struct{}` a pure signal.

#### 2. In the Reference Package
C structures play the same part there: configuration is a set of generated tables, and an index chooses the row, as in `_neoout/PduR_PBcfg.c`
([PDU Router](../../../19_AUTOSAR/08_Communication-Stack/01_learning/03_pdu_router.md)). A Go tool that reads or checks such data would
describe one row as a struct with names.

#### 3. Worked Example
[frame.go](../02_example/07_structs_and_embedding/frame.go) prints:

```text
{Device:{Name:ntc1 Port:0} Unit:°C offset:3}
label: ntc1@0
json : {"name":"ntc1","unit":"°C"}
frame: 03 01 08 00 00 03 E8
sizes: 12 and 8 bytes
```

1. *JSON:* the fields of the embedded `Device` appear at the same level. `Port` is 0 and has `omitempty`, `offset` is private: both are missing.
2. *Frame:* id `0x0301` as two bytes, length 8, time 1000 = `0x3E8` as four bytes, highest byte first: 7 bytes in total. The struct in memory would have 8.
3. *Sizes:* the same three fields in two orders.

#### 4. Elsewhere

| Language | Reuse of a type inside another |
|---|---|
| C | A `struct` as first member; access with its name |
| C++ | Inheritance or member |
| Rust | Member only; behaviour through traits |
| Python | Inheritance; `@dataclass` for pure data |

**Related**
- [03 Slices and maps](03_arrays_slices_maps_and_loops.md) · [04 Methods](04_methods_and_interfaces.md) · [08 Pointers](08_pointers_and_value_semantics.md)
- [C: packing data and bit-fields](../../01_C/01_learning/15_packing_data_and_bit_fields.md)

### Summary Section
(I write this part myself, from memory, after practising.)
