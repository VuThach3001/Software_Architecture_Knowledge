---
id: c-n-28-assert-and-stdlib
title: Assertions and the general utilities of stdlib.h
kind: concept
packages: [NeoDSMBas, NeoConf]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "5.1.2.2.3, 6.7.10, 7.2, 7.22", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "MISRA C:2012", section: "Dir 4.7, Rules 21.3, 21.7, 21.8, 21.9" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det", symbols: [Det_ErrorSaver] }
status: reviewed
---

# Cornell Notes

## Topic: Assertions and the general utilities of stdlib.h

### Cue Column
- Which errors belong in an `assert`, and which need normal error handling?
- What does `NDEBUG` do, and why must an assertion have no side effect?
- What happens at `exit`, `_Exit` and `abort`?
- Why is `strtol` better than `atoi`, and which three checks does it need?
- What does a comparison function for `qsort` have to guarantee?
- For what is `rand` good enough, and for what not?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    Q{"What went wrong?"}
    Q -->|"known at compile time:<br/>size, range of a type"| S["_Static_assert"]
    Q -->|"the program itself is wrong:<br/>broken promise of a caller"| A["assert"]
    Q -->|"the world is different:<br/>bad input, missing file, timeout"| E["return an error,<br/>handle it"]
```
*An assertion documents what must be true. If it can be false in a correct program, it is not an assertion.*

**`assert(expr)`** does nothing if `expr` is true. Otherwise it prints the expression, file, line and function to `stderr` and calls
`abort`. If `NDEBUG` is defined where `<assert.h>` is included, the macro becomes empty and `expr` is *not evaluated* (7.2):

```c
assert(queue_push(&q, item) == 0);     /* wrong: no push with NDEBUG */

int err = queue_push(&q, item);
assert(err == 0);                      /* right */
(void)err;                             /* no "unused" warning */
```

![An assert with a side effect works in the debug build. With NDEBUG the push is never executed.](assets/28_assert_and_stdlib-ndebug.svg)
*The release build loses the push together with the check. Work never belongs inside an `assert`.*

`_Static_assert(sizeof(Frame) == 8, "layout");` (macro `static_assert`) costs nothing at run time and cannot be forgotten in a test.
Use it whenever the compiler knows the answer.

**Ending a program**

| Call | `atexit` functions | Streams flushed | Use |
|---|---|---|---|
| `return` from `main`, `exit(n)` | Yes, last registered first | Yes | Normal end |
| `_Exit(n)` | No | Not guaranteed | Leave at once |
| `abort()` | No | Not guaranteed | Bug found; raises `SIGABRT`, often with a core file |

At least 32 `atexit` registrations are possible. Since C99, reaching the end of `main` without a `return` means status 0.

**Text to number.** `atoi("abc")` returns 0, the same as `atoi("0")`, and a value that does not fit is undefined behaviour (7.22.1). `strtol` reports
both, but only if you ask:

1. `end == text`: no digits found.
2. `*end != '\0'`: something follows the number.
3. `errno == ERANGE`: too large for `long`. Set `errno = 0` before the call. For an `int`, compare with `INT_MIN` and `INT_MAX` too.

**`qsort` and `bsearch`** work on any array through `void *`, the number of elements, their size and a comparison function.

- The name is history: the standard promises neither the quicksort algorithm nor a run time.
- The sort is not *stable*: equal elements may change their order. Add a second key if it matters.
- The comparison must be consistent. `return a - b;` overflows for large values; `(a > b) - (a < b)` does not.
- `bsearch` needs an array sorted with the same comparison.

**`rand`** gives a repeatable sequence; `srand` selects it, once per program. That is fine for a simple test.

- `RAND_MAX` may be only 32,767, and `rand() % n` prefers small results.
- It has one hidden state, so it need not be safe with threads.
- Never use it for keys, seeds or tokens: the sequence can be predicted. Use the generator of the operating system or a hardware one.

**The rest in short.** `getenv` returns a pointer that you must not modify; a later call may overwrite the text. `system` runs a shell: never build its command from foreign
input. `abs(INT_MIN)` is undefined. `malloc` and `free` are in [11](11_stack_heap_and_lifetime.md).

**Embedded view.** There is no operating system to return to, so `exit` often ends in an endless loop, and `assert` needs a project version: store
file or module id and line, then reset or stop for the debugger. `__FILE__` strings cost flash. Decide early whether assertions stay in the
series software. If they do, define the reaction; if not, test the build *without* them.

#### 2. In the Reference Package
The task of `assert` is done by the Default Error Tracer (Det). Modules report a broken precondition with `Det_ReportError` and four numbers instead of
a text: module, instance, API and error. A switch per module removes the checks at compile time, as `NDEBUG` does for a file.

One difference is important: do not count on a stop. Det stores the report in a buffer and calls the configured hooks. The standard asks it to stop
after a development error (SWS_Det_00026), but a project decides how its build reacts ([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)). So the code after a
report must still behave safely.

#### 3. Worked Example
**A strict parser.** From [parse_and_find.c](../02_example/28_assert_and_stdlib/parse_and_find.c):

```c
static bool parse_int(const char *text, int *out)
{
    char *end;
    assert(text != NULL && out != NULL);    /* a bug of the caller */
    errno = 0;
    long v = strtol(text, &end, 10);
    if (end == text || *end != '\0') { return false; }
    if (errno == ERANGE || v < INT_MIN || v > INT_MAX) { return false; }
    *out = (int)v;
    return true;
}
```

| Input | `atoi` | `parse_int` |
|---|---|---|
| `"42"` | 42 | true, 42 |
| `"12abc"` | 12 | false |
| `""` | 0 | false |
| `"99999999999"` | undefined | false |

**How unfair is `rand() % 10000`?** With `RAND_MAX` = 32,767 there are 32,768 possible values: 3 × 10,000 + 2,768. The results 0 to 2,767 come
from four values each, all others from three. A small number is therefore 33 % more likely. Counting over all values on the PC (MinGW, where
`RAND_MAX` is 32,767) confirms 4 and 3. Repair: discard values from 30,000 on and draw again.

#### 4. Elsewhere

| Need | C | Alternative |
|---|---|---|
| Runtime check | `assert` | Linux kernel `WARN_ON`; Zephyr `__ASSERT`; AUTOSAR Det |
| Text to number | `strtol`, `sscanf` | C++17 `std::from_chars`; Python `int()` raises an exception |
| Sort | `qsort` | C++ `std::sort` (can be inlined), `std::stable_sort` |
| Random numbers | `rand` | POSIX `random`; Linux `getrandom`; C++ `<random>` |

MISRA C:2012 bans much of this header: Rule 21.3 the heap, 21.7 `atoi` and its relatives, 21.8 `abort`, `exit` and `system`, 21.9 `qsort` and
`bsearch`. Directive 4.7 demands that error information is tested.

**Related**
- [22 Conditional compilation and checks](22_conditional_compilation_and_checks.md) · [26 Function pointers and callbacks](26_function_pointers_and_callbacks.md) · [34 Signals](34_signals.md): `SIGABRT` · [24 Profiling and static analysis](24_profiling_and_static_analysis.md)

### Summary Section
(I write this part myself, from memory, after practising.)
