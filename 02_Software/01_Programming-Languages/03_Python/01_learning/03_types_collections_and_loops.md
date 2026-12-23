---
id: python-n-03-types-collections-and-loops
title: Types, collections and loops
kind: concept
sources:
  ref:
    - { title: "Python 3.14 library reference", section: "Built-in Types: Truth Value Testing; Numeric Types; Sequence Types; Mapping Types", url: "https://docs.python.org/3.14/library/stdtypes.html" }
    - { title: "Python 3.14 language reference", section: "3.1 Objects, values and types", url: "https://docs.python.org/3.14/reference/datamodel.html" }
    - { title: "Python 3.14 tutorial", section: "5 Data Structures", url: "https://docs.python.org/3.14/tutorial/datastructures.html" }
    - { title: "Python 3.14 tutorial", section: "15 Floating-Point Arithmetic: Issues and Limitations", url: "https://docs.python.org/3.14/tutorial/floatingpoint.html" }
    - { title: "Python 3.14 library reference", section: "collections: Counter objects; deque objects; defaultdict objects", url: "https://docs.python.org/3.14/library/collections.html" }
status: draft
---

# Cornell Notes

## Topic: Types, collections and loops

### Cue Column
- What does `b = a` copy if `a` is a list?
- How wide is an `int`, and how do you get the behaviour of `uint8_t`?
- What do `-7 // 2` and `-7 % 2` give, and what does C give?
- Which values count as false?
- When do you use a list, a tuple, a dict, a set?
- Why must you not change a list while you loop over it?
- Why is `0.1 + 0.2 == 0.3` false?

### Notes Section

#### 1. Essence

**Names refer to objects.** A variable has no type and no storage of its own. It is a name for an object, and the object has the type. `b = a` gives the same object a second name:

```mermaid
flowchart LR
    a["name a"] --> L["list object<br/>[1, 2, 3]"]
    b["name b, after b = a"] --> L
    c["name c, after c = a.copy()"] --> M["another list object<br/>[1, 2, 3]"]
```
*After `b.append(4)` the name `a` also shows four elements. The copy `c` still has three.*

`a.copy()` is shallow: inner lists are shared. `copy.deepcopy` copies everything. `==` compares values, `is` asks whether two names refer to the same object. Use `is` only for `None`.

**Numbers**

| Topic | Python | C |
|---|---|---|
| Width of `int` | Any size; never overflows | Fixed; unsigned wraps, signed overflow is undefined |
| `7 / 2` | `3.5`, always a `float` | `3` for integers |
| `-7 // 2` and `-7 % 2` | `-4` and `1`: rounds down | `-7 / 2` is `-3`, `-7 % 2` is `-1`: cuts towards 0 |
| `~5` | `-6` | Depends on the width of the type |
| `round(2.5)` | `2`: a tie goes to the even number | `round(2.5)` is `3.0` |

If a script computes what the ECU computes, *you* must cut the result to the width: `x & 0xFF` for `uint8_t`. For a signed number, subtract 256 if the highest bit is set.

`float` is a C `double`. Most decimal fractions cannot be stored exactly, so compare with `math.isclose` and not with `==`. `math.isclose` is relative; for a comparison with 0 pass `abs_tol`.

**Reading and writing numbers**

| Wanted | Code | Result |
|---|---|---|
| Text to number | `int("1F", 16)`, `int("0x1F", 0)` | `31` |
| Hex with 0x and leading zeros | `f"{255:#06x}"` | `0x00ff` |
| Binary | `f"{5:08b}"` | `00000101` |
| Two decimals | `f"{3.14159:.2f}"` | `3.14` |

`int(text, 0)` reads the prefix, but refuses `"010"`: a leading zero could mean octal.

**True and false.** `False`, `None`, `0`, `0.0` and every *empty* container count as false. Everything else is true, also the text `"0"`. So
`if value:` treats a measured 0 like a missing value. Write `if value is not None:` when 0 is allowed.

**Four containers**

