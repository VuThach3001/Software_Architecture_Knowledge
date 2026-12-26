---
id: rust-n-06-collections-iterators-and-closures
title: Collections, iterators and closures
kind: concept
packages: [NeoBswLib]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Common Collections; Functional Language Features: Iterators and Closures", url: "https://doc.rust-lang.org/book/" }
    - { title: "Rust standard library", section: "Module std::collections; Module core::iter; Struct Vec", url: "https://doc.rust-lang.org/std/collections/" }
    - { title: "The Rust Reference", section: "Closure types", url: "https://doc.rust-lang.org/reference/types/closure.html" }
    - { title: "The Embedded Rust Book", section: "Collections; Tips for embedded C developers: Iterators vs Array Access", url: "https://docs.rust-embedded.org/book/collections/" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler] }
status: reviewed
---

# Cornell Notes

## Topic: Collections, iterators and closures

### Cue Column
- Which collection fits which access pattern?
- What are length and capacity of a `Vec`?
- What is the difference between `iter()`, `iter_mut()` and `into_iter()`?
- Why does `v.iter().map(f);` do nothing?
- How does a closure capture its variables, and what does `move` change?
- What do `Fn`, `FnMut` and `FnOnce` mean?
- Which collections work without a heap?

### Notes Section

#### 1. Essence

| Collection | Good for | Note |
|---|---|---|
| `[T; N]` | Size known at compile time | No heap |
| `Vec<T>` | The normal list | Append at the end is cheap |
| `VecDeque<T>` | Queue: both ends | Ring buffer that grows |
| `HashMap<K, V>` | Look up by key | Order is random |
| `BTreeMap<K, V>` | Look up, sorted order, ranges | Same order in each run |
| `String` | Text, always valid UTF-8 | `s[0]` does not compile |

*If two runs must give the same output, take a `BTreeMap` or sort: the order of a `HashMap` changes from run to run.*

**`Vec`** has a length (elements in use) and a capacity (places reserved). When it is full, it moves to a larger place. `Vec::with_capacity(n)` avoids this if you know the size. `v[i]` panics outside the range, `v.get(i)` returns an `Option`.

**Text.** `String` owns, `&str` borrows. `"°C".len()` is 3, because it counts bytes; `chars()` walks over characters.

**Three ways to walk**

| Call | Gives | In a `for` loop | The collection afterwards |
|---|---|---|---|
| `v.iter()` | `&T` | `for x in &v` | Unchanged |
| `v.iter_mut()` | `&mut T` | `for x in &mut v` | Elements may be changed |
| `v.into_iter()` | `T` | `for x in v` | Used up |

**Iterator chains** have a source, adapters and one consumer:

```rust
fn mean_of_valid(raw: &[u8]) -> Option<u32> {
    let valid = raw.iter().filter(|&&b| b != 0xFF).map(|&b| u32::from(b));
    let (count, sum) = valid.fold((0, 0), |(n, s), v| (n + 1, s + v));
    (count > 0).then(|| sum / count)
}
```

Adapters such as `filter`, `map`, `zip`, `enumerate`, `take` and `windows` (on a slice) are *lazy*: they only describe the work. A consumer such as `sum`, `max`, `any`, `fold`, `collect` or a `for` loop does it. A chain without a consumer does nothing, and the compiler warns.

![The numbers 18, 25, 21 and 30 go one after the other through filter, map and take: 18 is dropped, 250 and 210 arrive, 30 is never read](assets/06_collections_iterators_and_closures-pull.svg)
*The consumer at the end pulls. Each element goes through the whole chain before the next one is read.*

`collect()` can build many things; the wanted type decides. A useful case: a list of `Result`s becomes *one* `Result`, which stops at the first error:

```rust
fn parse_all(items: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    items.iter().map(|text| text.parse()).collect()
}
```

**Speed.** An iterator chain normally becomes the same machine code as a loop by hand. It can even be faster than a loop with `v[i]`, because no index has to be checked.

**Closures** are functions without a name that use variables around them. The compiler takes the weakest access that is enough: borrow, borrow exclusively, or move.

| Trait | The closure | May be called |
|---|---|---|
| `Fn` | Only reads its captures | Any number of times |
| `FnMut` | Changes them | Any number of times, one after the other |
| `FnOnce` | Gives them away | Once |

`move || …` puts the captured variables *into* the closure. A new thread needs this, because it may outlive the function. Each closure has its own type without a name; its size is that of its captures. As a parameter take `impl FnMut()`, for a list `Box<dyn Fn()>`.
A closure without captures also fits a plain function pointer `fn()`.

**While you walk, the collection is borrowed.** Deleting inside the loop does not compile. Use `retain`, or collect the changes first and apply them later.

**Without a heap.** Arrays, slices, iterators and closures are in `core`. `Vec` and `BTreeMap` need `alloc` and an allocator, `HashMap` needs `std`. The usual alternative is the crate `heapless`: `Vec` and queues with a fixed capacity in the type. There `push`
returns an error when full. That is a case you can test, unlike a heap that is used up after three weeks.

#### 2. In the Reference Package
Its notes record fixed arrays and generated tables, but no hash map and no search tree: the configuration tools give each object a number, and that number selects the row ([C: trees and hash maps](../../01_C/01_learning/32_trees_hash_maps_and_sliding_window.md)). The trap log is a ring
buffer of fixed size ([C: stacks and queues](../../01_C/01_learning/31_stacks_and_queues.md)). This is the style of `core` with arrays and `heapless`, not of `Vec`. No Rust is recorded there.

#### 3. Worked Example
[iterate.rs](../02_example/06_collections_iterators_and_closures/iterate.rs) prints, among other lines:

```text
frames per id: {16: 2, 98: 1}
largest step: 7
lazy: nothing yet
lazy: called 2 times
counter: 3
sent: [2, 98, 1]
lookup 98: Some("coolant"), 99: None
```

1. *Counting:* `entry(id).or_insert(0)` finds the place or creates it; `+= 1` changes it there. One search, not two.
2. *Steps:* `windows(2)` gives overlapping pairs of 18, 25, 21: differences 7 and 4.
3. *Lazy:* the chain exists, but the counter is still 0. With `take(2)` only two of three elements are ever read.
4. *Lookup:* a sorted `static` table with `binary_search_by_key` replaces a map and stays in flash.

#### 4. Elsewhere

| Need | C | C++ | Python |
|---|---|---|---|
| Growing list | `realloc` by hand | `std::vector` | `list` |
| Chain of steps | Loops | Ranges (C++20) | Generators, comprehensions |
| Function with data | Function pointer and `void *context` | Lambda | Closure |
| Changed while walking | Undefined | Undefined (invalid iterator) | Error or skipped elements |

**Related**
- [02 Borrowing](02_ownership_borrowing_and_lifetimes.md) · [05 Traits](05_traits_and_generics.md) · [08 core, alloc, std](08_no_std_and_bare_metal_startup.md)
- [C: function pointers](../../01_C/01_learning/26_function_pointers_and_callbacks.md)

### Summary Section
(I write this part myself, from memory, after practising.)
