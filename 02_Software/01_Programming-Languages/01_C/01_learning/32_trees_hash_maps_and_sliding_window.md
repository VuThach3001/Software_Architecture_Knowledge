---
id: c-n-32-trees-hash-maps-and-sliding-window
title: "Trees, hash maps and the sliding window"
kind: concept
packages: [configuration_output, NeoSrvLibs]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.5, 7.22.5.1", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "MISRA C:2012", section: "Rule 17.2, Rule 21.3" }
  code:
    - { package: configuration_output, path: "_neoout/PduR_PBcfg.c" }
    - { package: NeoSrvLibs, path: "NeoSrvLibs" }
status: reviewed
---

# Cornell Notes

## Topic: Trees, hash maps and the sliding window

### Cue Column
- What rule makes a binary tree a *search* tree, and which walk prints it sorted?
- When does a search tree become as slow as a list?
- What happens in a hash map when two keys want the same slot?
- Why may you not simply clear a slot when you delete from an open-addressing table?
- When is a sorted `const` table better than both?
- How does a moving average avoid adding up the whole window each time?

### Notes Section

#### 1. Essence

| Structure | Find | Insert | Sorted walk | Fits an ECU? |
|---|---|---|---|---|
| Array indexed by id | 1 step | – | Yes | Best choice for small, dense ids |
| Sorted `const` array | $\log_2 n$ steps | At build time | Yes | Yes: flash only, fixed worst case |
| Binary search tree | $\log_2 n$ to $n$ | the same | Yes | Rarely: pointers, worst case $n$ |
| Hash map | About 1, worst $n$ | the same | No | Possible with a fixed size |

**Binary search tree.** Each node has up to two children. All keys in the left subtree are smaller, all keys in the right one are
larger, so each comparison picks one side. The search needs no recursion:

```c
static const Node *Tree_Find(const Node *n, int key)
{
    while (n != NULL && n->key != key) {
        n = (key < n->key) ? n->left : n->right;
    }
    return n;
}
```

A new node always becomes a leaf at the point where the search ended. Three walks visit all nodes: *in-order* (left, node,
right) gives the keys sorted, *pre-order* (node first) suits copying, *post-order* (children first) suits
freeing.

The number of steps is the *height*. Insert 50, 30, 70, 20, 40, 60, 80 and the tree has 3 levels. Insert the same keys in sorted
order and each one becomes the right child of the last: 7 levels, a linked list with extra pointers. Random order is
harmless (1,000 random keys gave 20 levels in a test, the ideal is 10), but real data often arrives sorted. Balanced trees (red-black, AVL) repair the
shape at each insertion and guarantee $\log n$.

![Searching 60 in a balanced tree takes three looks. The same keys inserted in sorted order form a chain of seven.](assets/32_trees_hash_maps_and_sliding_window-search.svg)
*Three looks in a balanced tree of seven keys. Sorted input turns the same tree into a list.*

**Hash map.** A hash function turns the key into a slot number. In the best case one look is enough. Two different keys can get the
same slot, a *collision*:

- *Chaining:* each slot holds a list of entries.
- *Open addressing:* take the next free slot (linear probing). No pointers, but the table must never be completely full, or
  the search needs a limit on its steps.

The *load factor* is entries divided by slots. Above about 0.7, linear probing becomes clearly slower. A low load factor buys
speed with memory; it does not save any.

> [!WARNING]
> With open addressing, a deleted slot must be marked "deleted", not "empty". A search stops at an empty slot and would
> miss every key that was once pushed past it.

A good hash function uses all bits of the key. `id % 8` looks only at the lowest three; part 3 shows what that costs.
A power-of-two size makes the modulo cheap but needs a mixing step first. When keys come from outside, an attacker can choose colliding ones; server software
therefore adds a random secret to the hash.

**Often the table wins.** If all keys are known at build time, sort them in a `const` array and use binary search. The standard library has
`bsearch` (7.22.5.1). Written by hand, compute the middle as `lo + (hi - lo) / 2`; `(lo + hi) / 2` can overflow. For
1,000 entries the search needs at most 10 steps, every time. For ten entries a plain loop is fine.

**Sliding window.** Many tasks look at the last *k* samples or at a connected part of an array. Computing everything again for each
position costs $n \times k$ operations. The window keeps its result and only corrects it: add the element that enters, remove the one
that leaves. The cost per step no longer depends on *k*.

- *Fixed width:* moving average, sum or number of errors in the last *k* cycles.
- *Variable width:* move the right end forward; while a condition is broken, move the left end. Each element enters and leaves once, so
  the total is proportional to $n$. Example: the longest stretch in which a signal varies by less than a limit.

Use integers for a running sum. With `float`, each addition and subtraction rounds, and the error stays in the sum for ever.

#### 2. In the Reference Package
These notes record no search tree and no hash map there. The usual answer is the first row of the table: the
configuration tools give each object a number, and that number selects a row in a generated table. The
[PDU Router](../../../19_AUTOSAR/08_Communication-Stack/01_learning/03_pdu_router.md) works like this: a handle is a local
lookup key into the generated tables, and a different one is used at each interface.

Lookup by *value* exists too: the interpolation libraries `Ifx` and `Ifl` in `NeoSrvLibs` read curves and maps
([Fixed-point arithmetic](06_fixed_point_arithmetic.md)). How they search the axis is not described in these notes (to verify).

#### 3. Worked Example
**Five CAN ids in a table with 8 slots.** The ids are 0x100, 0x108, 0x110, 0x118 and 0x120. All are multiples of 8, so
`id & 7` is 0 for each of them. The second hash multiplies by a large odd constant and takes the top three bits:

```c
slot = (uint32_t)(id * UINT32_C(2654435769)) >> 29;
```

Number of slots looked at, from [lookup.c](../02_example/32_trees_hash_maps_and_sliding_window/lookup.c):

| Id | 0x100 | 0x108 | 0x110 | 0x118 | 0x120 | 0x200 (absent) |
|---|---|---|---|---|---|---|
| Low bits | 1 | 2 | 3 | 4 | 5 | 6 |
| Multiplied | 1 | 2 | 1 | 4 | 1 | 2 |

The five insertions need 15 looks with the poor hash and 9 with the better one. The better one still has collisions: with 5
keys in 8 slots that is normal. A sorted table of five ids would need at most 3 steps.

**Moving average over 4 samples.** The input is 10, 20, 30, 40, 50. After 40 the sum is 100, the mean 25. The next sample replaces
10: 100 − 10 + 50 = 140, mean 35. One subtraction, one addition, one division, also for a window of 1,000.

#### 4. Elsewhere

| Environment | Tree | Hash map |
|---|---|---|
| C standard library | none (`bsearch`, `qsort` on arrays) | none |
| C++ | `std::map` (usually red-black) | `std::unordered_map` |
| Python, Java | –, `TreeMap` | `dict`, `HashMap` |
| Linux kernel | `rbtree`, maple tree | `hashtable.h`, `rhashtable` |

MISRA C:2012 forbids recursion (Rule 17.2) and the heap (Rule 21.3). Trees therefore need loops and a node pool; tables need neither.

**Related**
- [21 Recursion](21_recursion.md) · [30 Abstract data types and linked lists](30_abstract_data_types_and_linked_lists.md) · [31 Stacks and queues](31_stacks_and_queues.md): the window is a ring buffer
- [26 Function pointers and callbacks](26_function_pointers_and_callbacks.md): the compare function of `bsearch`

### Summary Section
(I write this part myself, from memory, after practising.)