| Type | Written as | Use it for | Notes |
|---|---|---|---|
| `list` | `[3, 1, 2]` | A row of similar things that changes | `x in list` looks at every element |
| `tuple` | `(0x100, 8)` | A few values that belong together | Cannot be changed; can be a dict key |
| `dict` | `{"id": 0x100}` | Look up by key | Keeps the order of insertion |
| `set` | `{1, 2}` | Membership, no duplicates, differences | No order; `set()` is the empty one |

- A tuple with one element needs a comma: `(5,)`. `(5)` is just 5.
- `d["x"]` raises `KeyError` if the key is missing; `d.get("x", 0)` returns the default.
- Set operators save loops: `used - known`, `a & b`, `a | b`. The keys of a dict can do this too.
- `collections` adds `Counter` (count things), `defaultdict(list)` (group things) and `deque` (queue, ring buffer with `maxlen`).

**Loops** go over *elements*, not over an index:

```python
for number, line in enumerate(lines, start=1):   # with a counter
    ...
for name, size in sizes.items():                 # keys and values
    ...
for old, new in zip(before, after, strict=True): # two lists of equal length
    ...
```

Without `strict=True`, `zip` stops silently at the end of the shorter list.

**Comprehensions** build a collection in one expression: `[f(x) for x in items if x > 0]`. With braces you get a set or a dict. With round brackets you get a *generator*:
it computes one element at a time and can be used only **once**. `sum(x * x for x in data)` needs no list in memory.

**Two traps**

```python
values = [2, 2, 3]
for v in values:
    if v == 2:
        values.remove(v)     # result: [2, 3], one 2 was skipped

grid = [[0] * 2] * 2         # the same inner list twice
grid[0][0] = 1               # [[1, 0], [1, 0]]
```

Build a new list instead: `[v for v in values if v != 2]` and `[[0] * 2 for _ in range(2)]`. A dict that gets a new key during a loop raises `RuntimeError`.

#### 2. In the Reference Package
No note records which Python types the scripts there use. The rules matter when a script has to give the same number as the ECU: integers there have a fixed width
([C note 01](../../01_C/01_learning/01_fixed_width_and_platform_types.md)) and physical values are often scaled integers
([C note 06](../../01_C/01_learning/06_fixed_point_arithmetic.md)).

#### 3. Worked Example
[frames.py](../02_example/03_types_collections_and_loops/frames.py) looks at five CAN frames. Part of its output:

```text
200 + 100 = 300, as uint8: 44
0xFF as int8: -1, ~0x0F as uint8: 0xf0
frames per id: {'0x100': 3, '0x200': 1, '0x300': 1}
not in the list of known ids: ['0x300']
longest gap: 25 ms after frame 2
```

1. 300 is `0x12C`. The lowest eight bits are `0x2C`, which is 44.
2. `Counter` counts the ids. `count.keys() - KNOWN` is a set difference: ids that were seen but are not expected.
3. `itertools.pairwise` gives the neighbours (0, 1), (1, 2) and so on. The largest difference is 40 − 15 = 25 ms.
4. `max` compares tuples from left to right, so the pair `(gap, index)` brings the index along.

#### 4. Elsewhere

| | List that grows | Look up by key | Integer overflow |
|---|---|---|---|
| C | By hand with `realloc` | By hand | Wraps or undefined |
| C++ | `std::vector` | `std::unordered_map` | As in C |
| Go | Slice | `map` | Wraps |
| Rust | `Vec` | `HashMap` | Panics in debug builds, wraps in release builds |

For large arrays of numbers there is NumPy. Its integers have a fixed width again and wrap.

**Related**
- [04 Functions and scope](04_functions_modules_and_scope.md) · [06 Bytes](06_bytes_struct_and_hex_files.md) · [08 Classes](08_classes_dataclasses_and_type_hints.md)
- [C: bitwise operators](../../01_C/01_learning/14_bitwise_operators_and_masks.md)

### Summary Section
(I write this part myself, from memory, after practising.)
