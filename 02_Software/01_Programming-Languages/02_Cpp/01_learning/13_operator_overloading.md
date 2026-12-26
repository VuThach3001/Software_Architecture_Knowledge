---
id: cpp-n-13-operator-overloading
title: Operator overloading
kind: concept
packages: [NeoCdGen]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[over.oper], [over.binary], [over.inc], [over.literal], [class.conv.fct]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[class.compare], [over.match.oper]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "C++ Core Guidelines", section: "C.160-C.168", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen" }
status: reviewed
---

# Cornell Notes

## Topic: Operator overloading

### Cue Column
- What does the compiler turn `a + b` into?
- Which operators cannot be overloaded, and what can never be changed?
- When is an operator a member, when a free function?
- Why is `+` usually built on `+=`?
- How do you tell `++x` from `x++` in a declaration?
- What does `<=>` save you?
- How can a type prevent volts and amperes from being added?

### Notes Section

#### 1. Essence

| Operator | Member or free | Usual signature for a type `T` |
|---|---|---|
| `=`, `[]`, `()`, `->` | Must be a member | `T &operator=(const T &)` |
| `+=`, `-=`, `++`, `--` | Member: changes the object | `T &operator+=(const T &)` |
| `+`, `-`, `*`, `==`, `<=>` | Free (often `friend`): both sides equal | `T operator+(T a, const T &b)` |
| `<<`, `>>` for streams | Must be free: the left side is the stream | `std::ostream &operator<<(std::ostream &, const T &)` |
| Conversion | Member | `explicit operator bool() const` |

*An operator that changes its left side is a member. An operator that treats both sides alike is a free function.*

![For own types the compiler turns operators into function calls. Precedence stays as in arithmetic: first operator times, then operator plus.](assets/13_operator_overloading-chain.svg)
*The compiler reads the expression as in arithmetic and calls one function per operator.*

**An operator is a function with a special name.** For class types, `a + b` becomes `a.operator+(b)` or `operator+(a, b)`, chosen by the normal
rules of overload resolution. After inlining, a small operator costs the same as the calculation written by hand.

**The limits.** At least one operand must have a class or enumeration type; `int + int` cannot be changed. You cannot invent operators, and
precedence, grouping and the number of operands stay as they are. Not overloadable are `::`, `.`, `.*`, `?:` and `sizeof`. `&&`, `||` and `,`
can be overloaded but should not be: `&&` and `||` lose their short circuit.

**Why free functions for `+`?** On a member only the right side can be converted. With `Volt(double)` as an implicit constructor and a member
`operator+`, `v + 1.0` works and `1.0 + v` does not. A free function treats both alike.

**`+` from `+=`.** Write the logic once:

```cpp
class Volt {
public:
    constexpr explicit Volt(double v) : v_{v} {}
    constexpr Volt &operator+=(Volt o) { v_ += o.v_; return *this; }
    friend constexpr Volt operator+(Volt a, Volt b) { return a += b; }
    friend constexpr auto operator<=>(const Volt &, const Volt &) = default;  // C++20
    friend std::ostream &operator<<(std::ostream &os, Volt x) { return os << x.v_ << " V"; }
private:
    double v_;
};
```

Compound operators and `++x` return `*this` by reference, so `(a += b) += c` behaves as for numbers. `+` returns a new value. `<<` returns the
stream, so outputs can be chained. A `friend` function defined inside the class is found only through its arguments and does not
disturb other code.

**Prefix and postfix.** The unused `int` marks the postfix form:

```cpp
class Tick {
public:
    Tick &operator++() { ++n_; return *this; }                       // ++t
    Tick operator++(int) { Tick old = *this; ++n_; return old; }     // t++: needs a copy
    unsigned value() const { return n_; }
private:
    unsigned n_{0};
};
```

**Comparison.** Before C++20 a complete type needed six operators. Now a defaulted `<=>` compares member by member in the order of declaration and gives
`<`, `<=`, `>`, `>=`; the defaulted form also brings `==` and `!=`. If you write `<=>` yourself, write `==` too.

**Conversion operators** should be `explicit`. `explicit operator bool() const` allows `if (handle)` but refuses `int n = handle;`.
Without `explicit`, two handles could be added as if they were numbers.

**Subscript.** A container has two versions, one for reading and one for writing: `int operator[](std::size_t i) const` and
`int &operator[](std::size_t i)`.

**When to use it.** Only where the meaning is obvious: numbers with units, vectors and matrices, iterators, smart pointers, strings. `a + b` must not
change `a`, and `==` must fit `<`. For everything else a function with a name is clearer: `bus.send(frame)`, not `bus << frame`.

**Strong types: the best use in embedded code.** A physical quantity gets its own type and offers only the operations that make sense. Volt
times ampere gives watt, volt plus ampere does not compile. A *user-defined literal* makes constants readable: `3.3_V`. The suffix must begin with an underscore;
the others are reserved for the standard library, such as `10ms` from `<chrono>`.

**Common mistakes**
- Returning a reference to a local variable from `operator+`.
- Forgetting `const` on operators that only read. They then do not work for constants.
- Overloading `==` for floating-point members without thinking about rounding.

#### 2. In the Reference Package
C uses macros and functions for such arithmetic: generated code calls service macros from `NeoCdGen`, for example additions with limitation
([Model-generated application code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/08_model_generated_application_code.md)).
Unit and scaling are written in the data description, not in the C type, so the compiler cannot find a wrong unit.

#### 3. Worked Example
[units.cpp](../02_example/13_operator_overloading/units.cpp) defines `Volt`, `Ampere` and `Watt`:

```text
sum   : 5.1 V
power : 10.2 W
3.3 V < 5 V : true
sizeof(Volt) == sizeof(double) : true
```

| Expression | Type | Compiles |
|---|---|---|
| `3.3_V + 1.8_V` | `Volt` | Yes: 5.1 V |
| `(3.3_V + 1.8_V) * 2.0_A` | `Watt` | Yes: 10.2 W |
| `3.3_V + 2.0_A` | – | **No**: no such operator |
| `Volt v = 3.3;` | – | **No**: `explicit` |

The checks cost nothing at run time: the object is as large as a `double`, and all operators are `constexpr`, so the compiler evaluates the
constants. The program proves this with a `static_assert`.

#### 4. Elsewhere

| Language | Operators for own types |
|---|---|
| C, Go, Java | No |
| Python | Methods with fixed names: `__add__`, `__eq__`, `__lt__` |
| Rust | Traits `Add`, `PartialOrd`; the assignment cannot be changed |
| Ada, F# | Units or distinct number types are part of the language |

Libraries for complete unit systems exist, for example `mp-units`; `std::chrono` does the same for time.

**Related**
- [07 Overload resolution](07_functions_and_overloading.md) · [12 Assignment](12_copy_and_move.md) · [18 Streams](18_streams_and_files.md) · [20 constexpr](20_constexpr_and_compile_time.md)
- [C: fixed-point arithmetic](../../01_C/01_learning/06_fixed_point_arithmetic.md)

### Summary Section
(I write this part myself, from memory, after practising.)
