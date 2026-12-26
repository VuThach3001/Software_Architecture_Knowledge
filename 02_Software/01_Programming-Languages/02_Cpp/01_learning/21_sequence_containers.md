---
id: cpp-n-21-sequence-containers
title: Sequence containers
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[container.requirements.general], [sequences], [vector.capacity], [vector.modifiers], [deque.modifiers], [list.modifiers]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "SL.con.1, SL.con.2, SL.con.3", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: configuration_output, path: "_neoout/NvM_Cfg_RequestQueue.h" }
status: reviewed
---

# Cornell Notes

## Topic: Sequence containers

### Cue Column
- Which container do you take if you have no special reason?
- What is the difference between size and capacity?
- When does a pointer into a vector become invalid?
- Why is a list often slower although its insertion is O(1)?
- What does `emplace_back` do differently from `push_back`?
- What does a container demand from its element type?
- How do you use a vector without growth on a small target?

### Notes Section

#### 1. Essence

| Container | Memory | Access `[i]` | Insert at the end | Insert at the front | Insert in the middle |
|---|---|---|---|---|---|
| `std::array<T, N>` | In the object, fixed | O(1) | – | – | – |
| `std::vector<T>` | One block on the heap | O(1) | O(1) amortised | O(n) | O(n) |
| `std::deque<T>` | Several blocks | O(1) | O(1) | O(1) | O(n) |
| `std::list<T>` | One node per element | No | O(1) | O(1) | O(1) *at an iterator* |
| `std::forward_list<T>` | One node, one link | No | No | O(1) | O(1) *after* an iterator |

*Start with `std::array` when the size is fixed, otherwise with `std::vector`. Everything else needs a reason.*

![A vector with four elements is full. push_back takes a new block, moves all elements, adds the new one and frees the old block. A pointer into the old block dangles.](assets/21_sequence_containers-growth.svg)
*One `push_back` can move all elements. Every pointer, reference and iterator into the old block is then invalid.*

**All containers own their elements.** They copy or move values in, and destroy them at the end. The names are the same everywhere: `size()`, `empty()`,
`begin()`, `end()`, `clear()`, `insert()`, `erase()`. What a container cannot do quickly, it does not offer: a vector has no `push_front`.

**Size and capacity.** A vector asks for more memory than it needs now:

```text
size 4, capacity 4   [1][2][3][4]
push_back(5)         new block of 8, move 4 elements, release the old block
size 5, capacity 8   [1][2][3][4][5][ ][ ][ ]
```

The growth factor belongs to the library (2 in libstdc++). Because the block grows by a factor, the copies are spread over many calls: *amortised* O(1). A single
call can still be slow, which matters in a control loop. If you know the number, call `reserve(n)` before; `resize(n)`
is different, it creates elements.

**Invalid iterators.** After a change of the container, old pointers, references and iterators may point to released memory:

| Container | Insert | Erase |
|---|---|---|
| `vector` | All, if the capacity changes; else those from the position on | From the position on |
| `deque` | All iterators; references stay valid at the ends | Only at an end: the erased one (and `end()`) |
| `list` | None | Only the erased one |

```cpp
void trap(std::vector<int> &v)
{
    int &first = v.front();
    v.push_back(5);           // may move everything
    std::cout << first;       // undefined behaviour if it did
}
```

Keep an *index* instead of a pointer, or take the address again after each change.

**Why vector usually wins.** Its elements lie side by side, so the cache loads several at once and the next access is foreseen. A list follows a pointer
for each element, asks the heap for every node, and needs two pointers more per element. To insert "in the middle" of a list you must first walk there: O(n).
A list is right when elements must never move, or when whole parts are moved between lists (`splice`).

**`push_back` and `emplace_back`.** `push_back(x)` copies or moves a finished object. `emplace_back(a, b)` passes the arguments to the
constructor and builds the element in place. For an object that already exists both are equal. `emplace_back` also calls `explicit` constructors, so a
mistake is found less easily.

**Requirements for the elements.** They must be movable or copyable. If the move constructor is not `noexcept`, a growing vector copies instead
([note 12](12_copy_and_move.md)). Objects of different derived classes do not fit into `vector<Base>` (slicing); use `vector<unique_ptr<Base>>`.

**Erase while looping** needs care, because `erase` returns the next valid iterator. Better: the *erase-remove* idiom, or `std::erase_if(v, pred)` in
C++20. It moves each remaining element once instead of many times.

**`std::vector<bool>`** is special: it stores bits, and `v[i]` is a small helper object, not a `bool &`. For a fixed number of flags `std::bitset<N>` is clearer.

**On a small target**
- `std::array` plus a counter is a vector with a limit and without a heap. C++26 has `std::inplace_vector` for this (to verify); libraries such as ETL
  offer it today.
- A `std::vector` that calls `reserve` once at start-up and never grows needs the heap only before the control loop starts.
- `std::list` and `std::deque` allocate during operation. With libstdc++ even an empty `deque` takes a block.
- An own allocator (`std::pmr`, C++17) can place a container in a static buffer.

#### 2. In the Reference Package
Containers are arrays of fixed size there, generated from the configuration. The request queue of NvM, for example, has a configured number
of slots ([NVRAM manager](../../../19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)). A full queue is a case that the design
must answer; it cannot grow. `std::array` expresses the same decision in C++.

#### 3. Worked Example
[growth.cpp](../02_example/21_sequence_containers/growth.cpp) watches a vector grow and compares two ways of deleting:

```text
capacity after each push_back: 1 2 4 4 8 8 8 8 16
with reserve(9): 9, data moved: no
erase in a loop: 6 moves, erase-remove: 2 moves
list: iterator still valid, value 20
```

1. *Growth:* nine values cause five allocations with libstdc++ (1, 2, 4, 8, 16). With `reserve(9)` there is one.
2. *Deleting:* from `{1, 2, 3, 4, 5, 6}` the even numbers go. One by one: removing 2 moves four elements, removing 4 moves two, removing 6 none: six moves.
   `remove_if` moves only 3 and 5, each directly to its final place: two moves.
3. *List:* inserting before and after an element leaves its iterator valid.

#### 4. Elsewhere

| Language | Growing sequence | Linked list |
|---|---|---|
| C | `realloc` by hand | By hand ([C note 30](../../01_C/01_learning/30_abstract_data_types_and_linked_lists.md)) |
| Rust | `Vec<T>`; the compiler forbids a reference during `push` | `LinkedList`, seldom used |
| Go | Slice with `append` | `container/list` |
| Python | `list` (an array of references) | `collections.deque` |

**Related**
- [06 Arrays and vectors](06_arrays_vectors_and_strings.md) · [22 Associative containers](22_associative_containers_and_adaptors.md) · [23 Iterators and algorithms](23_iterators_and_algorithms.md)

### Summary Section
(I write this part myself, from memory, after practising.)
