---
id: cpp-n-14-inheritance-and-composition
title: Inheritance and composition
kind: concept
packages: [NeoAirMod]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[class.derived], [class.access.base], [class.member.lookup], [class.inhctor.init], [class.mi], [namespace.udecl]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "C.67, C.120, C.129, C.133, C.138", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
status: reviewed
---

# Cornell Notes

## Topic: Inheritance and composition

### Cue Column
- Which sentence tests whether inheritance is right?
- What is inside an object of a derived class?
- What do `public`, `protected` and `private` after the colon mean?
- In which order do constructors and destructors run?
- What is slicing, and how do you prevent it?
- Why does a function in the derived class hide *all* base functions with the same name?
- When does a base class appear twice?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph I["Inheritance: is a"]
        A["TempSensor"] -->|is a| B["Sensor"]
    end
    subgraph C["Composition: has a"]
        D["Controller"] -->|has a| E["Sensor"]
        D -->|has a| F["Filter"]
    end
```
*Say the sentence aloud. "A controller is a filter" sounds wrong, so the filter is a member.*

![A TempSensor contains a complete Sensor and adds its own member. A reference to Sensor still refers to the whole object. A copy into a Sensor takes only the base part.](assets/14_inheritance_and_composition-slicing.svg)
*A reference leads to the whole object. A copy into the base type keeps only the base part.*

**Inheritance** creates a class from an existing one: `class TempSensor : public Sensor`. The derived object *contains* a complete base object,
normally at its start, followed by its own members. Everything the base can do, the derived class can do too, and a `Sensor &` can refer to a `TempSensor`.

**Composition** puts an object into another as a member. It couples less: the user sees only what the outer class offers, and the
part can be exchanged. **Prefer composition**; use public inheritance only if both are true:

1. The derived object can stand in for the base *everywhere*, without surprises. A `Square` that inherits `set_width` and `set_height` from
   `Rectangle` breaks this rule.
2. Somebody uses the objects through the base class, usually with virtual functions ([note 15](15_virtual_functions_and_interfaces.md)).

To reuse code alone is not a good reason.

**Access**

| Member in the base | `: public Base` | `: protected Base` | `: private Base` |
|---|---|---|---|
| `public` | public | protected | private |
| `protected` | protected | protected | private |
| `private` | Not accessible | Not accessible | Not accessible |

Private members of the base exist in the object but cannot be used by the derived class. `protected` *data* gives up encapsulation: every derived class
may break the invariant. Prefer private data with protected functions. Private inheritance means "implemented with"; a member does
that more clearly. The default is `private` for `class` and `public` for `struct`, so always write the word.

**Construction.** Base first, then the members, then the constructor body; destruction in reverse. The initialiser list selects the constructor of the
base. Without an entry the default constructor is used, and if there is none, the code does not compile.

```cpp
class Sensor {
public:
    explicit Sensor(int channel) : channel_{channel} {}
    int channel() const { return channel_; }
private:
    int channel_;
};

class TempSensor : public Sensor {
public:
    TempSensor(int channel, double offset) : Sensor{channel}, offset_{offset} {}
    double celsius(double raw) const { return raw / 10.0 + offset_; }
private:
    double offset_;
};
```

Constructors and assignment are not inherited automatically. `using Sensor::Sensor;` in the derived class takes over the ordinary
constructors. If you write a copy constructor in the derived class, it must call the base version itself:
`: Sensor{other}`; otherwise the base part is default-constructed. With the rule of zero this question does not arise.

**Slicing.** An object variable of type `Base` has room for the base part only:

```cpp
TempSensor t{3, -1.5};
Sensor s = t;                // copies channel_, offset_ is cut off
void show(Sensor by_value);  // the same trap in a call
```

Nothing warns. Pass by reference or pointer, and forbid copying in classes that are made for inheritance (copy functions `= delete`, or
`protected`). For the same reason `std::vector<Sensor>` cannot hold derived objects; use `std::vector<std::unique_ptr<Sensor>>`.

**Name hiding.** If the derived class declares *any* function `write`, all `write` functions of the base are hidden, also those with other
parameters. The compiler looks for the name first and stops at the first class that has it. `using Base::write;` brings them back.
A redefined non-virtual function is chosen by the type of the *variable*, not of the object. `Base::write(x)` calls the
base version explicitly.

**Multiple inheritance** is legal: `class Uart : public Reader, public Writer`. With pure interfaces it is harmless and common. If two bases have
data and a common ancestor, this ancestor exists twice (the "diamond"), and access is ambiguous. `virtual` inheritance makes one of it, at the price of
a more complicated layout and slower access. Avoid the shape.

**Costs.** Without virtual functions inheritance is free: the layout is that of a structure with the base as its first member. An *empty* base class
needs no space, while an empty member needs at least one byte (C++20: `[[no_unique_address]]`).

#### 2. In the Reference Package
C uses composition. A legacy component such as `NeoEGRClgLP_Mon` includes the interfaces it needs through its `_inf.h` hub
([Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md)),
and AUTOSAR components are connected through ports, not derived from each other
([Standardised and abstract interfaces](../../../19_AUTOSAR/01_Layered-Architecture/01_learning/03_standardized_vs_abstract_interfaces.md)).

#### 3. Worked Example
[inheritance.cpp](../02_example/14_inheritance_and_composition/inheritance.cpp) shows slicing and hiding in one run:

```text
size base 4, derived 16
sliced copy: channel 3
port.write(65) -> text "A"
raw.write(65)  -> number 65
controller: 21.5 C
```

1. *Sizes:* 4 bytes for the channel; 4 + 4 padding + 8 for the `double` = 16.
2. *Slicing:* the copy knows its channel. The offset is gone, and `celsius` cannot be called on it.
3. *Hiding:* `Port` has `write(int)`, and `TextPort` adds `write(char)`. `TextPort{}.write(65)` converts 65 to the character `A`, because `write(int)` is
   hidden. `RawPort` has a using declaration, so the better match `write(int)` wins.
4. *Composition:* the controller owns a `TempSensor` and offers one function. Nobody can use a controller as a sensor by accident.

#### 4. Elsewhere

| Language | Inheritance of code | Replacement |
|---|---|---|
| C | None; base structure as first member | Pointer to a structure of functions |
| Java, C# | One base class, many interfaces | Interfaces |
| Python | Multiple, with a defined search order | Duck typing |
| Go | None; embedding of structs | Interfaces, satisfied implicitly |
| Rust | None | Traits, composition |

Go and Rust, the two youngest languages of the table, offer interfaces but no inherited data.

**Related**
- [10 Classes](10_classes_and_encapsulation.md) · [15 Virtual functions and interfaces](15_virtual_functions_and_interfaces.md) · [12 Copy and move](12_copy_and_move.md)

### Summary Section
(I write this part myself, from memory, after practising.)
