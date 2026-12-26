---
id: cpp-n-06-arrays-vectors-and-strings
title: Arrays, vectors and strings
kind: concept
packages: [NeoBswLib]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[dcl.array], [conv.array], [array], [vector], [basic.string], [string.view]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[views.span]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "C++ Core Guidelines", section: "I.13, SL.con.1, SL.con.2, SL.str.1, SL.str.2", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog" }
status: reviewed
---

# Cornell Notes

## Topic: Arrays, vectors and strings

### Cue Column
- What does a C array lose when it is passed to a function?
- When do you take `std::array`, when `std::vector`?
- What are `size` and `capacity`, and what happens when they meet?
- What is the difference between `v[i]` and `v.at(i)`?
- Why can a `std::string_view` point to nothing?
- Why does `isalpha(c)` need a cast?

### Notes Section

#### 1. Essence

| Type | Size | Memory | Knows its size | Typical use |
|---|---|---|---|---|
| `int a[8]` | Fixed | In place | Only where it was declared | C interfaces |
| `std::array<int, 8>` | Fixed | In place | Yes | Default on small targets |
| `std::vector<int>` | Grows | Heap | Yes | Default on a PC |
| `std::string` | Grows | Short texts in place, longer ones on the heap | Yes | Text that you own |
| `std::span<int>`, `std::string_view` | Of the viewed data | Somebody else's | Yes | Function parameters |

*The first four own their elements. The last two only look at them.*

![An array of four int has 16 bytes. Passed to a function with a pointer parameter only the address arrives. A span carries the address and the number of elements.](assets/06_arrays_vectors_and_strings-decay.svg)
*The pointer says where the data starts, not where it ends. `std::span` keeps both together.*

All of them store the elements side by side, count from 0, and do **not** check the index with `[]`. Reading `a[8]` of eight elements is
undefined.

**C arrays decay.** Passed to a function, a C array turns into a pointer to its first element. The size is lost, and `sizeof` gives
the size of the pointer. `void f(int a[8])` is the same as `void f(int *a)`; the 8 is a comment. So C code passes pointer and length,
and nobody checks that they fit. A two-dimensional array `int m[2][3]` lies row by row in memory.

**`std::array`** wraps a C array in a class. It costs no byte more, does not decay, can be copied and compared, and works with all algorithms.

**`std::vector`** owns a block on the heap. `size()` is the number of elements, `capacity()` the number for which it has room:

```mermaid
flowchart LR
    A["push_back with<br/>size == capacity"] --> B["allocate a larger block<br/>(often double)"]
    B --> C["move or copy<br/>all elements"]
    C --> D["free the old block"]
    D --> E["all pointers, references and<br/>iterators into it are invalid"]
```
*Most calls of `push_back` are cheap. A few are expensive, and those also move the data.*

`reserve(n)` allocates once in advance. Use it whenever you know the number: it saves the copies and keeps addresses stable up to `n` elements.
`std::vector<int> v(n)` creates `n` elements with the value 0; `reserve` creates none.

| Access | Outside the range |
|---|---|
| `v[i]`, `v.front()`, `v.back()` | Undefined |
| `v.at(i)` | Throws `std::out_of_range` |

**`std::string`** is a container of `char` with text functions:

```cpp
std::string s = "speed=42";
auto pos = s.find('=');                  // 5
if (pos != std::string::npos) {          // npos: not found
    std::string key = s.substr(0, pos);  // "speed"
    int value = std::stoi(s.substr(pos + 1));
}
s += " km/h";                            // grows as needed
const char *c = s.c_str();               // for C functions, ends with '\0'
```

`==` compares the texts; with C strings it compares addresses. `<` compares character by character, so `"Z" < "a"` and `"10" < "9"`.
`substr(start, count)` takes a *count*, not an end. Short texts are stored inside the object without the heap (15 characters
in GCC's library); this is not guaranteed.

**Views.** A function that only reads text takes a `std::string_view`: pointer plus length, no copy, for literals and strings alike.
`std::span<const int>` (C++20) does the same for arrays, `std::array` and `std::vector`.

```cpp
int sum(std::span<const int> data)       // one function for all three
{
    int total = 0;
    for (int x : data) { total += x; }
    return total;
}
```

> [!WARNING]
> A view does not keep its data alive. `std::string_view v = std::string{"abc"} + "def";` points into a temporary that is gone at
> the semicolon. Use views as parameters, and do not store them. A `string_view` also need not end with `'\0'`, so do not give its
> `data()` to a C function.

**Characters.** The functions of `<cctype>` (`isdigit`, `isalpha`, `toupper`) take an `int` that must be a value of `unsigned char` or `EOF`.
If `char` is signed, `'ä'` is negative and the call is undefined. Write `std::isalpha(static_cast<unsigned char>(c))`.

**Mixing `>>` and `getline`.** `std::cin >> n` leaves the line end in the input, and the next `std::getline` reads an empty line. Read whole
lines and convert afterwards ([note 18](18_streams_and_files.md)).

#### 2. In the Reference Package
Fixed arrays in C, no container that grows: the trap log, for example, keeps the last few traps in a fixed ring buffer
([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)). In C++ this would be a
`std::array`, not a `std::vector`.

#### 3. Worked Example
[containers_and_views.cpp](../02_example/06_arrays_vectors_and_strings/containers_and_views.cpp) adds nine elements to a vector and prints
the capacity whenever it changes:

```text
capacity: 1 2 4 8 16
with reserve(9): 9
sum: array 6, vector 45
key 'speed', value 42
at(9): out_of_range
```

1. The capacities double. This is GCC's strategy; others use a factor of 1.5.
2. Growing to nine elements this way moves 1 + 2 + 4 + 8 = 15 old elements. With `reserve(9)` none moves.
3. One function `sum(std::span<const int>)` serves the array and the vector.
4. The largest block needed during growth is 8 + 16 = 24 elements at the same moment, for nine elements of data. On a small heap this peak decides.

#### 4. Elsewhere

| Language | Fixed | Growing | View |
|---|---|---|---|
| C | `int a[8]` | `realloc` by hand | Pointer + length |
| Rust | `[i32; 8]` | `Vec`, `String` | `&[i32]`, `&str`; lifetime checked |
| Go | `[8]int` | Slice with `append` | Slice |
| Python | `tuple`, `bytes` | `list` | `memoryview` |

For targets without a heap there are libraries with fixed-capacity vectors and strings, such as the Embedded Template Library (ETL).
C++26 adds `std::inplace_vector` (to verify).

**Related**
- [08 Pointers and dynamic memory](08_pointers_and_dynamic_memory.md) · [21 Sequence containers](21_sequence_containers.md) · [18 Streams and files](18_streams_and_files.md)
- [C: character and string I/O](../../01_C/01_learning/18_character_and_string_io.md)

### Summary Section
(I write this part myself, from memory, after practising.)
