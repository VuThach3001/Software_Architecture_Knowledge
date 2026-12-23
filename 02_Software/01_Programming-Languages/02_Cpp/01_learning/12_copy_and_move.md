---
id: cpp-n-12-copy-and-move
title: Copy and move
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[class.copy.ctor], [class.copy.assign], [class.copy.elision], [vector.modifiers]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "C.20, C.21, C.60-C.67, F.48", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: draft
---

# Cornell Notes

## Topic: Copy and move

### Cue Column
- What does the compiler copy if you write nothing?
- Why does a class with an owning pointer crash after a copy?
- What is the difference between copy construction and copy assignment?
- What are the rules of zero, three and five?
- What does a move do with its source?
- Why should a move constructor be `noexcept`?
- When does the compiler leave out a copy completely?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph S["Shallow copy: wrong for an owner"]
        a1["a.data_"] --> h1["heap block"]
        b1["b.data_"] --> h1
    end
    subgraph D["Deep copy"]
        a2["a.data_"] --> h2["block"]
        b2["b.data_"] --> h3["own copy of the block"]
    end
    subgraph M["Move"]
        a3["a.data_ = nullptr"]
        b3["b.data_"] --> h4["block, taken over"]
    end
```
*Two owners free the same block twice. A deep copy doubles the block; a move hands it on.*

**Five special functions** control what happens to an object as a whole:

| Function | Called by |
|---|---|
| Destructor `~T()` | End of life |
| Copy constructor `T(const T &)` | `T b = a;`, `T b{a};`, passing or returning by value |
| Copy assignment `T &operator=(const T &)` | `b = a;`, when `b` exists already |
| Move constructor `T(T &&)` | `T b = std::move(a);`, `T b = f();` |
| Move assignment `T &operator=(T &&)` | `b = std::move(a);`, `b = f();` |

`T b = a;` is *not* an assignment, although it has an `=`: `b` does not exist before.

**What the compiler writes** copies or moves each member in turn. That is right for numbers, `std::string` and containers. It is wrong
for a raw pointer that *owns* memory: only the address is copied, both objects think they own the block, and the second destructor frees
it again.

**Rule of zero.** Let members do the work: use `std::vector`, `std::string`, `std::unique_ptr`. Then the generated functions are right and you write
none of the five. This is the normal case.

**Rule of five.** A class that manages a resource itself, and so needs a destructor, must decide about all five. The older *rule of three* names
the destructor and the two copy functions. "Decide" may also mean forbid:

```cpp
class Lock {
public:
    Lock();
    ~Lock();
    Lock(const Lock &) = delete;             // no second owner
    Lock &operator=(const Lock &) = delete;  // no move functions either
};
```

If you declare a destructor or a copy function, the compiler does not generate the move functions; a "move" then silently copies. If you
declare a move function, the copy functions are deleted.

**A small owner, complete:**

```cpp
class Buffer {
public:
    explicit Buffer(std::size_t n) : size_{n}, data_{new int[n]{}} {}
    ~Buffer() { delete[] data_; }
    Buffer(const Buffer &o) : Buffer{o.size_} { std::copy_n(o.data_, size_, data_); }
    Buffer(Buffer &&o) noexcept
        : size_{std::exchange(o.size_, 0)}, data_{std::exchange(o.data_, nullptr)} {}
    Buffer &operator=(Buffer o) noexcept     // by value: copies or moves
    {
        std::swap(size_, o.size_); std::swap(data_, o.data_);
        return *this;                        // o frees the old block
    }
private:
    std::size_t size_; int *data_;
};
```

- *Move* takes the pointer and leaves `nullptr` behind. `delete[] nullptr` is harmless, so the source can still be destroyed.
- *Assignment* is written once with "copy and swap": the parameter is already a copy or a moved object. It is safe for `a = a`, and if the
  copy throws, the old content is still there. The classic order "delete, allocate, copy" loses the old data when the
  allocation fails, and destroys itself in `a = a` without an extra test.

**`noexcept` on the move.** When a `std::vector` grows, it moves its elements only if their move constructor promises not to throw; otherwise it
copies them, to be able to go back after an error. A forgotten `noexcept` therefore costs speed, silently.

**Copies that never happen.** `return Buffer{8};` and `Buffer b = make();` build the object directly in its final place. Since C++17 this is
guaranteed for unnamed values ([class.copy.elision]). For a named local variable (`return result;`) it is allowed and usual; if not, the variable is moved.
So do not write `return std::move(result);`: it *prevents* the elision.

**After a move** the source is "valid but unspecified" for library types. A moved `std::unique_ptr` is certain to be empty.

**When moving brings nothing:** `int`, `std::array<int, 100>` or a plain `struct` of numbers hold their data in place. Moving them is
copying. Move helps only where a small handle leads to something large or unique.

#### 2. In the Reference Package
In C an assignment of structures is always a memberwise copy, so the shallow-copy question exists there too; it must be answered in the design. The usual
answer in that software is static data with one fixed owner, not dynamic memory
([C: stack, heap and lifetime](../../01_C/01_learning/11_stack_heap_and_lifetime.md)), so nothing has to be freed.

#### 3. Worked Example
[copy_and_move.cpp](../02_example/12_copy_and_move/copy_and_move.cpp) counts copies and moves of an element type while a
vector grows from 1 to 4 elements by `emplace_back`:

| Move constructor | Copies | Moves |
|---|---|---|
| `noexcept` | 0 | 3 |
| Without `noexcept` | 3 | 0 |

1. Capacities go 1, 2, 4 in GCC's library. The first growth transfers one element, the second two: three transfers.
2. With `noexcept` each transfer is a move: for a `Buffer` of 1,000 `int` two pointer-sized values instead of 4,000 bytes.
3. The third line of the output shows `make()` with a returned temporary: 0 copies, 0 moves. The object is built in place.
4. `reserve(4)` before the loop makes both rows zero.

#### 4. Elsewhere

| Language | `b = a` for an object with a resource |
|---|---|
| C | Copies the bytes |
| Rust | Moves; `a` cannot be used afterwards. A copy needs `.clone()` |
| Java, Python | Both names refer to the same object |
| Go | Copies the struct; slices and maps inside are shared |

**Related**
- [09 References and value categories](09_references_and_value_categories.md) · [11 Constructors and destructors](11_constructors_and_destructors.md) · [16 RAII and smart pointers](16_raii_and_smart_pointers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
