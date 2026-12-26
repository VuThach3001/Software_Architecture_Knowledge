---
id: cpp-n-16-raii-and-smart-pointers
title: RAII and smart pointers
kind: concept
packages: [NeoBswLib]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[unique.ptr], [util.smartptr.shared], [util.smartptr.weak], [thread.lock.guard], [except.ctor]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "R.1, R.20-R.24, R.30-R.37, CP.20", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h" }
status: reviewed
---

# Cornell Notes

## Topic: RAII and smart pointers

### Cue Column
- What does RAII tie together?
- Which resources besides memory fit the pattern?
- Which question does a smart pointer answer that a raw pointer leaves open?
- `unique_ptr` or `shared_ptr`: what decides?
- How do two `shared_ptr` objects create a leak?
- What do `make_unique` and `make_shared` improve?
- How do you give a function access to an object that a smart pointer owns?

### Notes Section

#### 1. Essence

| Tool | Owner | Copy | Size (32-bit) | Use |
|---|---|---|---|---|
| `std::unique_ptr<T>` | Exactly one | No, only move | 4 bytes, as a raw pointer | Default for dynamic objects |
| `std::shared_ptr<T>` | Several, counted | Yes | 8 bytes plus a control block on the heap | Truly shared lifetime |
| `std::weak_ptr<T>` | None, only observes | Yes | 8 bytes | Break cycles, caches |
| `T *`, `T &` | None | Yes | 4 bytes | "I use it during this call" |
| Own RAII class | One | Usually forbidden | Your choice | Lock, file, bus, pin |

*The type says who is responsible. A raw pointer says: not me.*

![p owns an object on the heap. After std::move q owns it and p is empty. At the end of the block q deletes the object by itself.](assets/16_raii_and_smart_pointers-one-owner.svg)
*There is always exactly one green owner, and the owner cleans up.*

**RAII** means "resource acquisition is initialisation": the constructor takes a resource, and the destructor gives it back. Because the destructor of a local
object runs on *every* way out of a block, the release cannot be forgotten, not with an early `return` and not with an exception. This works for everything that comes in
pairs: lock and unlock, open and close, disable and enable an interrupt, select and release a chip on SPI.

```cpp
void irq_disable(); void irq_enable();

class IrqLock {
public:
    IrqLock() { irq_disable(); }
    ~IrqLock() { irq_enable(); }
    IrqLock(const IrqLock &) = delete;
    IrqLock &operator=(const IrqLock &) = delete;
};
bool push(int v)
{
    const IrqLock lock;          // needs a name!
    if (v < 0) { return false; } // interrupts are enabled again here
    return true;                 // and here
}
```

Two details: `IrqLock{};` without a name is a temporary that ends at the semicolon and protects nothing. And if locks can be nested, the destructor must
restore the *previous* state instead of always enabling. The library has the same thing for mutexes: `std::lock_guard` and `std::scoped_lock`.

**`std::unique_ptr`**

```cpp
struct Motor { int id; };

std::unique_ptr<Motor> create(int id) { return std::make_unique<Motor>(Motor{id}); }

void demo()
{
    auto m = create(1);              // m owns the motor
    auto n = std::move(m);           // now n does; m is empty
    if (n) { std::cout << n->id; }   // used like a pointer
}                                    // deleted here
```

It cannot be copied, so there is never a second owner. As a return type it says "the caller now owns this", as a by-value parameter
"I take it over". `get()` gives a raw pointer to look at, `reset()` deletes, `release()` gives up ownership without deleting.
`std::unique_ptr<T[]>` handles arrays; `std::vector` is normally better.

**`std::shared_ptr`** counts its owners in a *control block*. The last one deletes the object. Copying changes the counter atomically if threads are used,
which costs time. The counter is thread-safe, the object itself is not. Use it when really nobody can say who will be the last user; that is
less often than it seems.

**Cycles.** If A holds a `shared_ptr` to B and B holds one to A, both counters stay at 1 when the outside world has let go. Neither
is ever deleted. Make one direction, usually child to parent, a `std::weak_ptr`. To use it, call `lock()`: it returns a `shared_ptr`, which is
empty if the object is gone.

**`make_unique` and `make_shared`** still call `new` inside. Their advantages: no naked `new` in your code, the type is written once, and
nothing leaks if another part of the expression throws. `make_shared` also puts object and control block into one allocation instead of two.
The other side of this: the memory of the object is freed only when the last `weak_ptr` is gone.

**Passing to functions.** A function that only *uses* the object takes `Motor &` or `Motor *`, not the smart pointer. It then works for objects on the
stack too. Pass the smart pointer only to talk about ownership.

**Custom deleters** make a smart pointer from any C handle:

```cpp
struct FileCloser { void operator()(std::FILE *f) const { std::fclose(f); } };
using File = std::unique_ptr<std::FILE, FileCloser>;

File open_log() { return File{std::fopen("log.txt", "w")}; }   // empty if fopen fails
```

A deleter type without data adds nothing to the size. A function pointer as deleter adds one pointer.

**Common mistakes**
- Two smart pointers from one raw pointer: `unique_ptr<T> a{p}, b{p};` deletes twice.
- `shared_ptr` everywhere "to be safe". It hides the design question and makes the moment of destruction unpredictable.
- A smart pointer to a local or static object. It would call `delete` on it.

#### 2. In the Reference Package
C needs discipline for the same pairs. The common lock of the library `neo_BswSrv` has to be taken and given back by hand in each path. The integrator headers
of many modules can use it for their exclusive areas ([BSW distribution on multicore](../../../19_AUTOSAR/18_Timing-and-Multicore/01_learning/03_bsw_distribution_on_multicore.md)). RAII
would tie the second call to the end of the block, without any extra code on the target.

#### 3. Worked Example
[ownership.cpp](../02_example/16_raii_and_smart_pointers/ownership.cpp) logs every acquire and release:

```text
lock, early return, unlock
unique: motor 1 stopped after move
shared: count 2, then 1, then motor 2 stopped
cycle with weak_ptr: parent gone, child gone
weak_ptr after the end: empty
```

1. The unlock happens although the function leaves in the middle.
2. After `std::move`, the first pointer is empty; the motor stops exactly once, at the end of the second.
3. Two owners count 2. When the inner block ends the count is 1, and the motor stops with the last owner.
4. The child refers to its parent weakly, so both are deleted. With `shared_ptr` in both directions the line would show nothing.

#### 4. Elsewhere

| Language | Release of a resource |
|---|---|
| C | By hand, `goto` clean-up; `__attribute__((cleanup))` in GCC |
| Rust | Ownership and `Drop`; `Box`, `Rc`, `Arc`, `Weak` correspond to the pointers here |
| Go | `defer f.Close()` |
| Python, C#, Java | `with`, `using`, `try`-with-resources; memory by the garbage collector |

**Related**
- [08 Pointers and dynamic memory](08_pointers_and_dynamic_memory.md) · [11 Destructors](11_constructors_and_destructors.md) · [12 Move](12_copy_and_move.md) · [17 Exceptions](17_exceptions_and_error_handling.md)
- [C: thread synchronisation](../../01_C/01_learning/36_thread_synchronization.md)

### Summary Section
(I write this part myself, from memory, after practising.)
