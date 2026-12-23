---
id: cpp-n-17-exceptions-and-error-handling
title: Exceptions and error handling
kind: concept
packages: [NeoDSMBas, NeoConf]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[except], [except.ctor], [except.spec], [except.terminate], [std.exceptions], [optional]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "GCC manual", section: "Code Gen Options", url: "https://gcc.gnu.org/onlinedocs/gcc/Code-Gen-Options.html" }
    - { title: "C++ Core Guidelines", section: "E.2, E.6, E.12-E.16, E.25", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det", symbols: [Det_ErrorSaver] }
status: draft
---

# Cornell Notes

## Topic: Exceptions and error handling

### Cue Column
- What happens between `throw` and the first line of `catch`?
- Why throw by value and catch by `const` reference?
- In which order must the `catch` blocks stand?
- Which errors are *not* exceptions, although they look like it?
- What do the basic and the strong guarantee promise?
- What does `noexcept` do if an exception comes anyway?
- What do you use instead when exceptions are switched off?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant M as main
    participant L as load_config
    participant P as parse_line
    M->>L: call inside try
    L->>P: call
    Note over P: throw std::invalid_argument
    P-->>L: no handler: destroy local objects
    L-->>M: no handler: destroy local objects
    Note over M: catch (const std::exception &e)
```
*This is stack unwinding. The function in the middle contains no error code, and its objects still clean up.*

**An exception separates finding an error from handling it.** `throw` creates an exception object and leaves the function at once. The
program goes up through the callers until a `catch` with a fitting type is found. On the way all local objects are destroyed, which is why
RAII ([note 16](16_raii_and_smart_pointers.md)) and exceptions belong together. If no handler fits, `std::terminate` ends the program; whether the stack is
unwound in that case is open.

```cpp
int percent(int part, int total)
{
    if (total == 0) { throw std::invalid_argument{"total is 0"}; }
    return 100 * part / total;
}
int safe(int part, int total)
{
    try {
        return percent(part, total);
    } catch (const std::invalid_argument &e) {   // the most special type first
        std::cerr << e.what() << '\n';
    } catch (const std::exception &) {           // then the base class
        throw; }                                 // pass the same exception on
    return 0;
}
```

**Rules**
- Throw an object of a class, *by value*. Catch it by `const &`: a copy could be sliced to its base.
- The handlers are tried from top to bottom, and the first that fits wins. A base class before a derived one makes the second unreachable. `catch (...)` takes everything.
- Rethrow with `throw;`, not with `throw e;`, which copies and may slice.

**The standard hierarchy** starts at `std::exception` with the virtual function `what()`:

| Branch | Meaning | Examples |
|---|---|---|
| `std::logic_error` | Could be avoided by the caller | `invalid_argument`, `out_of_range` |
| `std::runtime_error` | Outside the program's control | `range_error`, `system_error` |
| Direct | Language and library | `bad_alloc`, `bad_cast` |

Derive your own types from `std::runtime_error` and pass the text to its constructor. Then every general handler can print it.

**Not an exception:** `1 / 0` with integers, a null pointer, an index outside an array with `[]`. These are *undefined behaviour*, and no `catch` sees them.
Test before, as `percent` does. A floating-point division by zero normally gives infinity.

**Guarantees.** A function can promise different things for the case of an error:

| Guarantee | After an exception |
|---|---|
| Basic | No leak, all objects valid, content may have changed |
| Strong | As if the call had never happened |
| No-throw | It never throws |

The way to the strong guarantee: do the work on a copy, then swap with an operation that cannot fail.

**`noexcept`** promises that nothing comes out. If it does, `std::terminate` is called. Mark move functions and `swap`. Destructors are `noexcept` by
default: an exception that leaves a destructor ends the program. A *constructor* may throw, and it is the only way to report that no
valid object exists.

**What it costs.** With GCC on common targets the normal path is almost free: no test after each call, but tables in flash for the
unwinder. The error path is slow, and its time is hard to bound. A small test program for a Cortex-M4 grew by about 8 KiB of flash when it used one `throw` (GCC 10, `-Os`, newlib-nano), and the exception object
may need the heap. So many embedded projects compile with `-fno-exceptions`; a `throw` in your code is then a compile error, and
library functions that would throw end the program.

**Without exceptions**

| Tool | Holds | Use |
|---|---|---|
| `enum class` + `[[nodiscard]]` | A code | Drivers, C interfaces |
| `std::optional<T>` | Value or nothing | "Not found", no reason needed |
| `std::expected<T, E>` (C++23) | Value or error | Value plus reason |
| `assert` | – | Programming errors, not input errors |

Exceptions are for errors that the *direct* caller usually cannot handle. An expected result, such as "key not in table" or "no byte yet", is not an exception.

#### 2. In the Reference Package
C has no exceptions. Errors are return values (`Std_ReturnType`) and reports: `Det_ReportError` gets four numbers, and the hook `Det_ErrorSaver` keeps the first and the last
([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)).
The report does not leave the function, so the code after it must still behave safely. The word "exception" there means a CPU trap, which ends in a reset
([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)).

#### 3. Worked Example
[errors.cpp](../02_example/17_exceptions_and_error_handling/errors.cpp) reads limits from texts in two styles:

| Input | With exceptions | With `std::optional` |
|---|---|---|
| `"85"` | 85 | 85 |
| `"abc"` | `limit: not a number` | empty |
| `"300"` | `limit: 300 is above 150` | empty |

1. The parser throws `LimitError`, derived from `std::runtime_error`. A local `Trace` object shows that its destructor runs between the `throw` and the `catch`.
2. The second style uses `std::from_chars`, which neither throws nor allocates. The caller has to look at the result, and loses the reason.
3. Nobody can use a value that does not exist: `optional` must be opened with `*` or `value_or(100)`.

#### 4. Elsewhere

| Language | Errors |
|---|---|
| C | Return codes, `errno` ([C note 28](../../01_C/01_learning/28_assert_and_stdlib.md)) |
| Java, Python | Exceptions for nearly everything |
| Go | Second return value `error` |
| Rust | `Result<T, E>` with the operator `?`; `panic!` for bugs |

**Related**
- [16 RAII](16_raii_and_smart_pointers.md) · [12 Copy and swap](12_copy_and_move.md) · [25 C++ on microcontrollers](25_cpp_on_microcontrollers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
