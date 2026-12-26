---
id: cpp-n-22-associative-containers-and-adaptors
title: Associative containers and adaptors
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[associative], [associative.reqmts], [unord], [unord.req], [container.adaptors]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[map.overview] (contains)", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
  code:
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Associative containers and adaptors

### Cue Column
- What decides between `map` and `unordered_map`?
- What happens if you read `m["x"]` and the key does not exist?
- What must a type offer to be a key?
- Why can a key not be changed in place?
- What do `stack`, `queue` and `priority_queue` add to a container?
- Why does `pop()` return nothing?
- When is a sorted array better than a map?

### Notes Section

#### 1. Essence

| Container | Holds | Order | Find | Key needs |
|---|---|---|---|---|
| `std::set<K>` | Unique keys | Sorted | O(log n) | `<` |
| `std::map<K, V>` | Key and value | Sorted by key | O(log n) | `<` |
| `std::multiset`, `std::multimap` | Same, keys may repeat | Sorted | O(log n) | `<` |
| `std::unordered_set`, `std::unordered_map` | Same as set and map | None | O(1) on average, O(n) at worst | `==` and a hash |

*Do you need the order, or a bound for the worst case? Then take the tree. Otherwise the hash table is usually faster.*

![In the tree of a map the search goes from the root to the key with one comparison per level. In an unordered map a calculation gives the bucket directly.](assets/22_associative_containers_and_adaptors-find.svg)
*The tree needs one comparison per level and keeps the order. The hash table calculates the place and has no order.*

**The tree family** is a balanced binary search tree in practice. A loop delivers the keys sorted, and `lower_bound(k)` finds the first key that is not less than `k`. **The hash
family** calculates a bucket number from the key. If too many elements share the buckets, it takes more buckets and re-hashes everything; that one
insertion is slow and makes iterators invalid. `reserve(n)` avoids it.

**Reading a map: three ways, three meanings**

```cpp
std::map<std::string, int> m{{"baud", 115200}};

void read()
{
    int a = m["speed"];          // creates "speed" with 0!
    try {
        int b = m.at("parity");  // throws std::out_of_range
    } catch (const std::out_of_range &) { }
    if (auto it = m.find("baud"); it != m.end()) {
        int c = it->second;      // only if it exists
    }
}
```

`operator[]` must return a reference, so it creates a missing element. For this reason it does not exist for a `const` map. It is right for counting:
`++count[word];`. C++20 has `m.contains(k)` for a pure test.

**Inserting.** `m.insert({k, v})` and `m.try_emplace(k, args…)` do *not* overwrite an existing key; they return an iterator and a `bool` that
says whether something was inserted. `m[k] = v` and `m.insert_or_assign(k, v)` do overwrite.

**Keys are constant.** An element is a `std::pair<const K, V>`: changing the key would destroy the order. Remove the element and insert it again, or
move its node with `extract` (C++17), which needs no new memory. The loop is pleasant with a structured binding: `for (const auto &[key, value] : m)`.

**Own types as keys.** A tree needs a strict order: `operator<`, or a comparison object as third template parameter. The rule is that nothing is less than itself; with `<=`
instead of `<` the container breaks without a message. Two keys are equal if neither is less than the other. For several members compare
tuples: `std::tie(a.bus, a.id) < std::tie(b.bus, b.id)`. A hash table needs `operator==` and a specialisation of `std::hash`; equal keys must
have equal hash values.

**Adaptors** put a narrow interface on a container:

| Adaptor | Rule | Inside | Allowed instead |
|---|---|---|---|
| `std::stack<T>` | Last in, first out | `deque` | `vector`, `list` |
| `std::queue<T>` | First in, first out | `deque` | `list` (not `vector`: no `pop_front`) |
| `std::priority_queue<T>` | Largest first | `vector` as a heap | `deque` |

They have no iterators and no loop; that is intended. `top()` or `front()` shows the element, `pop()` removes it and returns nothing. The
reason is safety: if `pop()` returned a copy and that copy threw, the element would be lost. For the *smallest* first write
`std::priority_queue<T, std::vector<T>, std::greater<T>>`. Calling `top()` or `pop()` on an empty adaptor is undefined.

**On a small target** every element of these containers is a heap node: with libstdc++ a `map<int, int>` node takes 24 bytes on a 32-bit CPU plus the overhead of
the heap. Alternatives without a heap:
- *A sorted `std::array`* with `std::lower_bound`: O(log n), can lie in flash, no pointers. Best for tables that never change.
- *An index:* if the keys are small numbers, an array with the key as index is O(1).
- *A linear search:* below about ten elements usually the fastest.
- `std::flat_map` (C++23) wraps two sorted vectors.

#### 2. In the Reference Package
No tree and no hash table is recorded there. The configuration tools give every object a number, and the number is the index into a generated table, as in the
[PDU Router](../../../19_AUTOSAR/08_Communication-Stack/01_learning/03_pdu_router.md). This is the "index" row of the list above:
the search is done by the generator on the PC, not by the target.

#### 3. Worked Example
[dtc_table.cpp](../02_example/22_associative_containers_and_adaptors/dtc_table.cpp) works with error codes in three ways:

```text
count : 0x0101 x1, 0x0300 x3, 0x0420 x1
lookup: 0x0300 = misfire, 0x9999 = unknown
order : sensor (prio 9), misfire (prio 5), catalyst (prio 2)
```

1. *Counting:* `++count[code]` creates a missing entry with 0 and adds 1. The output is sorted, because `std::map` is a tree.
2. *Text table:* a `constexpr` array sorted by code. `std::lower_bound` finds `0x0300` in at most two or three comparisons, and the table stays in flash. For an
   unknown code it returns the place where it *would* stand; so the code must be compared once more.
3. *Order of work:* a `priority_queue` returns the highest priority first. Entries of equal priority come in no defined order; add a running number if that
   matters.

#### 4. Elsewhere

| Language | Hash table | Sorted |
|---|---|---|
| C | By hand ([C note 32](../../01_C/01_learning/32_trees_hash_maps_and_sliding_window.md)) | `bsearch` on a sorted array |
| Python | `dict` (keeps the order of insertion) | `sorted(d)` |
| Go | `map[K]V`: a missing key reads as zero and creates nothing | Sort the keys |
| Rust | `HashMap`; `get` returns `Option` | `BTreeMap` |

**Related**
- [13 Comparison operators](13_operator_overloading.md) · [21 Sequence containers](21_sequence_containers.md) · [23 Algorithms](23_iterators_and_algorithms.md)

### Summary Section
(I write this part myself, from memory, after practising.)
