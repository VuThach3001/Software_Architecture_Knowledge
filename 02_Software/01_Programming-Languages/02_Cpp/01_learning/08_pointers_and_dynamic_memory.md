---
id: cpp-n-08-pointers-and-dynamic-memory
title: Pointers and dynamic memory
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[basic.compound], [expr.add], [expr.new], [expr.delete], [basic.stc.dynamic], [conv.ptr]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "R.3, R.11, ES.47, ES.65", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Pointers and dynamic memory

### Cue Column
- What does a pointer value need to be before you may dereference it?
- Why `nullptr` and not `NULL` or `0`?
- How do you read `const int *p`, `int *const p` and `const int *const p`?
- What does `new` do that `malloc` does not?
- What happens if `new[]` meets `delete`?
- How do you build an object in memory that you already have?
- Why do many embedded projects forbid `new` after start-up?

### Notes Section

#### 1. Essence

| State of a pointer | Read the pointer | Dereference it |
|---|---|---|
| Points to a living object | Yes | Yes |
| `nullptr` | Yes, compare | **No**: undefined, often a crash |
| One past the end of an array | Yes, compare | **No** |
| Dangling: the object is gone | Avoid | **No**: undefined, often *works* for a while |
| Not initialised | **No** | **No** |

*The dangerous rows are the last two. The value looks normal, and nothing in the language can test it.*

![p and q point to the same int on the heap. After delete p the memory is free, but q still holds the address. Using q is undefined behaviour.](assets/08_pointers_and_dynamic_memory-dangling.svg)
*`delete` ends the life of the object, not of the pointers. Every copy of the address is now a trap.*

**A pointer is a variable that holds an address**, plus a type that says what is there. `&x` gives the address, `*p` the object,
`p->m` means `(*p).m`. All object pointers of a target normally have the same size, 4 bytes on a 32-bit CPU, whatever they point to. The basics
are the same as in C ([C note 25](../../01_C/01_learning/25_double_and_void_pointers.md)); this note concentrates on the differences.

**`nullptr`** has its own type, `std::nullptr_t`. `NULL` is just an integer constant in C++, so `f(NULL)` can call `f(int)` or be ambiguous.
`f(nullptr)` can only select a pointer version. Unlike in C, a `void *` does not convert back to `T *` without `static_cast`.

**`const` and pointers:** read from right to left.

| Declaration | Read as | `*p = 1` | `p = &y` |
|---|---|---|---|
| `const int *p` | Pointer to constant `int` | Error | Allowed |
| `int *const p` | Constant pointer to `int` | Allowed | Error |
| `const int *const p` | Constant pointer to constant `int` | Error | Error |

**Pointer arithmetic** counts in elements: `p + 1` moves by `sizeof(*p)` bytes. It is defined only inside one array, including the position
one past the end. `a[i]` means `*(a + i)`. The difference of two pointers into the same array is a number of elements.

**`new` and `delete`**

```cpp
struct Sensor { int id{}; };

Sensor *s = new Sensor{7};       // 1. get memory  2. run the constructor
delete s;                        // 1. run the destructor  2. free the memory
s = nullptr;                     // optional: a second delete is now harmless

int *block = new int[100]{};     // {}: all zero; without it: indeterminate
delete[] block;                  // arrays need the form with []
```

`malloc` only gets bytes, and no constructor runs. Never mix the families: memory from `new` goes to `delete`, from `new[]` to `delete[]`, from
`malloc` to `free`. Each other combination is undefined. `delete nullptr` does nothing.

If there is no memory, `new` throws `std::bad_alloc`; it does not return a null pointer. `new (std::nothrow) T` returns `nullptr`
instead. With `-fno-exceptions` a failing plain `new` normally ends the program.

**The four classic errors**

| Error | Cause | Effect |
|---|---|---|
| Leak | No `delete`, often on an early `return` or exception | Memory shrinks until `new` fails |
| Dangling pointer | `delete` through another pointer; address of a local | Reads foreign data |
| Double delete | Two owners | Destroys the heap's lists |
| Wrong form | `delete` for `new[]` | Undefined |

All four are questions of *ownership*: who has to delete? A raw pointer does not answer that. In modern C++ a raw pointer therefore means "I only
look", and an owner is a container or a smart pointer ([note 16](16_raii_and_smart_pointers.md)). The C++ Core Guidelines put it this
way: a raw pointer does not own (R.3), and avoid calling `new` and `delete` explicitly (R.11). `-fsanitize=address` finds most of these errors on Linux.

**Why the heap is critical on a target**
- *Time:* the search for a block has no small upper limit.
- *Fragmentation:* enough free bytes in total, but no block is large enough.
- *Failure:* what does a brake controller do with `bad_alloc`?

Common compromises: allocate only during start-up; or take blocks of one size from a pool; or use no heap at all.

**Placement new** builds an object in memory that you provide. No memory is allocated, so it works without a heap:

```cpp
alignas(Sensor) std::byte storage[sizeof(Sensor)];

Sensor *p = new (storage) Sensor{3};   // constructor only
p->~Sensor();                          // destructor by hand, no delete
```

`alignas` is important: a byte array may start at an odd address. This is one of the few places where calling a destructor directly is right.

**Registers.** A fixed address becomes a pointer through `reinterpret_cast<volatile std::uint32_t *>(0x40020000u)`. The rest of the program should
see only a named object or class, not the number.

#### 2. In the Reference Package
The operating system there is static, and these notes record no heap; whether one is configured anywhere was not examined (to verify), see
[C: stack, heap and lifetime](../../01_C/01_learning/11_stack_heap_and_lifetime.md). Returning a pointer to a local variable is a compile error
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).

#### 3. Worked Example
[object_pool.cpp](../02_example/08_pointers_and_dynamic_memory/object_pool.cpp) has room for two messages in a static buffer and uses placement new:

| Step | Slots used | Result |
|---|---|---|
| `create(10)` | 1 | Pointer to slot 0 |
| `create(11)` | 2 | Pointer to slot 1 |
| `create(12)` | 2 | `nullptr`: full, and the caller can react |
| `destroy` slot 0 | 1 | Destructor runs, slot is free |
| `create(13)` | 2 | Slot 0 again, same address |

The time for `create` is limited by the number of slots, and nothing can fragment, because all slots have the same size. The price: the
maximum number must be known when the program is built.

#### 4. Elsewhere

| Language | Who frees memory? |
|---|---|
| C | You: `malloc`, `free` |
| Rust | The owner, checked by the compiler; raw pointers only in `unsafe` |
| Go, Java, Python | A garbage collector or reference counting |
| Ada | Storage pools can be chosen per pointer type |

**Related**
- [09 References and value categories](09_references_and_value_categories.md) · [16 RAII and smart pointers](16_raii_and_smart_pointers.md) · [25 C++ on microcontrollers](25_cpp_on_microcontrollers.md)
- [Memory management (topic)](../../../02_Programming-Fundamentals/04_Memory-Management/README.md)

### Summary Section
(I write this part myself, from memory, after practising.)
