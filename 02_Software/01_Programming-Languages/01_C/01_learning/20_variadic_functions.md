---
id: c-n-20-variadic-functions
title: Variadic functions
kind: concept
packages: [NeoDSMBas]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.5.2.2, 6.7.6.3, 6.10.3, 7.16", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Common Function Attributes: format", url: "https://gcc.gnu.org/onlinedocs/gcc/Common-Function-Attributes.html" }
    - { title: "MISRA C:2012", section: "Rule 17.1" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
status: draft
---

# Cornell Notes

## Topic: Variadic functions

### Cue Column
- How does a variadic function find out how many arguments it got, and of which type?
- What do `va_start`, `va_arg`, `va_copy` and `va_end` do?
- Why can you never ask `va_arg` for a `char` or a `float`?
- Why does a logger call `vsnprintf` and not `snprintf`?
- When do you need `va_copy`?
- How does the `format` attribute bring back the lost type checks?
- Which alternatives do not lose the types at all?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C["Caller<br/>f(3, 10.0, 20.0, 30.0)"] -->|"promoted values,<br/>no count, no types"| F["f(int count, ...)"]
    F --> S["va_start"] --> A["va_arg(ap, double)<br/>count times"] --> E["va_end"]
```
*The callee receives values without a description. Count and types must come from somewhere else: a first argument, a
format string or an end marker.*

**What the dots mean.** A parameter list that ends in `, ...` accepts any further arguments. The compiler checks only
the named parameters. In C11 there must be at least one of them, and the dots come last. C23 also allows `f(...)`.

**The four macros of `<stdarg.h>`**

| Macro | Task |
|---|---|
| `va_start(ap, last)` | Prepares `ap`; `last` is the last named parameter |
| `va_arg(ap, type)` | Yields the next argument as `type` and moves on |
| `va_copy(dst, src)` | Copies the current position, so that the list can be read again |
| `va_end(ap)` | Ends the use; once for every `va_start` and every `va_copy`, in the same function |

```c
static double mean(int count, ...)        /* count >= 1, then doubles */
{
    va_list ap;
    double sum = 0.0;
    va_start(ap, count);
    for (int i = 0; i < count; i++) { sum += va_arg(ap, double); }
    va_end(ap);
    return sum / count;
}
```

Reading more arguments than were passed, or reading one as a wrong type, is undefined behaviour. There is no run-time
check, and `va_arg` cannot tell you that the list is finished.

**How the function learns the number and the types**

- *A count:* `mean(3, …)`. Simple, and wrong after the first careless edit of a call.
- *A format string:* `printf`. It carries the types as well.
- *An end marker (sentinel):* a last argument such as a null pointer. Write `(char *)NULL`, because plain `NULL` may
  be an `int` constant 0, which is not a pointer in a variadic call.

**Default argument promotions.** For arguments without a declared type, the caller converts `float` to `double`, and
`char`, `short` and `bool` to `int` (6.5.2.2). So `va_arg(ap, float)` or `va_arg(ap, char)` is always wrong; ask for
`double` or `int`. No other conversion takes place: the literal `10` stays an `int` even if the function reads a
`double`. For the same reason, the last named parameter should not be a `char`, `short`, `float` or an array.

**Handing the list on.** A variadic function cannot pass its `...` to another one. It passes the `va_list`. That is
why the library has pairs: `printf` and `vprintf`, `snprintf` and `vsnprintf`. Give your own functions the same pair
if others may want to wrap them. After a function has used your `ap`, its value is indeterminate, so call only
`va_end` on it. If you need two passes, for example to measure the text and then to write it, take a `va_copy`
*before* the first pass.

**Getting type checks back.** GCC and Clang check calls of your logger like calls of `printf`:

```c
void log_line(const char *module, const char *fmt, ...)
    __attribute__((format(printf, 2, 3)));   /* format: 2nd, values from 3rd */
```

**Alternatives that keep the types.** Often the arguments all have one type. Then an array and a length are enough,
and a macro can hide them:

```c
int sum_n(const int *v, size_t n);
#define SUM(...) sum_n((const int[]){ __VA_ARGS__ }, \
                       sizeof((const int[]){ __VA_ARGS__ }) / sizeof(int))
```

`SUM(1, 2, 3, 4)` returns 10, and the compiler converts and counts for you. A *variadic macro* like this one (C99)
works at compile time and has nothing to do with `<stdarg.h>`. Other choices are a pointer to a struct of options, or
one function per type.

**Embedded viewpoint.** Variadic calls make code analysis harder: a tool cannot verify the types, and a mistake may
only show in the one error message that is never tested. Keep them to logging, and out of control code.

#### 2. In the Reference Package
The notes in this repository record no variadic functions there. The error interface shows the other way:
`Det_ReportError` always takes the same four numbers (module, instance, service, error id), so each call can be
checked by the compiler and stored in a record of fixed size ([Development and production
errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)).

#### 3. Worked Example
**The missing decimal point.** `mean` from part 1, compiled with GCC 13.1 for x86-64 Windows, with `-Wall -Wextra` and
*no warning* for any line:

| Call | Printed | Comment |
|---|---|---|
| `mean(2, 10.0, 20.0)` | 15.000000 | Correct |
| `mean(1, 1.5f)` | 1.500000 | Correct: `float` was promoted to `double` |
| `mean(2, 10, 20)` | 0.000000 | Two `int` values read as `double`: undefined |
| `mean(3, 10.0, 20.0)` | 10.000000 | The third value was never passed: undefined |

The last result is the dangerous one, because it looks reasonable: some value from a register or the stack counted
as 0. On another target the output can differ.

**A logger with a fixed buffer.** The core of [log_line.c](../02_example/20_variadic_functions/log_line.c):

```c
char text[25];
va_list ap;
va_start(ap, fmt);
int n = vsnprintf(text, sizeof text, fmt, ap);
va_end(ap);
```

The call `log_line("motor", "%s", "a long text that does not fit")` has 29 characters of text; 24 are stored. Because
29 ≥ 25, the program adds a `~` as a sign that the line was cut: `[00002] motor: a long text that does no~`. A second
function in the file uses `va_copy` to compute first the mean of 10, 20 and 30 (20.0) and then the largest distance
from it (10.0).

#### 4. Elsewhere

| Language | Variable number of arguments |
|---|---|
| C++ | Variadic templates and `std::initializer_list`: types are known |
| Java, C# | `int... v`, `params int[] v`: an array behind the scenes |
| Python | `*args`, `**kwargs`: objects know their own type |
| Rust | No variadic functions in safe code; macros such as `println!` |

MISRA C:2012 Rule 17.1 forbids the features of `<stdarg.h>` (required).

**Related**
- [19 Formatted I/O](19_formatted_io.md) · [04 Macro layers](04_macro_layers_and_compiler_abstraction.md) · [12
  typedef and initialisers](12_typedef_and_initializers.md): compound literals
- [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md)

### Summary Section
(I write this part myself, from memory, after practising.)
