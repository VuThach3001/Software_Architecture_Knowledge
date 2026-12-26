---
id: cpp-n-07-functions-and-overloading
title: Functions and overloading
kind: concept
packages: [NeoSrvLibs]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[dcl.fct], [dcl.fct.default], [over.match], [over.ics.rank], [dcl.inline], [dcl.attr.nodiscard]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "F.1-F.4, F.15-F.21, F.51", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs" }
status: reviewed
---

# Cornell Notes

## Topic: Functions and overloading

### Cue Column
- What does a declaration promise, and what does `f()` mean in C++ but not in C?
- By value, by reference or by pointer: how do you choose?
- How does the compiler choose among overloaded functions?
- Why does `log("text")` call `log(bool)`?
- Where do default arguments belong, and when are they a trap?
- What does `inline` really mean today?
- What does a call cost in stack and time?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    A["Call f(args)"] --> B["1. Candidates: all visible<br/>functions named f"]
    B --> C["2. Viable: number of arguments fits,<br/>each can be converted"]
    C --> D{"3. One is better<br/>than all others?"}
    D -->|yes| E["Call it"]
    D -->|no| F["Error: ambiguous"]
```
*Overload resolution happens completely at compile time. The return type plays no part in it.*

![Three functions are named f. The one with a text pointer does not fit. float to int is a conversion, float to double is a promotion. The promotion is better, so f(double) is called.](assets/07_functions_and_overloading-resolution.svg)
*The same three steps with real functions: one candidate does not fit, and of the other two the better one wins.*

**A declaration** gives name, parameter types and return type; the definition adds the body. `int f();` means *no* parameters in C++ (in C
before C23 it means "unknown"). Parameter names in a declaration are optional, but they are documentation.

**How to pass and return**

| You want | Parameter | Example |
|---|---|---|
| Read a small value | `T` | `int`, `double`, a pointer, `std::string_view` |
| Read a large object | `const T &` | `const Config &c` |
| Change the caller's object | `T &` | `void reset(Counter &c)` |
| Optional object | `T *`, may be `nullptr` | `void log(Sink *s)` |
| Take ownership | `T` and move, or `std::unique_ptr<T>` | [Note 16](16_raii_and_smart_pointers.md) |
| Give a result | Return value | Not an "out" parameter |

By value means a *copy*: changes stay inside. Several results go into a small `struct`, and the caller can take it apart with
`auto [ok, value] = read();` (C++17). Never return a reference or pointer to a local variable.

**Overloading.** Functions may share a name if their parameter lists differ. For each argument the compiler ranks the conversions:

| Rank | Conversion | Example |
|---|---|---|
| 1 | Exact match | `int` to `int`, array to pointer, adding `const` |
| 2 | Promotion | `char`, `short`, `bool` to `int`; `float` to `double` |
| 3 | Standard conversion | `int` to `double`, `int` to `long`, pointer to `bool` |
| 4 | User-defined conversion | `const char *` to `std::string` |

Two results are surprising:

```cpp
void set(long v);
void set(double v);

void log(bool on);
void log(const std::string &text);

void demo()
{
    set(5);          // error: int to long and int to double have the same rank
    log("text");     // calls log(bool)
}
```

A string literal reaches `bool` by a standard conversion (rank 3), but `std::string` only by a user-defined one (rank 4). Add an overload for
`const char *` or `std::string_view`, or give the functions different names. Overload only functions that *mean the same* for
different types.

**Default arguments** stand at the end of the parameter list and in *one* declaration, normally in the header.
`void start(int kbit, bool loopback = false);` The value is inserted at each call. So a changed default takes effect only
after the callers are compiled again. A function with a default and an overload without that parameter are ambiguous. Several `bool`
defaults in a row make calls unreadable; use an `enum class` or a settings structure.

**`inline`** has little to do with speed today. It means: *this function may be defined in several translation units, and all definitions are
the same*. It is the permission to put a body in a header. Functions defined inside a class, templates and `constexpr` functions
have some form of this permission anyway. The optimiser decides itself what it inserts at the call; with `-flto` even across files.

**Useful markings**
- `[[nodiscard]]`: the compiler warns if the result is ignored. Right for error codes.
- `noexcept`: promises that no exception leaves the function ([note 17](17_exceptions_and_error_handling.md)).
- `constexpr`: may run at compile time ([note 20](20_constexpr_and_compile_time.md)).
- `= delete`: forbids a call: `void set(bool) = delete;` stops accidental conversions.

**What a call costs.** Return address, saved registers, local variables and some parameters form a *stack frame*, and it disappears at the
return. A few cycles for the call itself are seldom the problem; the depth of the stack is, on small targets. Recursion multiplies the frame
by its depth. C++ guarantees no tail-call optimisation, so on a target use a loop, or let the compiler do the recursion
with `constexpr`. Details are in [C: recursion](../../01_C/01_learning/21_recursion.md).

#### 2. In the Reference Package
C has no overloading, so the type becomes a part of the name. The interpolation libraries show it: `Ifx` works with fixed-point
numbers, `Ifl` with floating point ([C note 06](../../01_C/01_learning/06_fixed_point_arithmetic.md)). In C++ both could be one
name with two overloads.

#### 3. Worked Example
[overloads.cpp](../02_example/07_functions_and_overloading/overloads.cpp) calls `show`, which exists for `int`, `double` and
`const std::string &`, and `log` from above:

| Call | Chosen | Rank |
|---|---|---|
| `show(42)` | `int` | Exact |
| `show('A')` | `int`, prints 65 | Promotion |
| `show(2.5f)` | `double` | Promotion |
| `show("text")` | `std::string` | User-defined, the only possible one |
| `show(42L)` | None: ambiguous | `long` to `int` and to `double` are both rank 3 |
| `log("text")` | `bool`, prints `on` | Standard beats user-defined |

The program also reads a checked result with a structured binding, and the compiler would warn if the `[[nodiscard]]` result were thrown away:

```cpp
struct Reading { bool ok; int value; };
[[nodiscard]] Reading read(int channel);

void use()
{
    const auto [ok, value] = read(3);
    if (ok) { std::cout << value << '\n'; }
}
```

#### 4. Elsewhere

| Language | Same name for several types | Default arguments |
|---|---|---|
| C | `_Generic` macro (C11) | No |
| Java | Overloading | No, use overloads |
| Python | No; one function looks at the types | Yes, evaluated once at the definition |
| Go, Rust | No; interfaces, traits, generics | No |

**Related**
- [09 References and value categories](09_references_and_value_categories.md) · [19 Templates](19_templates.md) · [13 Operator overloading](13_operator_overloading.md)
- [C: inline and static functions](../../01_C/01_learning/07_inline_and_static_functions.md) · [C: function pointers](../../01_C/01_learning/26_function_pointers_and_callbacks.md)

### Summary Section
(I write this part myself, from memory, after practising.)
