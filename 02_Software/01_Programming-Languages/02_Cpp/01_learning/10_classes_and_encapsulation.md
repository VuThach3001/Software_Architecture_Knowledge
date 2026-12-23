---
id: cpp-n-10-classes-and-encapsulation
title: Classes and encapsulation
kind: concept
packages: [NeoAirMod]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[class.mem], [class.access], [class.this], [class.static], [class.friend]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "C.1-C.4, C.8, C.9, C.131, Con.2", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
status: draft
---

# Cornell Notes

## Topic: Classes and encapsulation

### Cue Column
- What is an invariant, and why does it need `private`?
- What does a member function receive that you do not see?
- Why should `get()` be marked `const`?
- What belongs to the class and not to an object?
- `struct` or `class`: what is the technical difference, and what the usual one?
- What does `friend` allow, and when is it justified?
- How much memory does a class cost compared with a C structure?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    U["User code"] -->|"public:<br/>set_limits(), update(), on()"| K
    subgraph K["class Hysteresis"]
        M["Member functions<br/>keep the rule low < high"] --> D["private:<br/>low_, high_, on_"]
    end
    U -. "no access" .-x D
```
*The user reaches the data only through functions. So the rule "low is below high" can be checked in one place.*

**A class is a type that joins data with the functions that work on it.** An *object* is one instance with its own data. In C the same
design is a structure plus functions with a pointer to it. What C++ adds is protection by the compiler.

**The reason for `private` is the invariant:** a condition that is true between any two calls, such as "low is less than high" or "size is
at most capacity". If the data were public, every line of the program could break it. With private data only the member functions can, and
you have to check only them. A class without an invariant needs no private data; make it a plain `struct`.

```cpp
class Hysteresis {
public:
    Hysteresis(int low, int high) : low_{low}, high_{high} { assert(low < high); }

    bool update(int value)                   // changes the state
    {
        if (value >= high_) { on_ = true; }
        if (value <= low_)  { on_ = false; }
        return on_;
    }
    bool on() const { return on_; }          // promises not to change it
private:
    int low_, high_;
    bool on_{false};
};
```

**Access levels**

| Level | Who may use the member |
|---|---|
| `public` | Everybody |
| `protected` | The class, its friends and derived classes ([note 14](14_inheritance_and_composition.md)) |
| `private` | The class and its friends |

Access works per *class*, not per object: a member function may read the private data of another object of the same class. It is a check of
the compiler, not protection of memory. A wild pointer still reaches everything.

**The hidden parameter `this`.** `h.update(42)` is compiled like `update(&h, 42)`. Inside, `this` is the pointer to the object, and
`high_` means `this->high_`. You write `this` only to tell a member from a parameter with the same name, or to return the object itself with
`return *this;`.

**`const` member functions.** The `const` after the parameter list promises that the object is not changed. Only such functions can be called on
a `const` object or through a `const T &`. Because large objects are usually passed that way, a forgotten `const` makes
a class hard to use. Mark every reading function. A `mutable` member may change in spite of it, for example a mutex or a cache.

**Static members** belong to the class:

- A `static` data member exists once, like a global with a class name: `inline static int count_ = 0;` (C++17; before, it needed a
  definition in one `.cpp` file).
- A `static` member function has no `this`, so it can use only static data. Its address is an ordinary function pointer, which makes it
  the usual bridge to C callbacks.

**Where the code goes.** The class definition goes in the header. Short functions can stay inside and are then implicitly `inline`. Longer bodies
stand in the `.cpp` file as `bool Hysteresis::update(int value) { … }`. Private members are visible in the header, so a change of them means
that all users must be compiled again.

**`struct` or `class`?** Technically only the default differs: `public` for `struct`, `private` for `class`, also for inheritance. By
convention a `struct` is a bundle of values that may change independently, and a `class` guards an invariant.

**`friend`** gives one named function or class access to the private part. The class grants it itself. It is not mutual, not transitive and not
inherited. Good uses are an operator that needs two objects ([note 13](13_operator_overloading.md)), or a closely coupled helper. If
many friends are needed, the class boundary is in the wrong place.

**Getters and setters for everything** are a warning sign. `set_low()` and `set_high()` alone cannot keep `low < high`; one function
`set_limits(low, high)` can. Offer operations, not data fields.

**What it costs.** Non-virtual functions are stored once and add nothing to the object. `Hysteresis` has exactly the size of a C structure with two
`int` and one `bool`: 12 bytes with a 4-byte `int`. Padding rules are the same as in C.

#### 2. In the Reference Package
C code can hide data by file. A legacy component such as `NeoEGRClgLP_Mon` keeps its state `static` in a `_priv.h` header and offers functions in
`_pub.h` ([Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md)).
That gives one instance per component. A class allows many instances with the same protection.

#### 3. Worked Example
[hysteresis.cpp](../02_example/10_classes_and_encapsulation/hysteresis.cpp) controls a fan: on at 80 °C, off at 70 °C.

| Temperature | 65 | 75 | 82 | 75 | 69 | 75 |
|---|---|---|---|---|---|---|
| Fan | off | off | **on** | on | **off** | off |

1. The same input, 75, gives different answers. The object remembers its state in `on_`.
2. Two objects, one for the fan and one for a pump, do not disturb each other. With `static` variables in a C file you would need
   a second copy of the code or a structure.
3. `set_limits(90, 80)` is refused and returns `false`; the old limits stay. No user can create an impossible state.
4. The output line `size 12` confirms that the class has no hidden overhead.

#### 4. Elsewhere

| Language | Hiding | Hidden parameter |
|---|---|---|
| C | Opaque pointer: the structure is defined only in the `.c` file ([C note 30](../../01_C/01_learning/30_abstract_data_types_and_linked_lists.md)) | Written by hand |
| Python | Convention: `_name` | `self`, visible |
| Java | `private`, per class | `this` |
| Go | Lower-case names, per package | Named receiver |
| Rust | Private by default, per module | `self`, `&self`, `&mut self` |

**Related**
- [11 Constructors and destructors](11_constructors_and_destructors.md) · [13 Operator overloading](13_operator_overloading.md) · [14 Inheritance and composition](14_inheritance_and_composition.md)
- [C: abstract data types](../../01_C/01_learning/30_abstract_data_types_and_linked_lists.md)

### Summary Section
(I write this part myself, from memory, after practising.)
