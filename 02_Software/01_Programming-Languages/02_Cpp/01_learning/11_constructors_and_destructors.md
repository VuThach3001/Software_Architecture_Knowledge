---
id: cpp-n-11-constructors-and-destructors
title: Constructors and destructors
kind: concept
packages: [NeoBswLib]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[class.ctor], [class.dtor], [class.base.init], [class.conv.ctor], [dcl.init.aggr], [stmt.jump]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "C.30, C.31, C.41-C.51", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main" }
status: reviewed
---

# Cornell Notes

## Topic: Constructors and destructors

### Cue Column
- Which three phases does the construction of an object have?
- What decides the order in which members are initialised?
- What must stand in the initialiser list and cannot be done in the body?
- When does the compiler write the default constructor for you?
- What does `explicit` prevent?
- When exactly does a destructor run, and in which order?
- What should a constructor of a driver not do?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant S as Scope
    participant O as Object
    S->>O: memory is available
    Note over O: 1. base classes
    Note over O: 2. members, in the order of their declaration
    Note over O: 3. body of the constructor
    S->>O: use
    Note over S: end of the block, return or exception
    Note over O: destructor body, then members and bases in reverse
```
*What was built last is taken down first. Nobody has to call the destructor.*

![Object a is created, then object b. At the closing brace b is destroyed first, then a, without any call in the code.](assets/11_constructors_and_destructors-order.svg)
*Two objects in one block. The closing brace takes them down in reverse order, so `b` can rely on `a` until its own end.*

**A constructor turns raw memory into a valid object.** It has the name of the class and no return type, and there may be several. After it has
finished, the invariant holds. An `init()` function that users must call afterwards is a second-best solution, because it can be forgotten.

**Initialiser list.** Members are initialised *before* the body runs. The list after the colon says with what:

```cpp
class Channel {
public:
    explicit Channel(int number, std::string name = "none")
        : number_{number}, name_{std::move(name)} {}
    Channel() : Channel{0} {}               // delegates to the other constructor
private:
    const int number_;
    std::string name_;
    int errors_{0};                          // default member initialiser
};
```

- An assignment in the body comes too late: the member is first created empty and then assigned. For `std::string` that is wasted work; for `const`
  members, references and members without a default constructor it does not compile.
- **The order is that of the declaration in the class**, not of the list. With members `int size_; int half_;` and the list
  `half_{n / 2}, size_{half_ * 2}`, `size_` is set first and reads an uninitialised `half_`. `-Wall` warns (`-Wreorder`).
- A *default member initialiser* (`errors_{0}`) is used if the constructor does not mention the member. It keeps many constructors short.

**The default constructor** takes no arguments. The compiler writes one only if you declare *no* constructor at all. `Channel() = default;`
brings it back. Its version initialises members of class type, but leaves an `int` without initialiser indeterminate.

**`explicit`.** A constructor that can be called with one argument also defines an implicit conversion. With `Buffer(int size)`, the call
`send(100)` would compile for `void send(const Buffer &)` and create a buffer of 100 bytes. `explicit` forbids this. Use it for every
such constructor, unless the conversion is really wanted.

**Aggregates.** A `struct` with only public members and no constructor needs none: `Point p{1, 2};` fills the members in order, and
missing ones get their default. C++20 allows names: `Point p{.x = 1, .y = 2};`.

**The destructor `~T()`** releases what the object owns. There is exactly one, without parameters. It runs automatically:

| Object | Destructor runs |
|---|---|
| Local variable | At the end of its block, also with `return`, `break` or an exception |
| Temporary | At the end of the complete expression |
| Member | After the destructor body of its owner |
| Created with `new` | At `delete` only |
| `static` or global | After `main` returns, in reverse order |

It does **not** run after `abort`, a reset or `std::quick_exit`, and `std::exit` skips the local variables. If a constructor throws, the object never
existed: its destructor does not run, but the members that were already complete are destroyed.

**If a class has nothing to release, write no destructor.** Members such as `std::string` clean up themselves. A class that needs a destructor
nearly always needs decisions about copying too ([note 12](12_copy_and_move.md)). This automatic clean-up is the basis of RAII
([note 16](16_raii_and_smart_pointers.md)).

**Embedded viewpoint**
- A global driver object is constructed before `main`, often before the clock is configured. So let the constructor only store
  addresses and settings, and touch the hardware in an explicit `start()`. A `constexpr` constructor needs no start-up code at all.
- A constructor cannot return an error code. Without exceptions, use a factory function that returns `std::optional<T>` or a status, or keep the
  constructor so simple that it cannot fail.
- On a target `main` never ends, so destructors of global objects never run. The compiler still adds code that registers them, unless
  the destructor is trivial.

#### 2. In the Reference Package
C has no constructors, so the order is written out. The start-up code sets the stacks and initialises RAM before any application code
([RAM initialisation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)),
and AUTOSAR modules have `_Init` functions that `EcuM` and `BswM` call from lists
([Main functions and initialisation](../../../19_AUTOSAR/05_BSW-General/01_learning/05_main_functions_and_init.md)). The advantage of that form is that the order can be read in one place.

#### 3. Worked Example
[lifetime.cpp](../02_example/11_constructors_and_destructors/lifetime.cpp) prints a line for each construction (`+`) and destruction (`-`):

```text
+clock +port +driver ready
+local
-local
-driver -port -clock
```

1. `Driver` declares `clock_` before `port_`. So the clock is built first, although the initialiser list could name them in any order.
2. The text `ready` comes from the constructor body: all members exist by then.
3. `local` lives in an inner block and dies at its brace, before the rest.
4. At the end the exact reverse order runs: driver body, port, clock. The port can therefore still use the clock while it shuts down.

Point 4 is the practical reason for the rule: what was built *on top of* something is removed first.

#### 4. Elsewhere

| Language | Initialisation | Clean-up |
|---|---|---|
| C | Function by convention | Function by convention, `goto` clean-up |
| Rust | Struct expression, `new()` by convention | `Drop`, at the same points as in C++ |
| Java, C# | Constructors | Garbage collector; `try`-with-resources, `using` |
| Python | `__init__` | `with` statement; `__del__` is not reliable |
| Go | Composite literal, `NewX()` | `defer` |

**Related**
- [10 Classes](10_classes_and_encapsulation.md) · [12 Copy and move](12_copy_and_move.md) · [16 RAII](16_raii_and_smart_pointers.md) · [01 Start-up before main](01_program_structure_and_compilation.md)

### Summary Section
(I write this part myself, from memory, after practising.)
