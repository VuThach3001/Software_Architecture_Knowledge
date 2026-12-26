---
id: cpp-n-19-templates
title: Templates and generic programming
kind: concept
packages: [NeoSrvLibs]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[temp], [temp.deduct], [temp.spec], [temp.dep], [temp.variadic]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[temp.constr], [concepts]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "C++ Core Guidelines", section: "T.1-T.3, T.10, T.61, T.144", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs" }
status: reviewed
---

# Cornell Notes

## Topic: Templates and generic programming

### Cue Column
- What is wrong with `#define MAX(a, b)`?
- When does the compiler create code from a template?
- Why must a template body stand in the header?
- Why does `biggest(1, 2.5)` not compile?
- What can a template parameter be besides a type?
- What do concepts improve?
- What is code bloat, and how do you limit it?

### Notes Section

#### 1. Essence

![The template itself produces no code. A call with two int creates the int version, a call with two double creates the double version. A mixed call gives two answers for T and does not compile.](assets/19_templates-instantiation.svg)
*The compiler fills in the pattern for every combination that the program uses. This is called instantiation, and it happens while compiling.*

**A template is a pattern for functions or classes.** Types and constants are left open and filled in at the use. The result is ordinary
code with full type checks and direct calls, as if written by hand for each type.

**Why not a macro?** A macro replaces text:

| `#define MAX(a, b) ((a) > (b) ? (a) : (b))` | Template |
|---|---|
| `MAX(i++, j)` increments `i` twice | Each argument is evaluated once |
| Mixes `int` and `unsigned` silently | Types must fit |
| No name in the debugger, no scope | Normal function, normal namespace |

**Function templates.** The compiler deduces `T` from the arguments:

```cpp
template <typename T>
const T &biggest(const T &a, const T &b) { return (b > a) ? b : a; }

void demo()
{
    int m = biggest(3, 7);               // T is int
    double d = biggest(1, 2.5);          // error: T is int or double?
    double e = biggest<double>(1, 2.5);  // you decide
}
```

Every type works that has the operations used inside, here `>`. `typename` and `class` mean the same in the parameter list.

**Class templates** have parameters too, and these may be *values*:

```cpp
template <typename T, std::size_t N>
class RingBuffer {
public:
    bool push(const T &v)
    {
        if (count_ == N) { return false; }
        data_[(head_ + count_++) % N] = v;
        return true;
    }
private:
    std::array<T, N> data_{};
    std::size_t head_{0};
    std::size_t count_{0};
};
```

The size `N` is part of the type, so all memory is known at link time and no heap is needed. That is the pattern of nearly all containers for
small targets. If `N` is a power of two, the compiler turns `% N` into a fast mask by itself.

**Why the body must be in the header.** The compiler needs the pattern where it is *used*. If the body is in a `.cpp` file, other files see only the
declaration, and the linker reports an undefined reference. The one-definition rule allows identical templates in several files. If only a few types are
needed, the body can stay in a `.cpp` file with *explicit instantiations*: `template class RingBuffer<Message, 8>;`.

**Special cases.** A *specialisation* replaces the pattern for one type: `template <> const char *name<int>() { … }`. For functions a normal
overload is simpler. Inside one template, `if constexpr` chooses at compile time, and the branch that is not taken is not even
instantiated ([note 20](20_constexpr_and_compile_time.md)).

**Concepts (C++20)** state what a type must offer:

```cpp
template <typename T>
concept Readable = requires(T t) { { t.read() } -> std::convertible_to<int>; };

int twice(Readable auto &sensor) { return 2 * sensor.read(); }
```

Without a concept, a wrong type leads to an error deep inside the template, often many lines long. With it, the message names the missing
requirement at the call. Concepts also select among overloads. Before C++20, `static_assert` with `<type_traits>` gives readable
messages: `static_assert(std::is_unsigned_v<T>, "needs an unsigned type");`.

**A template as an interface.** `twice` accepts every class that has a suitable `read()`. No base class and no virtual call are needed; the
decision is made at build time. Compare with [note 15](15_virtual_functions_and_interfaces.md).

**Any number of parameters.** `template <typename... Args>` takes a list, and a *fold expression* works through it: `(sum += ... += args)`
or `(print(args), ...)`. `std::make_unique` and `emplace_back` are built like this.

**Code bloat.** `RingBuffer<int, 8>` and `RingBuffer<int, 16>` are two classes with two sets of functions. The linker merges only identical
inline copies from different files. Remedies: few different sizes; a common non-template base that takes size and pointer at run
time; and a look at the map file. In return, unused member functions of a class template are not generated at all.

**Two small syntax traps.** A type that depends on a parameter needs the word `typename`: `typename T::value_type x;`. And a member of a
template base class needs `this->`.

#### 2. In the Reference Package
C solves "the same for several types" with several functions: the interpolation libraries in `NeoSrvLibs` have a fixed-point version (`Ifx`) and a floating-point version (`Ifl`),
see [C: fixed-point arithmetic](../../01_C/01_learning/06_fixed_point_arithmetic.md). And code generators there play the role of
templates: they write C code from a description
([Model-generated application code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/08_model_generated_application_code.md)).

#### 3. Worked Example
[ring_buffer.cpp](../02_example/19_templates/ring_buffer.cpp) uses the buffer with two types:

```text
bytes : push 1 2 3, full: 1, pop 1 2 3, empty: 1
texts : ERR
size of RingBuffer<uint8_t, 4> is 24, of <uint32_t, 4> is 32
```

1. The first buffer has three places. The fourth `push` returns `false`, and nothing is overwritten.
2. *Sizes on a 64-bit PC:* 4 bytes of data, 4 of padding and two `std::size_t` of 8 bytes = 24. With `uint32_t`: 16 + 16 = 32.
3. On a 32-bit CPU `std::size_t` has 4 bytes: 4 + 8 = 12 and 16 + 8 = 24 bytes.
4. For small `N` a `std::uint8_t` for `head_` and `count_` would save RAM. The template could choose the type from `N`.

#### 4. Elsewhere

| Language | Generic code | Compiled as |
|---|---|---|
| C | Macros, `void *`, `_Generic` | Text replacement or one version with pointers |
| Rust | Generics with traits | One version per type, checked before the use |
| Go (1.18) | Type parameters with constraints | Partly shared versions |
| Java | Generics | One version; types are erased |
| Python | Not needed: types are checked at run time | – |

**Related**
- [07 Overloading](07_functions_and_overloading.md) · [20 constexpr](20_constexpr_and_compile_time.md) · [21 Sequence containers](21_sequence_containers.md) · [24 Lambdas](24_lambdas_and_function_objects.md)
- [C: stacks and queues](../../01_C/01_learning/31_stacks_and_queues.md)

### Summary Section
(I write this part myself, from memory, after practising.)
