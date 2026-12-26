---
id: cpp-n-18-streams-and-files
title: Streams and files
kind: concept
packages: [NeoDSMBas]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[iostreams.base], [istream.formatted], [std.manip], [string.streams], [file.streams], [charconv]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[format]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "C++ Core Guidelines", section: "SL.io.1, SL.io.2, SL.io.3, SL.io.50", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
status: reviewed
---

# Cornell Notes

## Topic: Streams and files

### Cue Column
- What do `std::cout`, a file and a string have in common?
- What is in the variable after `std::cin >> n` has failed, and what happens to the next read?
- Why must a read loop test the stream and not `eof()`?
- Which manipulators stay in force, and which one does not?
- Why is `std::endl` slower than `'\n'`?
- How do you write bytes instead of text?
- Why are streams rare on small targets, and what is used there?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    F["Your function<br/>std::istream &in"] --- I["std::cin<br/>keyboard"]
    F --- J["std::ifstream<br/>file"]
    F --- K["std::istringstream<br/>text in memory"]
    G["Your function<br/>std::ostream &out"] --- L["std::cout, std::cerr"]
    G --- M["std::ofstream"]
    G --- N["std::ostringstream"]
```
*Write functions for `std::istream &` and `std::ostream &`. They then work with a file in the product and with a string in the test.*

![The text 12 abc 7 is read into an int. 12 works. At abc the stream enters the fail state and n becomes 0. Every further read does nothing until clear is called.](assets/18_streams_and_files-fail-state.svg)
*After the first failure the stream does nothing more until `clear()`. The text that did not fit is still there.*

**A stream is a sequence of characters with a state.** `<<` formats values into it, `>>` reads values from it. Both return the stream, so they can be
chained. `std::cout` is for results, `std::cerr` for errors (written at once), `std::clog` for logs (buffered).

**Reading can fail, and the stream remembers it.**

| State | Set when | Test |
|---|---|---|
| `goodbit` | All is well | `if (in)` |
| `failbit` | The text did not fit the type | `in.fail()` |
| `eofbit` | The end was reached | `in.eof()` |
| `badbit` | The device failed | `in.bad()` |

If the text does not fit, for example `abc` for an `int`, the variable is set to 0 (since C++11), the characters stay in the input, and *every following
read does nothing* until you call `clear()`. A number that is too large gives the largest value and also sets `failbit`. If the stream was
already bad before, the variable is not changed at all.

**The right loop** makes the read itself the condition:

```cpp
int sum(std::istream &in)
{
    int total = 0;
    int value = 0;
    while (in >> value) {        // false after an error or at the end
        total += value;
    }
    return total;
}
```

`while (!in.eof())` is wrong: the end is noticed only by a read that fails, so the last value is used twice.

**Lines.** `>>` skips white space and stops at the next one. `std::getline(in, line)` reads a complete line. After `>>` the line end is still in
the input, so the next `getline` returns an empty text. For anything that people type or edit: read a whole line, then take it
apart with a `std::istringstream`. One bad line then cannot disturb the next.

**Formatting** uses manipulators from `<ios>` and `<iomanip>`:

| Manipulator | Effect | Lasts |
|---|---|---|
| `std::hex`, `std::dec` | Number base | Until changed |
| `std::fixed`, `std::setprecision(2)` | Two digits after the point | Until changed |
| `std::boolalpha` | `true` instead of `1` | Until changed |
| `std::setfill('0')` | Fill character | Until changed |
| `std::setw(8)` | Minimum width | **Next output only** |

A function that sets `std::hex` on somebody else's stream changes all later output. Format into an own `std::ostringstream`, or restore the
flags. C++20 has a better tool: `std::format("{:08X} {:.2f}", reg, volts)`. It is short, checked while compiling, and leaves no state behind.
It needs GCC 13 or newer.

**`'\n'` or `std::endl`?** `std::endl` writes a line end *and* flushes the buffer. In a loop over many lines this can take most of the time. Use `'\n'`; flush
where a crash must not lose the text.

**Files.** The constructor opens the file, the destructor closes it (RAII). Always test after opening:

```cpp
bool save(const std::string &path, const std::vector<int> &data)
{
    std::ofstream out{path};             // std::ios::app would append
    if (!out) { return false; }
    for (int x : data) { out << x << '\n'; }
    out.flush();                         // writes the rest now
    return static_cast<bool>(out);       // false if the disk was full
}
```

The destructor cannot report an error, so flush or `close()` and test when the data matters.

**Binary data.** Open with `std::ios::binary`, use `read()` and `write()`. Without that flag Windows changes line ends. Writing a `struct` as raw
bytes also writes padding and the byte order of this CPU; write the fields one by one in a defined order
([C note 15](../../01_C/01_learning/15_packing_data_and_bit_fields.md)).

**Text to number without a stream:** `std::stoi` throws on an error; `std::from_chars` (C++17) returns a code, ignores the locale and needs no
heap. It is the fastest choice.

**On a small target** `<iostream>` is seldom used, because linking it brings in the locale code. A program that only prints `hi` needs about 157 KiB of flash for a
Cortex-M4, an empty one 0.4 KiB (GCC 10, `-Os`, newlib-nano, no exceptions). The alternatives: a small own output class for the UART, `snprintf`, a formatting library made for embedded use, or logging numbers and decoding
them on the PC.

#### 2. In the Reference Package
These notes record no text output on the target. Errors are reported as numbers with `Det_ReportError` and read with a debugger
([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)). Streams belong to the
PC side: test programs, log analysis, small converters.

#### 3. Worked Example
[settings.cpp](../02_example/18_streams_and_files/settings.cpp) reads settings from any `std::istream`; here it is a text in memory:

| Line of the input | Result |
|---|---|
| `baud 115200` | Stored |
| `# comment` | Skipped |
| `timeout abc` | `line 3: bad value` |
| `retries 3` | Stored |

The program prints:

```text
line 3: bad value
baud = 115200
retries = 3
address 0x0000BEEF, voltage 3.30
```

1. Each line gets its own `std::istringstream`, so the failure in line 3 has no effect on line 4.
2. The same function reads a real file: `std::ifstream file{"settings.txt"}; read_settings(file);`.
3. The last line combines `std::setw(8)`, `std::setfill('0')` and `std::hex`, then `std::fixed` with two digits. The width has to be written again for each
   number, the rest stays.

#### 4. Elsewhere

| Environment | Same job |
|---|---|
| C | `printf`, `fgets`, `sscanf`: shorter, types not checked by the language ([C note 19](../../01_C/01_learning/19_formatted_io.md)) |
| C++23 | `std::print("{} V\n", v)` |
| Python | `open()`, f-strings |
| Go, Rust | `io.Reader` and `Read`: the same idea of an interface for every source |

**Related**
- [06 Strings](06_arrays_vectors_and_strings.md) · [13 Operator overloading](13_operator_overloading.md) · [16 RAII](16_raii_and_smart_pointers.md)
- [C: character and string I/O](../../01_C/01_learning/18_character_and_string_io.md)

### Summary Section
(I write this part myself, from memory, after practising.)
