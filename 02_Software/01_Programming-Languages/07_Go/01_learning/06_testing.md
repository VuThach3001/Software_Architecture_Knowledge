---
id: go-n-06-testing
title: Testing
kind: concept
packages: [NeoDSMBas]
sources:
  ref:
    - { title: "Go standard library", section: "Package testing", url: "https://pkg.go.dev/testing" }
    - { title: "Go command documentation", section: "Test packages; Testing flags", url: "https://pkg.go.dev/cmd/go" }
    - { title: "Go documentation", section: "Tutorial: Getting started with fuzzing", url: "https://go.dev/doc/tutorial/fuzz" }
    - { title: "Go standard library", section: "Package math/rand/v2", url: "https://pkg.go.dev/math/rand/v2" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
status: reviewed
---

# Cornell Notes

## Topic: Testing

### Cue Column
- Which three names must fit so that `go test` finds a test?
- What is the difference between `t.Errorf` and `t.Fatalf`?
- What does a table-driven test save?
- How do you test code that writes files?
- How do you test a function that uses random numbers?
- What do `-race`, `-cover` and `-count=1` do?
- What does fuzzing find that a table does not?

### Notes Section

#### 1. Essence

| What | Name and form | Run with |
|---|---|---|
| Test | `func TestClamp(t *testing.T)` in a file `*_test.go` | `go test ./...` |
| Part of a test | `t.Run("above", func(t *testing.T) { … })` | `go test -run TestClamp/above` |
| Benchmark | `func BenchmarkClamp(b *testing.B)` | `go test -bench=.` |
| Fuzz test | `func FuzzParse(f *testing.F)` | `go test -fuzz=FuzzParse` |
| Example | `func ExampleClamp()` with `// Output:` | `go test`; also shown in the documentation |

*Everything is in the standard tool. There is no test framework to choose and no list of tests to maintain.*

![Each row of the table is put into Clamp. The result is compared with the wanted value. All four rows pass.](assets/06_testing-table.svg)
*The loop is written once. A new case is one more line in the table.*

**A test is a function.** Files ending in `_test.go` are compiled only for `go test`. There are no assertion functions: you write an `if` and report the difference:

```go
func TestClamp(t *testing.T) {
	got := Clamp(300, 0, 150)
	if got != 150 {
		t.Errorf("Clamp(300, 0, 150) = %d, want 150", got)
	}
}
```

`t.Errorf` marks the test as failed and *goes on*. `t.Fatalf` also ends this test function; use it when the rest makes no sense, for example after a failed open. The message names
the input, the result and the expected value, so that nobody has to read the code to understand a failure.

**Table-driven tests** are the usual form in Go. New cases are one line each:

```go
tests := []struct {
	name            string
	v, lo, hi, want int
}{
	{"inside", 80, 0, 150, 80},
	{"above", 300, 0, 150, 150},
	{"below", -5, 0, 150, 0},
}
for _, tt := range tests {
	t.Run(tt.name, func(t *testing.T) {
		if got := Clamp(tt.v, tt.lo, tt.hi); got != tt.want {
			t.Errorf("got %d, want %d", got, tt.want)
		}
	})
}
```

Choose cases at the borders: exactly at the limit, one above, empty, `nil`, the largest number. Do not test only what you expect to work.

**Same package or outside?** A test file with `package limit` can reach private functions. With `package limit_test` it sees only the exported ones, as a user does.

**Files.** `t.TempDir()` gives an empty folder that is deleted after the test. The older habit of removing a fixed file name before and after the test breaks when two tests run at
the same time, or when a test stops half way. Fixed input files belong in a folder `testdata`, which the `go` command ignores when it builds.

**Helpers.** A helper function calls `t.Helper()` first; a failure is then reported at the line of the caller. `t.Cleanup(f)` runs `f` at the end.

**Random numbers.** Make the source a parameter. In the product it is random, in the test it has a fixed start value:

```go
func Shuffle(r *rand.Rand, v []int) {      // math/rand/v2, Go 1.22
	r.Shuffle(len(v), func(i, j int) { v[i], v[j] = v[j], v[i] })
}
// in the test: r := rand.New(rand.NewPCG(1, 2))
```

Test properties, not one particular order: the length is the same, and no element is lost. Use the library's `Shuffle`. A hand-made version that swaps each position with `rand.Intn(len(v)-1)` never
picks the last position, does not give all orders the same chance, and panics for one element. For keys and passwords use `crypto/rand`.

**Useful options**

| Option | Effect |
|---|---|
| `-v` | Shows each test |
| `-race` | Finds data races between goroutines while the tests run |
| `-cover` | Percentage of statements that were executed |
| `-count=1` | Ignores the cache; otherwise an unchanged, passed test is not run again |
| `-short` | Tests can ask `testing.Short()` and skip slow parts |

Coverage shows what was *not* tested. It does not prove that the rest is right.

**Benchmarks can measure nothing.** If the result is not used, the compiler may remove the work. A time far below 1 ns per call, as for `BenchmarkClamp` in the example, is a sign of that.
Since Go 1.24 the loop `for b.Loop() { Clamp(300, 0, 150) }` keeps the call and its arguments alive.

**Fuzzing** (Go 1.18) changes inputs automatically and keeps those that reach new code. It looks for panics and for broken rules such as "decode(encode(x)) is x".
It is made for parsers of frames, files and commands. An input that fails is stored in `testdata/fuzz` and is a normal test case from then on.

#### 2. In the Reference Package
These notes record no unit tests inside the package. A related idea is checking at run time: during development, modules report a wrong parameter to `Det_ReportError`
([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)). Such a check
only finds what happens to occur; a test chooses its cases. A tool in Go that decodes frames can be tested on the PC without any target.

#### 3. Worked Example
[limit.go](../02_example/06_testing/limit.go) and [limit_test.go](../02_example/06_testing/limit_test.go) form a small module. `go test -v` reports these tests as passed:

| Test | Checks |
|---|---|
| `TestClamp/inside`, `/above`, `/below`, `/at_limit` | A table with four rows |
| `TestShuffle` | Length and content after shuffling with a fixed start value; also a slice with one element |
| `TestSave` | A file in `t.TempDir()` is written and read back |

1. Change `>` to `>=` in `Clamp`: all tests still pass, because the result at the limit is the same. That is a change without effect, not a gap in the tests.
2. Change `hi` to `hi - 1` in the `return`: `above` fails and prints both numbers.

#### 4. Elsewhere

| Language | Usual tool |
|---|---|
| C | Unity, CMocka; a test runner must be written or generated |
| C++ | GoogleTest, Catch2 |
| Rust | `#[test]` and `cargo test`, also built in |
| Python | `pytest`, with `parametrize` for tables |

**Related**
- [04 Interfaces for fakes](04_methods_and_interfaces.md) · [05 Errors and files](05_errors_and_files.md) · [09 Goroutines and the race detector](09_goroutines_and_channels.md)

### Summary Section
(I write this part myself, from memory, after practising.)
