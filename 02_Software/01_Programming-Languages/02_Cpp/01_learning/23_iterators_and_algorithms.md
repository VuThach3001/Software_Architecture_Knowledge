---
id: cpp-n-23-iterators-and-algorithms
title: Iterators and algorithms
kind: concept
packages: [NeoSrvLibs]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[iterators], [algorithms], [numeric.ops], [alg.sorting]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "ISO C++20 (draft N4861)", section: "[ranges], [algorithms]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4861.pdf" }
    - { title: "C++ Core Guidelines", section: "ES.1, SL.1, P.3", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoSrvLibs, path: "NeoSrvLibs" }
status: reviewed
---

# Cornell Notes

## Topic: Iterators and algorithms

### Cue Column
- Why can one `std::find` work for a vector, a list and a C array?
- What does the half-open range `[begin, end)` make simple?
- Which iterator category does `std::sort` need?
- What does an algorithm return if it finds nothing?
- Why does `std::remove` not make a container smaller?
- What must be true before a binary search?
- What do ranges (C++20) improve?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C["Containers<br/>vector, list, map, array, C array"] -->|"begin(), end()"| I["Iterators<br/>*it, ++it, it != end"]
    I --> A["Algorithms<br/>find, sort, copy, accumulate"]
    F["Function objects<br/>lambda, comparison"] --> A
```
*Algorithms do not know containers. The iterator is the plug between them, so every algorithm exists only once.*

![find gets two iterators and a value. It tests each element and stops at the first match. If nothing matches it returns end, which is one past the last element.](assets/23_iterators_and_algorithms-find.svg)
*The iterator moves until the value fits. `end` means "not found", so compare before you read.*

**An iterator is a generalised pointer.** `*it` reads the element, `++it` goes to the next, `it == end` tests for the end. A pointer into a C array fulfils all of this, so
algorithms also work with `std::begin(a)` and `std::end(a)`.

**The range is half open:** `begin` is the first element, `end` is *one past* the last and must not be read. So an empty range is simply `begin == end`, and the length is
`end - begin`.

**Categories** say what an iterator can do:

| Category | Can | Example | Needed by |
|---|---|---|---|
| Input, output | One pass, forward | Stream iterators | `copy`, `find` |
| Forward | Several passes | `forward_list`, `unordered_map` | `max_element`, `search` |
| Bidirectional | Also `--it` | `list`, `map` | `reverse` |
| Random access | Also `it + n`, `it < jt` | `vector`, `array`, `deque`, pointer | `sort` |

`std::sort` jumps through the range, so `std::list` is refused with a long error message. Use the member function `list.sort()`.
Where a container has a member with the same name, prefer it: `map.find(k)` is O(log n), `std::find` on a map O(n).

**A tour of the algorithms.** There are more than a hundred, in `<algorithm>` and `<numeric>`:

| Question | Algorithm |
|---|---|
| Is there one? All? None? | `any_of`, `all_of`, `none_of` |
| Where, how many? | `find`, `find_if`, `count_if` |
| Smallest, largest | `min_element`, `max_element`, `minmax_element`, `clamp` |
| Combine to one value | `accumulate`, `inner_product`, `reduce` |
| Change each one | `transform`, `for_each`, `fill`, `iota` |
| Order | `sort`, `stable_sort`, `nth_element`, `partition` |
| Search in sorted data | `lower_bound`, `binary_search`, `equal_range` |
| Drop, copy | `remove_if`, `unique`, `copy_if`, `rotate` |

A named algorithm says *what* happens; a loop only shows *how*, and the reader has to work it out. Write a loop when it is clearer, for example with several results at once.

**What they return.** Search functions return an iterator, and `end` for "not found". Test it before you use it:

```cpp
int first_above(const std::vector<int> &v, int limit)
{
    const auto it = std::find_if(v.begin(), v.end(), [limit](int x) { return x > limit; });
    return (it != v.end()) ? *it : -1;
}
```

**Four traps**
- *`remove` does not remove.* An algorithm cannot reach the container. `std::remove_if` moves the remaining elements to the front and returns the new end; `erase` cuts
  the rest off. C++20: `std::erase_if(v, pred)`.
- *The start value decides the type.* `std::accumulate(v.begin(), v.end(), 0)` adds in `int` even if `v` holds `double`. Write `0.0`, or `std::int64_t{0}` against an overflow.
- *Sorted input.* `lower_bound` and `binary_search` need sorted data and do not check it. The comparison must be the same as when sorting, and strict (`<`, not `<=`).
- *The target needs room.* `std::copy(a.begin(), a.end(), b.begin())` writes past the end if `b` is too short. Use `std::back_inserter(b)`, or give `b` its size before.

**Cost of the abstraction.** With optimisation an algorithm is as fast as a loop, because the function object is inlined. For a sum over eight `int` values GCC 10 produced 30 bytes of code
for a Cortex-M4 with `std::accumulate` and 28 bytes with a hand-written loop (`-Os`). Without optimisation (`-O0`) algorithms are clearly slower.

**Ranges (C++20)** take the container directly: `std::ranges::sort(v)`. *Views* combine steps lazily, nothing is stored in between:

```cpp
int sum_of_even_squares(const std::vector<int> &v)
{
    int sum = 0;
    for (int x : v | std::views::filter([](int n) { return n % 2 == 0; })
                   | std::views::transform([](int n) { return n * n; })) {
        sum += x;
    }
    return sum;
}
```

A view does not own its data: it must not live longer than the container.

#### 2. In the Reference Package
The idea of tested library routines instead of own loops exists there in C: `NeoSrvLibs` holds the AUTOSAR libraries for interpolation and arithmetic
([C: fixed-point arithmetic](../../01_C/01_learning/06_fixed_point_arithmetic.md)). They are made for each data type separately, because C has no iterators
and no templates.

#### 3. Worked Example
[samples.cpp](../02_example/23_iterators_and_algorithms/samples.cpp) evaluates twelve ADC samples with one spike:

```text
samples : 50 52 49 51 50 900 48 51 50 52 49 50
min 48, max 900, mean 121
median 50
without values above 100: 11 left, mean 50
first above 51: index 1
```

1. *Mean:* the sum is 1452, and 1452 / 12 = 121. One spike destroys the mean.
2. *Median:* `std::nth_element` puts the middle element in its place, without sorting everything: O(n) on average. The result is 50, unaffected by the spike.
3. *Clean-up:* erase-remove leaves 11 values with the sum 552; 552 / 11 = 50 (integer division).
4. *Position:* the difference of two iterators gives the index: `it - v.begin()` = 1.

#### 4. Elsewhere

| Language | Same idea |
|---|---|
| C | `qsort`, `bsearch` with `void *` and a function pointer; no inlining across the call |
| Python | Iterators, comprehensions, `itertools` |
| Rust | Iterators with adaptors, as lazy as C++ views |
| Go | `for range`, package `slices` |

**Related**
- [21 Sequence containers](21_sequence_containers.md) · [22 Associative containers](22_associative_containers_and_adaptors.md) · [24 Lambdas](24_lambdas_and_function_objects.md)

### Summary Section
(I write this part myself, from memory, after practising.)
