---
id: python-n-08-classes-dataclasses-and-type-hints
title: Classes, data classes and type hints
kind: concept
sources:
  ref:
    - { title: "Python 3.14 tutorial", section: "9 Classes", url: "https://docs.python.org/3.14/tutorial/classes.html" }
    - { title: "Python 3.14 library reference", section: "dataclasses: Module contents; Post-init processing; Frozen instances; Mutable default values", url: "https://docs.python.org/3.14/library/dataclasses.html" }
    - { title: "Python 3.14 library reference", section: "typing: Nominal vs structural subtyping; Protocols", url: "https://docs.python.org/3.14/library/typing.html" }
    - { title: "Python 3.14 library reference", section: "enum", url: "https://docs.python.org/3.14/library/enum.html" }
    - { title: "What's New in Python 3.14", section: "PEP 649 & PEP 749: Deferred evaluation of annotations", url: "https://docs.python.org/3.14/whatsnew/3.14.html" }
status: reviewed
---

# Cornell Notes

## Topic: Classes, data classes and type hints

### Cue Column
- What is `self`, and who passes it?
- What is the difference between an attribute of the class and one of the object?
- Which methods does `@dataclass` write for you?
- What does `frozen=True` allow that a normal data class does not?
- Do type hints change what the program does?
- What is a `Protocol`, and how does it differ from a base class?
- When do you *not* need a class?

### Notes Section

#### 1. Essence

**A class** joins data with the functions that work on it:

```python
class Port:
    def __init__(self, name):
        self.name = name         # an attribute of this object
        self._open = False       # _ : private by convention

    def open(self):
        self._open = True
```

`p.open()` is a short form of `Port.open(p)`: the object becomes the first parameter, `self`. Without `self.` a name in a method is a normal local or global name, never an attribute.

**Class attribute or object attribute.** A name that is assigned directly in the class body belongs to the class, and all objects share it. That is fine for constants. For a list it is a trap: `values = []` in the class body is one list for all objects.
Create it in `__init__`.

**Data classes** write the routine code. From the fields `@dataclass` makes `__init__`, `__repr__` (a readable output) and `__eq__` (compare by value):

```python
@dataclass(frozen=True, slots=True)
class Signal:
    name: str
    factor: float = 1.0
    offset: float = 0.0

    def __post_init__(self):
        if self.factor == 0:
            raise ValueError("factor must not be 0")
```

![Calling a frozen data class runs the written init and the check; an assignment is refused, and replace makes a second object](assets/08_classes_dataclasses_and_type_hints-frozen.svg)
*The object is complete and checked from the start, and it stays as it is.*

| Option or function | Effect |
|---|---|
| `frozen=True` | Assigning to a field raises `FrozenInstanceError`; the object can be a dict key |
| `slots=True` | No other attributes; a wrong name such as `s.factr = 2` is an error; less memory |
| `kw_only=True` | All fields must be given by name |
| `field(default_factory=list)` | A new list for each object |
| `__post_init__` | Runs after `__init__`: the place for checks |
| `replace(s, factor=2)` | A changed copy; the checks run again |

A plain `= []` as a default is refused with a `ValueError`, so the trap of the class attribute cannot happen here. A normal data class (not frozen) cannot be a dict key, because its value could change.

**Which one?**

| You have | Take |
|---|---|
| One result with two or three values | Tuple |
| Records with named fields | Data class |
| A fixed set of choices | `Enum` |
| State that several functions change | Normal class |
| Only functions | A module; no class needed |

**Properties.** `@property` turns a method into something that is read like an attribute, for example `signal.maximum`. So you can start with a plain attribute and add a computation later, without changing the users.

**Inheritance** says "is a". Prefer to *hold* another object ("has a"), when you only want to use its functions. `super().__init__(...)` calls the constructor of the base class; without that call its attributes do not exist.

**Type hints** are comments with a fixed form:

```python
def load(path: Path, limit: int | None = None) -> dict[int, bytes]: ...
```

Python does **not** check them. `Signal("X", factor="abc")` runs, and the error comes later at another place. A type checker (`mypy`, `pyright`) reads the hints without running the program and reports the wrong call.
Editors use the same hints to complete names. Add hints first at the borders: function parameters, results and data classes. Inside a function the checker knows most types itself.

| Hint | Meaning |
|---|---|
| `list[int]`, `dict[str, int]` | Container and content |
| `int \| None` | May be missing; the checker demands a test before use |
| `Iterable[str]` | Anything to loop over; better than `list` for parameters |
| `Callable[[int], bool]` | A function: `int` in, `bool` out |
| `Any` | Switches the check off |

Since Python 3.14, annotations are evaluated only when somebody asks for them. A hint can therefore name a class that is defined further down. Older versions need quotes around the name.

**Protocol: an interface that fits by shape.** The class does not have to name the protocol. It only has to have the methods:

```mermaid
flowchart LR
    R["report(signal, raw, sink)"] -->|"needs"| P["Protocol Sink<br/>write(signal, value)"]
    C["CsvSink"] -.->|"has write, fits"| P
    M["MemorySink, for tests"] -.->|"has write, fits"| P
    classDef p fill:#e6d9ff,stroke:#7d5fb2
    class P p
```
*The function asks for what it uses, not for a certain class. So a test can pass its own small object.*

At run time Python needs no protocol: it calls `write` and sees whether it works ("duck typing"). The protocol tells the type checker and the reader what is expected.

#### 2. In the Reference Package
No note describes classes in the Python scripts there. The idea of a described signal is known from the A2L file: raw value, conversion and unit belong together
([A2L](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/05_a2l.md)). In C the same data would be a constant structure
([C note 12](../../01_C/01_learning/12_typedef_and_initializers.md)).

#### 3. Worked Example
[signals.py](../02_example/08_classes_dataclasses_and_type_hints/signals.py) has a frozen signal and two outputs. Part of its output:

```text
equal: True, usable as a dict key: True
raw 170 -> 45.0 degC
changed: FrozenInstanceError
checked: factor must not be 0
hints are not checked at run time: factor='x'
OilTemp;45.0;degC
memory: ['OilTemp=45.0']
shared list: [1, 2], own lists: [1] [2]
```

1. `replace(oil)` gives a second object with equal values: `==` is true, `is` would be false.
2. `replace(oil, factor=0)` runs `__post_init__` again and is refused.
3. The wrong type `factor='x'` is accepted. Only a type checker, or a check of your own, finds it.
4. `CsvSink` and `MemorySink` have no common base class. `report` works with both.
5. In `Shared` the list belongs to the class, so both objects write into the same one.

The hints were not checked with a type checker here, because none was installed.

#### 4. Elsewhere

| Python | C | C++ | Go | Rust |
|---|---|---|---|---|
| Data class | `struct` | `struct` | `struct` | `struct` with `derive` |
| `Protocol` | Structure of function pointers | Abstract class, concept | Interface (also by shape) | Trait (named explicitly) |
| Type hint | Checked by the compiler | Checked | Checked | Checked |

**Related**
- [03 Names and objects](03_types_collections_and_loops.md) · [04 Functions](04_functions_modules_and_scope.md) · [10 Fakes in tests](10_testing_with_pytest.md)
- [C: function pointers and callbacks](../../01_C/01_learning/26_function_pointers_and_callbacks.md)

### Summary Section
(I write this part myself, from memory, after practising.)
