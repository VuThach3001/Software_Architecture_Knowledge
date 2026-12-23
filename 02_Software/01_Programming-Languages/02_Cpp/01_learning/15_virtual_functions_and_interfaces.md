---
id: cpp-n-15-virtual-functions-and-interfaces
title: Virtual functions and interfaces
kind: concept
packages: [NeoOs]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[class.virtual], [class.abstract], [class.dtor], [class.cdtor], [expr.dynamic.cast]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "Itanium C++ ABI", section: "2.5 Virtual Table Layout", url: "https://itanium-cxx-abi.github.io/cxx-abi/abi.html" }
    - { title: "C++ Core Guidelines", section: "C.35, C.82, C.121, C.127, C.128, C.140", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c", symbols: [Os_Cbk_Set_SystemTimer] }
status: draft
---

# Cornell Notes

## Topic: Virtual functions and interfaces

### Cue Column
- Static and dynamic binding: what decides which function is called?
- What is a vtable, and where is the pointer to it?
- What does `override` find that you would not see?
- When must a destructor be virtual?
- What makes a class abstract, and what is an interface?
- Which function runs when a constructor calls a virtual function?
- What does a virtual call cost, and what are the alternatives?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    P["Sensor *s"] --> O["AdcSensor object<br/>vptr | channel_"]
    O -->|vptr| V["vtable of AdcSensor<br/>(constant, in flash)"]
    V -->|"slot 0"| F1["AdcSensor::read"]
    V -->|"slot 1"| F2["Sensor::name"]
```
*Each object of a polymorphic class carries one hidden pointer. It leads to a table of function addresses, one table per class.*

**Dynamic binding.** For a normal member function the type of the *variable* decides, at compile time. For a `virtual` function called through a pointer or
reference, the type of the *object* decides, at run time. This lets code that knows only the base class work with classes that are
written later.

```cpp
class Sensor {
public:
    virtual ~Sensor() = default;
    virtual int read() = 0;                          // pure: no body here
    virtual const char *name() const { return "sensor"; }
};

class AdcSensor final : public Sensor {
public:
    explicit AdcSensor(int channel) : channel_{channel} {}
    int read() override { return 100 * channel_; }
private:
    int channel_;
};
int doubled(Sensor &s) { return 2 * s.read(); }      // works for every sensor
```

Three things are needed together: inheritance, a `virtual` function, and a pointer or reference to the base. With a base *object* the derived part is
sliced off ([note 14](14_inheritance_and_composition.md)).

**`override` and `final`.** A function overrides only if name, parameters and `const` match; the return type must match too, or be a pointer or reference to a more
derived class. A small difference, such as a missing `const`, creates a *new* function, and the base version is still called. With `override` this is a
compile error. Write it always. `final` forbids further overriding or derivation, and lets the compiler replace the virtual call by a direct one.

**Virtual destructor.** `delete base_pointer;` with a non-virtual destructor in the base is undefined; usually the derived part is not cleaned up. The
rule: a class with virtual functions has either a public virtual destructor, or a protected non-virtual one, which forbids deletion through
the base. The second is attractive for targets without a heap.

**Abstract classes and interfaces.** `= 0` makes a function *pure virtual* and the class *abstract*: no objects of it can exist, and a derived class
stays abstract until all pure functions are overridden. A class with only pure virtual functions and a destructor is what other languages call an *interface*.

**An interface is a seam for tests.** Code that takes a `Sensor &` runs on the PC with a `FakeSensor`, and on the target with the real one. This is
often the best reason for virtual functions in embedded software.

**Four traps**
- *Calls in the constructor.* While the base constructor runs, the object *is* a base object. A virtual call reaches the base version, never the
  derived one, because the derived members do not exist yet. The same holds in the destructor.
- *Default arguments* are taken from the type of the variable, the body from the object. Do not change them in an override.
- *Arrays.* `Base *p` that points to an array of derived objects steps with the wrong size.
- *`dynamic_cast`* asks for the real type at run time. It needs RTTI (often switched off with `-fno-rtti`), and many such questions are a sign
  that a virtual function is missing.

**What it costs**

| Item | Typical cost on a 32-bit CPU |
|---|---|
| Each object | 4 bytes for the vtable pointer |
| Each class | One table in flash: 4 bytes per virtual function, plus 8 bytes at its start |
| Each call | Two loads and an indirect branch |
| Lost | Inlining, unless the compiler knows the type |

The table is constant data, so it can stay in flash. The larger loss is the same as with function pointers: the compiler and the tools for stack depth
do not see the target of the call.

**Alternatives without run-time choice.** If the type is known when the program is built, a template parameter gives the same
flexibility with direct calls ([note 19](19_templates.md)). If the set of types is closed, `std::variant` with `std::visit` stores the
object in place, without a heap.

#### 2. In the Reference Package
C builds the same thing by name or by hand. The OS calls functions such as `Os_Cbk_Set_SystemTimer`, and the shell implements them: an interface, bound by the linker
([Target port layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).
A table of function pointers is a hand-made vtable ([C note 26](../../01_C/01_learning/26_function_pointers_and_callbacks.md)).

#### 3. Worked Example
[sensor_interface.cpp](../02_example/15_virtual_functions_and_interfaces/sensor_interface.cpp) contains an over-temperature check that knows only the
interface:

```text
real sensor: ok
fake sensor at 130: alarm
fake sensor at 90: ok
constructor calls Base::id, later call gives Derived::id
```

1. `too_hot(Sensor &)` is tested with a fake that returns any wanted value. Nobody has to heat a board to 130 °C.
2. The fake is a local object. There is no `new`, so the interface can have a protected destructor.
3. The last line shows the constructor trap.

*Size on a Cortex-M4 (GCC 10, `-Os`):* a class with one `int` needs 4 bytes, with a virtual function 8. The call `s.read()` compiles to
`ldr r3, [r0]`, `ldr r3, [r3, #0]`, `bx r3` when it is the last action of a function.

#### 4. Elsewhere

| Language | Dynamic dispatch |
|---|---|
| C | Structure of function pointers, `struct file_operations` in Linux |
| Java, Python | Default for all methods |
| Rust | `&dyn Trait`: the table pointer lies beside the object pointer, not in the object |
| Go | Interface value: type and data pointer; satisfied without declaration |

**Related**
- [14 Inheritance](14_inheritance_and_composition.md) · [16 Smart pointers](16_raii_and_smart_pointers.md) · [19 Templates](19_templates.md) · [25 C++ on microcontrollers](25_cpp_on_microcontrollers.md)
- [TDD and unit testing (topic)](../../../09_Testing/01_TDD-and-Unit-Testing/README.md)

### Summary Section
(I write this part myself, from memory, after practising.)
