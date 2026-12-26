---
id: cpp-n-24-lambdas-and-function-objects
title: Lambdas and function objects
kind: concept
packages: [NeoOs, NeoDSMBas]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[expr.prim.lambda], [expr.prim.lambda.closure], [expr.prim.lambda.capture], [func.wrap.func]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "F.50, F.52, F.53, F.54, T.40", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c", symbols: [Os_Cbk_Set_SystemTimer] }
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
status: reviewed
---

# Cornell Notes

## Topic: Lambdas and function objects

### Cue Column
- What does the compiler make from a lambda?
- What is the difference between `[x]` and `[&x]`?
- When is a captured reference dangerous?
- Why can a lambda without capture be passed to a C function, but not one with capture?
- What do `mutable` and `[p = std::move(p)]` do?
- What does `std::function` cost compared with a template parameter?
- Which three ways are there to give a driver a callback?

### Notes Section

#### 1. Essence

```text
[limit](int x) -> bool { return x > limit; }
 |     |          |      |
 |     |          |      body
 |     |          result type, usually left out
 |     parameters
 capture: which outside variables the body may use
```
*A lambda is a function without a name, written where it is needed.*

![A lambda with limit in the capture stores a copy of 10. A lambda with an ampersand stores a reference. After limit is changed to 50 the two lambdas give different answers for 20.](assets/24_lambdas_and_function_objects-capture.svg)
*The copy keeps the value from the moment of its creation. The reference always sees the current one.*

**What it really is.** The compiler creates a class with `operator()`, and one object of it. An object that can be called like a function
is a *function object*. These two do the same:

```cpp
class Above {
public:
    explicit Above(int limit) : limit_{limit} {}
    bool operator()(int x) const { return x > limit_; }
private:
    int limit_;
};

auto a = Above{50};
auto b = [limit = 50](int x) { return x > limit; };
```

The captured variables are the members of the class. So a lambda with one `int` has the size of an `int`, and calling it is a direct call that
the compiler can inline. Every lambda has its own type without a name; store it with `auto`.

**Capture**

| Form | Meaning |
|---|---|
| `[]` | Nothing; global and static variables can be used anyway |
| `[x]` | Copy of `x`, made when the lambda is *created* |
| `[&x]` | Reference to `x` |
| `[=]`, `[&]` | Everything used, by copy or by reference |
| `[this]` | The pointer to the object; members can be used |
| `[*this]` | A copy of the object (C++17) |
| `[p = std::move(p)]` | A new member with any initial value (C++14) |

**The great trap: a dead reference.** `[&]` is right if the lambda is used *at once*, for example in `std::sort`. If it is stored, for a timer or another
thread, the captured local variables may be gone:

```cpp
std::function<int()> counter()
{
    int n = 0;
    return [&n] { return ++n; };        // undefined behaviour later: n is dead
}
std::function<int()> good_counter()
{
    int n = 0;
    return [n]() mutable { return ++n; };
}
```

The same holds for `[this]` when the object dies before the callback. `[=]` in a member function also captures `this` as a pointer, not the
members; C++20 has deprecated this silent form.

**`mutable`.** `operator()` is `const`, so copies cannot be changed. `mutable` removes that. The change affects the copy inside the lambda,
never the original.

**Generic lambdas** have `auto` parameters: `[](const auto &a, const auto &b) { return a.id < b.id; }`. The `operator()` is then a template.

**Used at once.** `const int mode = [&] { if (a) return 1; if (b) return 2; return 0; }();` The brackets at the end call the lambda. This makes a
variable `const` although its calculation needs several steps.

**Passing a callable**

| Parameter | Accepts | Cost |
|---|---|---|
| `template <typename F> void each(F f)` | Everything | Inlined; one version per type |
| `void (*f)(int)` | Functions and lambdas *without* capture | One indirect call, 4 bytes |
| `std::function<void(int)>` | Everything that can be copied | 16 bytes (32-bit libstdc++), indirect call, heap for large captures |

A lambda without capture converts to a function pointer. With capture there is data to carry, and a plain address has no room for it.
`std::function` hides the type of the callable ("type erasure"). Small captures lie inside the object; larger ones go to the heap.
Calling an empty one throws `std::bad_function_call`. With C++23 there is `std::move_only_function` for callables that cannot be copied.

**C interfaces** solve the missing data with a `void *` that is passed back:

```cpp
extern "C" void timer_start(void (*cb)(void *), void *ctx);

class Blinker {
public:
    void start() { timer_start([](void *self) { static_cast<Blinker *>(self)->toggle(); }, this); }
private:
    void toggle() { on_ = !on_; }
    bool on_{false};
};
```

This is the most frequent pattern on microcontrollers: no heap, four bytes for the function and four for the object. It works in practice on all common compilers,
although strictly a lambda's pointer has C++ linkage; a `static` member function has the same limit.

**Ready-made function objects:** `std::less<>`, `std::greater<>`, `std::plus<>`. `std::bind` is old; a lambda is easier to read.

#### 2. In the Reference Package
Callbacks there are bound by name or by configuration. The OS calls functions such as `Os_Cbk_Set_SystemTimer` with the counter name inside
the function name, and `Det_ReportError` calls the configured error hooks
([C: function pointers and callbacks](../../01_C/01_learning/26_function_pointers_and_callbacks.md)). Everything is fixed before linking, which is closest to
the template row of the table: the target of the call is known at build time.

#### 3. Worked Example
[callbacks.cpp](../02_example/24_lambdas_and_function_objects/callbacks.cpp) registers handlers in a small event table:

```text
copy sees 10, reference sees 20
counter: 1 2 3, original n: 0
event 1: led on
event 1: total 5
event 1: total 12
context pointer: blinker toggled 2 times
```

1. *Copy or reference:* a variable changes from 10 to 20 after both lambdas are made. The copy has kept the old value.
2. *State:* the `mutable` lambda counts in its own copy.
3. *Table:* one handler refers to `led`, the other to `total`. They have different types, and `std::function` stores both in one vector. Both variables live longer than the
   table is used, so the references are safe.
4. *Without `std::function`:* the last line uses a function pointer and a context pointer as in the C pattern above.

#### 4. Elsewhere

| Language | Form | Capture |
|---|---|---|
| C | Function pointer plus `void *` | By hand |
| Python | `lambda x: x > limit` | Always the variable, not its value |
| Rust | `\|x\| x > limit`, with `move` for a copy or move | Lifetime checked by the compiler |
| Go | `func(x int) bool { … }` | By reference; the variable moves to the heap if needed |
| Java | `x -> x > limit` | Only variables that never change |

**Related**
- [08 Pointers](08_pointers_and_dynamic_memory.md) · [13 Operator overloading](13_operator_overloading.md) · [15 Interfaces](15_virtual_functions_and_interfaces.md) · [23 Algorithms](23_iterators_and_algorithms.md)

### Summary Section
(I write this part myself, from memory, after practising.)
