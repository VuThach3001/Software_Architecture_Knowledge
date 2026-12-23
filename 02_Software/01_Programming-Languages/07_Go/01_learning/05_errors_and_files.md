---
id: go-n-05-errors-and-files
title: Errors and files
kind: concept
packages: [NeoDSMBas]
sources:
  ref:
    - { title: "Go specification", section: "Errors; Handling panics; Run-time panics", url: "https://go.dev/ref/spec" }
    - { title: "Go standard library", section: "Package errors", url: "https://pkg.go.dev/errors" }
    - { title: "Go standard library", section: "Package os: ReadFile, WriteFile, OpenFile", url: "https://pkg.go.dev/os" }
    - { title: "Go standard library", section: "Package bufio: Scanner", url: "https://pkg.go.dev/bufio" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
status: draft
---

# Cornell Notes

## Topic: Errors and files

### Cue Column
- What is an `error` in Go?
- What must you not use if `err != nil`?
- What does `%w` do that `%v` does not?
- When do you use `errors.Is`, and when `errors.As`?
- When is `panic` right?
- `os.ReadFile` or a `bufio.Scanner`: what decides?
- Why is the error of `Close` important after writing?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["os.ReadFile<br/>file does not exist"] -->|"return err"| B["loadLimits<br/>adds the context: load limits: ..."]
    B -->|"return fmt.Errorf(... %w, err)"| C["main<br/>decides: errors.Is(err, fs.ErrNotExist)"]
    C -->|yes| D["use default values"]
    C -->|no| E["log and exit 1"]
```
*An error is a value that travels up by `return`. Each level adds what it knows, and one level decides.*

**`error` is an interface** with one method, `Error() string`. By convention it is the *last* result, and `nil` means success:

```go
data, err := os.ReadFile("limits.txt")
if err != nil {
	return nil, fmt.Errorf("load limits: %w", err)
}
```

Test at once. If `err` is not `nil`, do not trust the other results. The compiler complains about an unused *variable*, but not
about a result that you ignore completely, as in `os.Remove(name)`. `go vet` is silent here too: it reports unused results only for a few functions such as `errors.New`. Linters such as `errcheck` find the rest.

**Wrapping.** `%w` puts the original error inside the new one, so that a caller can find it. `%v` only copies its text. Write the message without a capital
letter and without a full stop, because it will stand in the middle of a longer one: `load limits: open limits.txt: no such file or directory`.

| Question | Tool |
|---|---|
| Is this *particular* error inside? | `errors.Is(err, fs.ErrNotExist)` |
| Is an error of this *type* inside? I need its fields | `var pe *fs.PathError; errors.As(err, &pe)` |
| Create a fixed error | `var ErrRange = errors.New("value out of range")` |
| Several errors at once | `errors.Join(e1, e2)` (Go 1.20) |

Compare with `errors.Is`, not with `==`, which fails for a wrapped error. Never compare texts.

**Handle an error once.** Either return it with context, or log it and continue. Doing both gives the same message several times.

**`panic`** is for bugs: an index outside the range, a `nil` map write, a state that cannot exist. It ends the program after running the
deferred calls. `recover()` in a deferred function can stop it, for example so that one bad request does not end a server. It is not a replacement for
exceptions. `log.Fatal` and `os.Exit` end at once *without* deferred calls; use them only in `main`.

**Whole files.** For small files:

```go
err := os.WriteFile("limits.txt", []byte("85\n90\n"), 0o644)
```

`0o644` are Unix rights for a new file: the owner can write, all others only read. The older package `ioutil` with the same functions is deprecated since Go 1.16.

**Line by line.** For large files, and for every `io.Reader` such as a serial port or a network connection:

```go
func sum(r io.Reader) (int, error) {
	total := 0
	sc := bufio.NewScanner(r)
	for sc.Scan() {
		v, err := strconv.Atoi(strings.TrimSpace(sc.Text()))
		if err != nil {
			return 0, fmt.Errorf("parse %q: %w", sc.Text(), err)
		}
		total += v
	}
	return total, sc.Err()   // the loop also ends on a read error
}
```

A Scanner refuses lines longer than 64 KiB unless you give it a larger buffer. Calling `f.Read(buf)` directly is a source of errors: it
may deliver *fewer* bytes than the buffer holds, and a file longer than the buffer is cut. Use `io.ReadAll` or a loop.

**Open, defer, close.** After `f, err := os.Open(name)` and the test of `err` comes `defer f.Close()`. When *writing*, test the error of `Close` too, because the last data may be
written only then. To be safe against a crash, write a temporary file and rename it.

**Text and slices.** `strings.Join(cards, ",")` makes one string, `strings.Split(s, ",")` takes it apart. Both must use the *same* separator: joined with
`", "` and split with `","`, each part starts with a space. For real data use `encoding/csv` or `encoding/json`, which handle quotes and separators inside values.

#### 2. In the Reference Package
C uses the same principle, a returned status, but without a chain: `Std_ReturnType` tells only success or failure, and details go sideways as numbers to `Det_ReportError`
([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)). In Go the
text with the full path of the error travels to the place that decides.

#### 3. Worked Example
[limits.go](../02_example/05_errors_and_files/limits.go) writes, reads and misreads a file in a temporary folder. It prints:

```text
sum of 85, 90, 95: 270
bad line: load limits: parse "9O": invalid syntax
missing file: use defaults
```

1. The file contains three lines; 85 + 90 + 95 = 270.
2. In the second file one line is `9O` with the letter O. `strconv.Atoi` returns a `*strconv.NumError`; `errors.As` takes out its inner reason, `invalid syntax`.
3. For the missing file `errors.Is(err, fs.ErrNotExist)` is true although two functions have wrapped the error.
4. `os.MkdirTemp` and `defer os.RemoveAll(dir)` leave nothing behind.

#### 4. Elsewhere

| Language | Error path |
|---|---|
| C | Return code and `errno` ([C note 28](../../01_C/01_learning/28_assert_and_stdlib.md)) |
| C++ | Exceptions, `std::optional`, `std::expected` |
| Rust | `Result<T, E>`; the operator `?` is a short form of "if error, return" |
| Python, Java | Exceptions |

**Related**
- [02 Several results](02_variables_types_and_functions.md) · [04 Interfaces](04_methods_and_interfaces.md) · [06 Testing](06_testing.md)
- [C: character and string I/O](../../01_C/01_learning/18_character_and_string_io.md)

### Summary Section
(I write this part myself, from memory, after practising.)
