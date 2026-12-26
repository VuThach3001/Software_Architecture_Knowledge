---
id: cpp-n-09-references-and-value-categories
title: References and value categories
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[dcl.ref], [dcl.init.ref], [basic.lval], [class.temporary], [forward]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "F.16-F.18, F.43, F.44, F.60, ES.56", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: References and value categories

### Cue Column
- What can a pointer do that a reference cannot?
- What do `T &`, `const T &` and `T &&` accept?
- Is `"text"` an lvalue or an rvalue?
- What does `std::move` move?
- Why is a named rvalue reference an lvalue?
- When does `const T &` keep a temporary alive, and when not?

### Notes Section

#### 1. Essence

| Parameter | Accepts a named object `x` | Accepts a temporary such as `f()` or `5` | Says to the reader |
|---|---|---|---|
| `T` | Yes, copies | Yes, moves or builds in place | "I need my own" |
| `T &` | Yes, not if `const` | **No** | "I change your object" |
| `const T &` | Yes | Yes | "I only read" |
| `T &&` | **No**, only with `std::move(x)` | Yes | "I may empty it" |

*The signature tells what happens to the argument. Choose the row by its last column.*

![r is another name for x. The assignment r = y copies the value of y into x. It does not make r refer to y, so a later change of y is not seen through r.](assets/09_references_and_value_categories-second-name.svg)
*The label `r` is stuck to the box of `x` for ever. An assignment changes what is in the box.*

**A reference is another name for an existing object.** It must be initialised, it cannot be changed to refer to something else, and there is no
null reference in a correct program. After `int &r = x;`, everything done to `r` happens to `x`. `r = y;` copies the value
of `y` into `x`; it does not redirect `r`. The compiler usually implements it as an address, so a reference member costs the size of a
pointer.

**Reference or pointer?** Use a reference if there is always an object, a pointer if "none" is possible or if the target must change. A raw
reference member makes a class non-assignable, so a pointer is often better there.

**Lvalue and rvalue.** Every expression has a type *and* a value category:

- An **lvalue** denotes an object with an identity: you can take its address. Examples: a variable, `*p`, `a[i]`, `++i`, a function that returns
  `T &`, and also a string literal such as `"text"`, which is an array in read-only memory.
- An **rvalue** is a value that nobody needs afterwards: `5`, `a + b`, `i++`, a function that returns `T`, and `std::move(x)`.

The standard divides rvalues further: *prvalues* are pure values such as `a + b`; *xvalues* ("expiring") are existing objects that were
released, such as `std::move(x)`. For daily work one question is enough: **may I take its contents away?** With an rvalue, yes.

"Lvalue" does not mean "may stand on the left of `=`". A `const` variable is an lvalue and cannot be assigned.

**Rvalue references `T &&`** bind to rvalues only. This makes two overloads possible, one that copies and one that moves
([note 12](12_copy_and_move.md)):

```cpp
void store(const std::string &s);        // A: for named objects
void store(std::string &&s);             // B: for temporaries

void demo(std::string name)
{
    store(name);                         // A
    store(name + "!");                   // B: the sum is a temporary
    store(std::move(name));              // B: you give name away
}
```

**`std::move` moves nothing.** It is a cast that turns an lvalue into an rvalue. The move is done by the function that receives it, or not at
all: moving from a `const` object silently copies. Afterwards `name` still exists, with a valid but unspecified content. Assign a new value
or destroy it, and do not read it before.

**A name is always an lvalue.** Inside `store(std::string &&s)`, the expression `s` has a name, so it is an lvalue. To pass it on as
an rvalue you must write `std::move(s)` again. This rule protects you: the first use of `s` does not empty it by accident.

**`T &&` in a template is different.** If `T` is deduced, `T &&` accepts both kinds and remembers which it was. It is called a *forwarding
reference* and belongs together with `std::forward<T>(x)`. You meet it in library code such as `emplace_back`.

**Lifetime of temporaries.** A temporary dies at the end of the complete expression, at the semicolon. There is one exception: a reference
initialised *directly* with a temporary keeps it alive until the end of its scope.

| Code | Safe? |
|---|---|
| `const std::string &s = make();` with `std::string make()` | Yes, lifetime extended |
| `const int &m = std::max(20, 30);` | **No**: `max` returns a reference to its parameter; the temporaries die at the semicolon |
| `return local;` in a function with result `T &` | **No**: always dangling |
| `for (const auto &x : list())` with a container by value | Yes |

The second row is a real trap, because `int m = std::max(20, 30);` is fine: the value is copied before the semicolon. Extension does not
pass through a function. Prefer a plain variable: `const auto s = make();` costs nothing, because the object is built in place.

#### 2. In the Reference Package
C has pointers only. The convention "pointer means may be null, or output, or array" is written in comments, and the
compiler cannot check it. One case of a dangling address, returning a pointer to a local variable, is an error in that build
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).

#### 3. Worked Example
[value_categories.cpp](../02_example/09_references_and_value_categories/value_categories.cpp) has three overloads of `kind` and prints which one was called:

| Expression | Overload | Why |
|---|---|---|
| `kind(x)` | `int &` | Named, not `const` |
| `kind(c)` with `const int c` | `const int &` | Named, `const` |
| `kind(x + 1)` | `int &&` | Temporary |
| `kind(std::move(x))` | `int &&` | Cast to rvalue |
| `kind(std::move(c))` | `const int &` | `const int &&` does not fit `int &&`: a silent copy |
| `kind(r)` with `int &&r = 5` | `int &` | `r` has a name |

The last two rows cause most surprises in real code. The program ends with a moved string: `target "sensor"`, and the old variable is assigned
again before it is used.

#### 4. Elsewhere

| Language | References and moving |
|---|---|
| C | Pointers only; no moves |
| Rust | `&T`, `&mut T`, with checked lifetimes; assignment moves, and use after a move does not compile |
| Java, Python | Every object variable is a reference that can be redirected |
| Go | Pointers without arithmetic; the garbage collector keeps the target alive |

GCC 13 warns about the `std::max` case with `-Wdangling-reference`. Clang and GCC warn about returned local references with `-Wall`.

**Related**
- [07 Functions and overloading](07_functions_and_overloading.md) · [08 Pointers](08_pointers_and_dynamic_memory.md) · [12 Copy and move](12_copy_and_move.md) · [19 Templates](19_templates.md)

### Summary Section
(I write this part myself, from memory, after practising.)
