---
id: c-n-19-formatted-io
title: "Formatted I/O: printf and scanf families"
kind: concept
packages: [NeoDSMBas, NeoConf]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "7.8.1, 7.21.6", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Options to Request or Suppress Warnings: -Wformat", url: "https://gcc.gnu.org/onlinedocs/gcc/Warning-Options.html" }
    - { title: "MISRA C:2012", section: "Rule 21.6, Directive 4.7" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det", symbols: [Det_ErrorSaver] }
status: reviewed
---

# Cornell Notes

## Topic: Formatted I/O: printf and scanf families

### Cue Column
- What are the parts of a conversion specification such as `%-8.3f`?
- Why is `sprintf` dangerous, and what does the return value of `snprintf` tell you?
- Which specifier fits `uint32_t`, `size_t` or `long long`?
- What does `sscanf` return, and why must you always check it?
- Why is `fgets` plus `sscanf` better than `scanf` for input from people?
- Why is `printf(text)` a security hole?
- What does `printf` cost on a small controller?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    V["Values"] -->|"printf, fprintf"| S["Stream"]
    V -->|"snprintf"| B["Buffer in RAM"]
    S -->|"fgets"| B
    B -->|"sscanf"| V
    S -.->|"scanf, fscanf"| V
```
*Going through a buffer splits the work: first get the data safely, then interpret it. The dotted path does both at
once and is hard to repair after a bad input.*

**A format string is a small program.** Each specification has the form `%[flags][width][.precision][length]type`:

| Example | Output | Meaning |
|---|---|---|
| `"%5.1f"`, 3.14159 | `␣␣3.1` | Width 5, one digit after the point |
| `"%05d"`, 42 | `00042` | Filled with zeros |
| `"%-6s"`, "ab" | `ab␣␣␣␣` | Left-aligned |
| `"%.3s"`, "abcdef" | `abc` | At most 3 characters |
| `"%+d"`, 5 | `+5` | Sign always shown |

**The type must match exactly.** The compiler cannot convert the arguments, because the function does not declare
their types ([note 20](20_variadic_functions.md)). A wrong pair such as `%d` with a `long long` is undefined
behaviour.

| Type | `printf` | Type | `printf` |
|---|---|---|---|
| `int`, `unsigned` | `%d`, `%u`, `%x` | `size_t` | `%zu` |
| `long`, `long long` | `%ld`, `%lld` | `uint32_t` | `"%" PRIu32` from `<inttypes.h>` |
| `float`, `double` | `%f`, `%g`, `%e` | `void *` | `%p` |

`scanf` differs in one important place: it writes through pointers, so `float` is `%f`, but `double` is `%lf`.
`printf` gets a `float` as a `double`, so `%f` serves both.

**Writing into a buffer.** `sprintf` does not know the size of the buffer and writes past its end if the text is
longer than expected. `snprintf` (C99) takes the size, cuts the text and always ends it with `'\0'` (for a size above
0). It returns the length that the *complete* text would have:

```c
char line[16];
int n = snprintf(line, sizeof line, "speed=%d", rpm);
if ((n < 0) || ((size_t)n >= sizeof line)) {
    /* error, or text was cut */
}
```

Do not use the buffer also as an argument, as in `snprintf(s, n, "%s!", s)`: overlapping copies are undefined.

**Reading.** `sscanf` returns how many items it *stored*, or `EOF` if the input ended before the first conversion. A
variable that was not stored keeps its old value, or no value at all. Therefore compare the result with the number
that you expect. More traps:

- `%s` without a width overflows the array, just like `gets`. Write `%15s` for `char name[16]`.
- `%d` gives undefined behaviour if the number does not fit its type. For untrusted input use `strtol` and check
  `errno`.
- `%i` also accepts `0x1F` and octal: `010` is read as 8.
- `scanf("%d", …)` leaves the newline in the stream, so a following `fgets` returns an empty line at once.

That is why the pair `fgets` + `sscanf` is preferred: a bad line is thrown away as a whole, and you may try several
formats on the same text. `fscanf` stops in the middle and leaves the rest for the next call.

![fgets takes a whole line into a buffer, sscanf interprets it. A bad line is already out of the way.](assets/19_formatted_io-fgets-sscanf.svg)
*`fgets` takes the whole line, `sscanf` reads from the copy. A bad line cannot disturb the next one.*

**Never use foreign text as the format.** In `printf(name)`, a `%s` or `%n` inside `name` is executed. Write
`printf("%s", name)` or `fputs(name, stdout)`. GCC's `-Wformat`, part of `-Wall`, compares literal formats with the
arguments, and `-Wformat=2` also reports formats that are not literals.

**Embedded viewpoint.** A full `printf` can bring in many kilobytes of code, especially with floating point, needs a
lot of stack, may use the heap in some libraries, and can take far longer than an interrupt should. Small variants
exist (newlib-nano, Zephyr's `printk`), and *deferred logging* stores only an id and the raw arguments and lets the PC
build the text.

#### 2. In the Reference Package
The notes in this repository record no `printf` in the target code. Errors are reported as numbers, not as text:
`Det_ReportError` gets module, instance, service and error ids. The project hook `Det_ErrorSaver` counts the reports
and keeps the first and the last one, and the buffer is read with a debugger ([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)). This is the idea of
deferred logging: the meaning of the numbers stays on the PC.

#### 3. Worked Example
**A command such as `set speed 1500`.** The name array has 9 bytes, so the width is 8:

```c
char name[9];
int  value;
char extra;
int n = sscanf(line, "set %8s %d %c", name, &value, &extra);
```

`%c` at the end is a trap for left-over text: a correct line gives exactly 2. Results of
[command_line.c](../02_example/19_formatted_io/command_line.c):

| Input | `n` | Why |
|---|---|---|
| `set speed 1500` | 2 | Correct; the answer is `speed=1500 (0x05DC)` |
| `set speed` | 1 | The number is missing |
| `set speed 12x` | 3 | `%c` found the `x` |
| `stop` | 0 | The literal `set` does not match |
| `set acceleration 7` | 1 | `%8s` took `accelera`, then `%d` met `tion` |

The last line is the reason for the width: without it, 13 bytes would go into an array of 9. In the same program,
`snprintf` with a buffer of 8 stores `speed=1` and returns 10: "speed=1500" needs 10 characters plus the `'\0'`, so 11
bytes.

#### 4. Elsewhere

| Language | Formatting |
|---|---|
| C++ | `std::format` (C++20), checked at compile time; `iostream` |
| Rust | `format!`, `write!`: a macro checks types |
| Python | `f"{x:5.1f}"`; the format codes come from C |
| Microsoft C | `sprintf_s`, similar to the optional Annex K of C11 |

MISRA C:2012 Rule 21.6 bans the `stdio.h` functions (required). Directive 4.7 asks you to test returned error
information, which here means the results of `snprintf` and `sscanf`.

**Related**
- [18 Character and string I/O](18_character_and_string_io.md) · [20 Variadic functions](20_variadic_functions.md) ·
  [28 assert and stdlib](28_assert_and_stdlib.md)
- [06 Fixed-point arithmetic](06_fixed_point_arithmetic.md): printing `12.8 V` without floating point

### Summary Section
(I write this part myself, from memory, after practising.)
