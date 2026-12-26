---
id: python-n-04-functions-modules-and-scope
title: Functions, modules and scope
kind: concept
sources:
  ref:
    - { title: "Python 3.14 tutorial", section: "4.9 More on Defining Functions; 6 Modules", url: "https://docs.python.org/3.14/tutorial/controlflow.html" }
    - { title: "Python 3.14 language reference", section: "4.2 Naming and binding", url: "https://docs.python.org/3.14/reference/executionmodel.html" }
    - { title: "Python 3.14 language reference", section: "5.3 Searching; 5.3.1 The module cache", url: "https://docs.python.org/3.14/reference/import.html" }
    - { title: "Python 3.14 documentation, Programming FAQ", section: "Core language", url: "https://docs.python.org/3.14/faq/programming.html" }
    - { title: "What's New in Python 3.15", section: "PEP 810: Explicit lazy imports", url: "https://docs.python.org/3/whatsnew/3.15.html" }
status: reviewed
---

# Cornell Notes

## Topic: Functions, modules and scope

### Cue Column
- How do you force the caller to write `factor=0.5`?
- When is a default value computed?
- Can a function change the list that you pass to it?
- In which order does Python search for a name?
- Why does `total += 1` fail if `total` is defined outside the function?
- What happens at the second `import` of the same module?
- How do two modules end up in a circular import?

### Notes Section

#### 1. Essence

**Parameters.** A call can give arguments by position or by name. Two marks in the definition restrict this:

```python
def scale(raw, /, factor=1.0, *, offset=0.0):
    return raw * factor + offset

scale(100, 0.5, offset=-40)      # fine
scale(100, 0.5, -40)             # TypeError: offset only by name
scale(raw=100)                   # TypeError: raw only by position
```

After `*` everything must be given by name. Use it for switches and for numbers that are easily swapped. `*args` collects further positional arguments in a tuple,
`**kwargs` further named ones in a dict. In a call the same marks unpack: `scale(*row, **options)`.

**Default values are computed once**, when `def` runs, and not at each call. A list as a default is therefore *one* list for all calls:

```python
def add(name, names=[]):         # wrong: remembers earlier calls
    names.append(name)
    return names

def add(name, names=None):       # right
    names = [] if names is None else names
    names.append(name)
    return names
```

![The function add has one default list that both calls fill; with None as the default each call makes its own list](assets/04_functions_modules_and_scope-shared-default.svg)
*One list for all calls above, a new list for each call below.*

**What is passed?** The object itself, not a copy. If the function calls `names.append(...)`, the caller sees the change. If it writes `names = []`, only the local name now refers to something else.
A function that changes its argument should return `None`, as `list.sort` does; a function that returns a new object should leave the argument alone, as `sorted` does.

**Scope.** Python searches a name in this order:

```mermaid
flowchart LR
    L["Local<br/>this function"] --> E["Enclosing<br/>functions around it"]
    E --> G["Global<br/>this module"]
    G --> B["Built-in<br/>len, print, open"]
    B --> N["NameError"]
```
*Inside out. "Global" means one module, not the whole program.*

- `if`, `for` and `with` make no scope of their own: a loop variable still exists after the loop.
- An assignment anywhere in a function makes the name local in the *whole* function. That is why `total += 1` raises `UnboundLocalError`: it reads a local name that has no value yet.
- `global total` or `nonlocal count` changes that. Often it is better to return the new value, or to use a class.
- A variable named `list`, `id` or `bytes` hides the built-in function of that name.

**Closures.** An inner function remembers the *variables* around it, not their values at that time. In a loop this surprises:

```python
late  = [lambda: i for i in range(3)]        # each call gives 2
bound = [lambda i=i: i for i in range(3)]    # 0, 1, 2
```

The default value `i=i` is computed when the lambda is created, so it stores the current number. `functools.partial` does the same more visibly.

**Modules.** Each `.py` file is a module.

| Form | Name you use afterwards |
|---|---|
| `import scaling` | `scaling.to_physical` |
| `from scaling import to_physical` | `to_physical` |
| `import numpy as np` | `np.array` |
| `from scaling import *` | Everything without a leading `_`; avoid it, nobody sees where a name comes from |

The first `import` runs the file from top to bottom and stores the module in `sys.modules`. Each later import, from any file, only takes it from there. So a module
is a simple place for data that exists once. It also means that slow work at the top level slows down every program that imports the module. Since Python 3.15 `lazy import name` can delay the
loading until the first use.

**Search path.** Built-in modules come first. Then Python tries the folders of `sys.path`: the folder of the started script (or the current folder with `-m`), then the
standard library, then the installed packages. A folder with `__init__.py` is a package, and `from .core import x` means "from my own package".

**Circular import.** Module `a` imports `b`, and `b` imports a name from `a` before `a` has reached its definition: `ImportError: cannot import name ...`. Move the common
part into a third module. An import inside a function also helps, but hides the problem.

**Privacy** is a convention: `_name` says "not for others". Nothing stops you from using it.

#### 2. In the Reference Package
No note describes how the Python scripts there are divided into modules. The C side has the same questions with other answers: headers decide what is visible, and `static` hides
a name for real ([C note 05](../../01_C/01_learning/05_header_roles_and_include_hubs.md), [C note 10](../../01_C/01_learning/10_storage_classes_and_linkage.md)).

#### 3. Worked Example
[main.py](../02_example/04_functions_modules_and_scope/main.py) uses the module [scaling.py](../02_example/04_functions_modules_and_scope/scaling.py). Part of its output:

```text
scaling: top level runs
temperature: 45.0
positional factor: TypeError
shared default: ['a', 'b']
fresh default : ['a'] ['b']
add(1): UnboundLocalError
calls counted in the module: 1
```

1. The first line comes from the import. It appears once, although `scaling` is imported three times.
2. 170 × 0.5 − 40 = 45. `factor` and `offset` are after `*`, so `to_physical(170, 0.5)` is refused.
3. `shared("b")` still contains the `"a"` of the call before.
4. The refused call never reached the body of the function, so the module counts one call.

#### 4. Elsewhere

| Question | C | C++ | Go |
|---|---|---|---|
| Named arguments | No; a struct with designated initializers | No | No |
| Default values | No | Computed at each call | No |
| Private to a file or package | `static` | Unnamed namespace | Lower-case first letter |
| Code at load time | No (constants only) | Constructors of global objects | `init()` |

**Related**
- [02 Script or module](02_interpreter_environments_and_projects.md) · [03 Names and objects](03_types_collections_and_loops.md) · [08 Classes](08_classes_dataclasses_and_type_hints.md)

### Summary Section
(I write this part myself, from memory, after practising.)
