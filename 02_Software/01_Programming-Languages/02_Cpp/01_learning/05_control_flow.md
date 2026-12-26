---
id: cpp-n-05-control-flow
title: Control flow
kind: concept
packages: [NeoOs]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[stmt.select], [stmt.iter], [stmt.ranged], [dcl.attr.fallthrough], [intro.progress]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "GCC manual", section: "Warning Options", url: "https://gcc.gnu.org/onlinedocs/gcc/Warning-Options.html" }
    - { title: "C++ Core Guidelines", section: "ES.70-ES.79", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c" }
status: reviewed
---

# Cornell Notes

## Topic: Control flow

### Cue Column
- When do you choose `if`, `switch`, `?:` or a table?
- How does the compiler tell you that a `switch` misses a state?
- What does `if (auto it = …; condition)` limit?
- What does a range-based `for` turn into, and when does it copy?
- Why does a loop that counts down with an unsigned variable never end?
- What is dangerous about waiting for a flag in a `while` loop?

### Notes Section

#### 1. Essence

| You want to | Statement | Watch out |
|---|---|---|
| Decide yes or no | `if` / `else` | `else` belongs to the nearest `if` |
| Choose one of several constants | `switch` | `break` or `[[fallthrough]]` at the end of each case |
| Choose one of two *values* | `c ? a : b` | Both sides need a common type |
| Visit all elements | `for (const auto &x : list)` | `auto` alone copies |
| Count | `for (int i = 0; i < n; ++i)` | Signed or unsigned, limits |
| Repeat while a condition holds | `while` | May run zero times |
| Do, then ask | `do { … } while (c);` | Always runs once |

*The statement should tell the reader what is meant, before the reader looks at the condition.*

![cmd is 1. The switch jumps to case 1 and calls start. The break is missing, so it runs on into case 2 and calls stop as well.](assets/05_control_flow-fall-through.svg)
*A `case` is only a place to jump to. It is not a block that ends by itself.*

**`if` with its own variable (C++17).** A variable that is needed only for the decision can live inside the statement:

```cpp
std::map<int, std::string> names{{1, "idle"}, {2, "run"}};

if (const auto it = names.find(2); it != names.end()) {
    std::cout << it->second << '\n';     // it exists here and in the else branch
}                                        // and is gone here
```

The same form exists for `switch`. It keeps names out of the rest of the function and prevents the use of an old result.

**`switch` and `enum class`.** The value must be an integer or an enumeration, the cases constants. After a match the program runs on
into the next case until it meets `break` or `return`. Empty cases may share one body. If falling through is wanted, write
`[[fallthrough]];`; GCC's `-Wextra` then warns about all the others.

```cpp
enum class Mode { off, heat, cool };

int power(Mode m)
{
    switch (m) {
    case Mode::off:  return 0;
    case Mode::heat: return 80;
    case Mode::cool: return 60;
    }
    return 0;                            // for values outside the list
}
```

There is deliberately *no* `default` here. With `-Wall` the compiler reports an enumerator that has no case, so a new mode cannot be
forgotten. A `default` would silence this warning. The `return` after the `switch` catches damaged values.
Coding rules such as MISRA ask for a `default`; then use `-Wswitch-enum`, which warns in spite of it.

**The conditional operator** produces a value, so it can initialise a `const`: `const int limit = fast ? 100 : 20;`. Two levels in
one line are a puzzle for the reader; use `if` or a table.

**Range-based `for`** is short for a loop with iterators. It evaluates `begin` and `end` once ([stmt.ranged]):

| Header | Effect |
|---|---|
| `for (auto x : v)` | Copy of each element; fine for numbers |
| `for (const auto &x : v)` | No copy, read only: the default for larger types |
| `for (auto &x : v)` | Changes the elements themselves |

Two mistakes: adding or removing elements inside the loop invalidates the hidden iterators, and
`for (char c : make().text())` lets a temporary die before the loop starts, if `text()` returns a reference into it (C++23 repairs
this case). Store the result in a variable first.

**Loops that do not end**
- `for (std::size_t i = n - 1; i >= 0; --i)`: an unsigned number is always ≥ 0. Write `for (std::size_t i = n; i-- > 0;)`.
- `for (std::uint8_t i = 0; i < 256; ++i)`: `i` wraps from 255 to 0.
- `for (float t = 0; t != 1.0f; t += 0.1f)`: 0.1 is not exact, so 1.0 is jumped over. Count with integers.

**Intended endless loops** are normal in embedded code: `for (;;) { … }` in `main` or in a task. The compiler may assume that a loop *without*
any I/O, `volatile` or atomic access ends some day ([intro.progress]). A loop that waits for a plain variable can therefore be removed or
turned into a real endless loop. Wait on a `volatile` register or an atomic, and give the wait a limit.

**`break` and `continue`** leave or shorten the *innermost* loop. There is no `break` for two levels; put the loops into a function and
use `return`. A `break` inside a `switch` inside a loop leaves only the `switch`. An early `return` for error cases avoids deep nesting and
is safe in C++, because destructors clean up ([note 16](16_raii_and_smart_pointers.md)).

#### 2. In the Reference Package
The endless main loop is missing there: the AUTOSAR OS starts tasks, each runs to its end, and none waits in a loop for an event
([Tasks, scheduling and preemption](../../../04_Operating-Systems/01_OS-Fundamentals/01_learning/01_tasks_scheduling_and_preemption.md)).
The advice about limited waiting applies in the same way to a loop that polls hardware.

#### 3. Worked Example
**A wait with a limit.** From [control_flow.cpp](../02_example/05_control_flow/control_flow.cpp); `status` stands for a hardware register:

```cpp
enum class Wait { ready, timeout };

Wait wait_ready(const volatile std::uint32_t &status, std::uint32_t mask, int tries)
{
    while (tries-- > 0) {
        if ((status & mask) != 0u) {
            return Wait::ready;
        }
    }
    return Wait::timeout;
}
```

| Call | Loop runs | Result |
|---|---|---|
| Bit set, 1000 tries | Once | `ready` |
| Bit never set, 1000 tries | 1000 times | `timeout` |
| 0 tries | Not at all | `timeout` |

`volatile` forces a read in every pass. In a real driver a hardware timer is better than a number of tries, because the time of one pass
depends on clock and optimisation. The program also prints a countdown with an unsigned index: `3 2 1 0`.

#### 4. Elsewhere

| Language | Difference |
|---|---|
| C | No range-based `for`, no initialiser in `if`; C23 has `[[fallthrough]]` |
| Python | `for x in list`, `match` (3.10); loops can have an `else` |
| Go | Only `for`; `switch` breaks by itself |
| Rust | `match` must cover all values, checked by the compiler; `break 'label` leaves outer loops |

**Related**
- [03 Types and enumerations](03_types_variables_and_initialization.md) · [21 Sequence containers](21_sequence_containers.md) · [23 Iterators and algorithms](23_iterators_and_algorithms.md)
- [C: volatile](../../01_C/01_learning/02_volatile_const_and_qualifiers.md) · [C: goto and setjmp](../../01_C/01_learning/17_jumps_goto_and_setjmp.md)

### Summary Section
(I write this part myself, from memory, after practising.)
