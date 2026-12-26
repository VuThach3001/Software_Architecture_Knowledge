---
id: c-n-18-character-and-string-io
title: Character and string input and output
kind: concept
packages: []
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "7.4, 7.21.2, 7.21.3, 7.21.5.2, 7.21.7", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "POSIX.1-2017", section: "getline()", url: "https://pubs.opengroup.org/onlinepubs/9699919799/functions/getline.html" }
    - { title: "MISRA C:2012", section: "Rules 21.6, 22.7" }
status: reviewed
---

# Cornell Notes

## Topic: Character and string input and output

### Cue Column
- Why does `getchar` return an `int` and not a `char`?
- How do you tell the end of a file from a read error?
- What does `fgets` do with the newline, and with a line that is too long?
- Why was `gets` removed from the language?
- When is buffered output written, and why does the last message before a crash go missing?
- What replaces `stdio.h` on a target without an operating system?

### Notes Section

#### 1. Essence

| Read | Write | Unit | Stream |
|---|---|---|---|
| `fgetc`, `getc` | `fputc`, `putc` | One character | Any |
| `getchar` | `putchar` | One character | `stdin`, `stdout` |
| `ungetc` | — | Gives one character back | Any input stream |
| `fgets` | `fputs` | A line, a string | Any |
| — | `puts` | A string plus a newline | `stdout` |
| `getline` (POSIX) | — | A line of any length, on the heap | Any |

**Streams.** A `FILE *` is a *stream*: a sequence of characters with a position, a buffer, an end-of-file flag and an
error flag. Three are open when `main` starts: `stdin`, `stdout` and `stderr`. `fopen(name, "r")` opens more, `"w"`
empties the file or creates it, `"a"` appends, and `"r+"` reads and writes. A `b` as in `"rb"` keeps Windows from
translating line ends. `getc` is `fgetc`, except that it may be a macro that evaluates its argument more than once.

**`EOF` does not fit into a `char`.** The reading functions return either a character as an `unsigned char` value (0
to 255) or `EOF`, a negative `int`. That is 257 different results, so the variable must be an `int`:

```c
int c;                                   /* not char */
while ((c = getc(in)) != EOF) {
    putchar(c);
}
if (ferror(in)) { /* read error, not the end */ }
```

With a signed `char`, the byte `0xFF` looks like `EOF` and the loop stops too early. With an unsigned `char` the
comparison is never true and the loop never ends. `EOF` is not a character in the file. It
says "no character available"; `feof` and `ferror` tell why. Ask them *after* a failed read: `while (!feof(in))`
runs one time too often.

![The byte 0xFF stored in a signed char becomes minus one and looks like EOF. An int keeps 255 and EOF apart.](assets/18_character_and_string_io-eof.svg)
*A `char` cannot hold both 255 and `EOF`. Where plain `char` is signed, the byte 0xFF ends the loop too early.*

The functions of `<ctype.h>` have the same trap from the other side. `isspace` accepts only `EOF` and values that fit
`unsigned char` (7.4), so write `isspace((unsigned char)ch)` for a `char`.

**Reading lines with `fgets`.** `fgets(buf, size, in)` stores at most `size - 1` characters, stops after a newline,
*keeps* the newline, and always ends with `'\0'` when it succeeds. At the end of the file it returns `NULL`.

```mermaid
flowchart TB
    F["fgets(buf, size, in)"] -->|"NULL"| E{"ferror?"}
    E -->|"yes"| ER["read error"]
    E -->|"no"| EN["end of input"]
    F -->|"buf"| N{"newline in buf?"}
    N -->|"yes"| L["complete line"]
    N -->|"no"| P["line too long,<br/>or last line without newline"]
```
*Four results, and all of them happen in practice. The last one is usually forgotten.*

If the newline is missing, the rest of the line is still in the stream and the next call returns it as if it were a new
line. The weak point of `fgets` is a `'\0'` inside the data: you cannot see it from the
string. For text this rarely matters. Some tutorials call `fgets` deprecated; ISO C does not.

`gets` had no size parameter, so any long line overflowed the buffer. C11 removed it. `getline` comes from POSIX, not
from ISO C: it grows a `malloc` buffer to fit, and the caller must `free` it.

**Giving a character back.** A scanner often knows that a number has ended only when it has read one character too many.
`ungetc(c, in)` returns it to the stream. One character is guaranteed.

**Buffering.** Output normally waits in a buffer. `stdout` is typically line-buffered on a terminal and *fully*
buffered when it goes to a file or pipe; `stderr` is never fully buffered (7.21.3). So after a crash the last messages
may be missing although the code was reached. Use `stderr` or `fflush(stdout)` for diagnostics. `fflush` on an input
stream is undefined in ISO C (7.21.5.2); it is not a way to clear the keyboard.

**Embedded viewpoint.** A freestanding C implementation need not have `stdio.h`. With newlib, `printf` and `getchar`
end in small functions such as `_write` and `_read` that you supply, for example for a UART. A receive interrupt
usually puts bytes into a ring buffer, and the main loop assembles a line with a length check: the `fgets` logic,
written by hand and without waiting.

#### 2. In the Reference Package
Not used, as far as the notes in this repository record: they mention no `stdio.h`. Data leaves this ECU as signals in
bus messages, not as a stream of text ([PDU concept and stack overview](../../../19_AUTOSAR/08_Communication-Stack/01_learning/01_pdu_concept_and_stack_overview.md)).

#### 3. Worked Example
[read_line.c](../02_example/18_character_and_string_io/read_line.c) wraps `fgets` in a function that removes the
newline and throws away the rest of a long line. The buffer has 8 bytes; the input is `start`, `status of motor`, an
empty line and `stop` without a final newline:

| Input line | Stored | Result |
|---|---|---|
| `start` | `start` | complete |
| `status of motor` | `status ` (7 characters) | cut; `of motor` is discarded |
| (empty) | (empty) | complete |
| `stop`, then end of input | `stop` | complete, although no newline came |

A loop with plain `fgets` would report `of moto` and `r` as two more commands.

**The `EOF` bug in numbers.** A file holds five bytes: `41 42 FF 43 44`. A loop with `int c` counts 5. The same loop
with `char c` counts 2 on x86-64, where `char` is signed. Compiled with `-funsigned-char` it never ended and had to be
stopped. On Arm, plain `char` is normally unsigned, so the same source changes its behaviour with the target.

#### 4. Elsewhere

| Environment | Line input |
|---|---|
| POSIX system calls | `read`, `write`: no `FILE`, no buffer, short reads are normal |
| C++ | `std::getline(std::cin, s)` with a growing string |
| Python | `for line in f:`; the newline stays, as with `fgets` |
| Zephyr | `console_getline()`, shell subsystem |

MISRA C:2012 Rule 21.6 forbids the input and output functions of the standard library (required). Rule 22.7 asks that
`EOF` be compared only with the unmodified return value; it was added by Amendment 1.

**Related**
- [19 Formatted I/O](19_formatted_io.md) · [31 Stacks and queues](31_stacks_and_queues.md): the ring buffer · [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md)
- [01 Fixed-width and platform types](01_fixed_width_and_platform_types.md)

### Summary Section
(I write this part myself, from memory, after practising.)
