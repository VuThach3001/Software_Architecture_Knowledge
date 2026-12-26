---
id: cpp-n-02-namespaces-and-linkage
title: Namespaces and linkage
kind: concept
packages: [NeoAirMod]
sources:
  ref:
    - { title: "ISO C++17 (draft N4659)", section: "[basic.namespace], [namespace.udir], [namespace.udecl], [basic.link], [basic.lookup.argdep]", url: "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2017/n4659.pdf" }
    - { title: "C++ Core Guidelines", section: "SF.6, SF.7, SF.21, SF.22", url: "https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
status: reviewed
---

# Cornell Notes

## Topic: Namespaces and linkage

### Cue Column
- Which problem does a namespace solve that a prefix such as `adc_` does not?
- What is the difference between a using *declaration* and a using *directive*?
- Why is `using namespace std;` in a header harmful?
- What does an unnamed namespace do, and what did `static` do before?
- How does `std::cout << x` find an operator that nobody qualified?
- Does a namespace cost memory or time?

### Notes Section

#### 1. Essence

| Way to reach a name | Example | Scope of the effect | Use it |
|---|---|---|---|
| Qualified name | `adc::read()` | This one use | Default, always clear |
| Using declaration | `using adc::read;` | One name, this block | In a function, for a name used often |
| Using directive | `using namespace adc;` | All names, this scope | Seldom; never in a header |
| Alias | `namespace fs = std::filesystem;` | A shorter name | Long nested namespaces |
| Unnamed namespace | `namespace { … }` | This source file | File-private helpers |

*From top to bottom the notation gets shorter, and the risk of a silent clash grows.*

![Two namespaces both contain a function init. A qualified name is always clear. After two using directives the short name fits both, and the compiler refuses it.](assets/02_namespaces_and_linkage-which-init.svg)
*Same short name, two functions. The name of the namespace decides, and without it the compiler does not guess.*

**A namespace is a scope with a name.** Two libraries can both have a function `init`: `adc::init()` and `can::init()` are different
functions. In C you write the prefix by hand into every name. A namespace is better in three points: inside it you use the short name, an
alias can shorten it outside, and the compiler checks it.

```cpp
namespace drv::adc {              // nested form since C++17
    constexpr int channels = 8;
    int read(int ch) { return (ch < channels) ? 100 * ch : -1; }
}
namespace adc = drv::adc;         // alias
int value = adc::read(3);
```

A namespace is *open*: several files can add names to it. Only `std` is closed: adding your own functions there is undefined, with a few
listed exceptions ([namespace.std]).

**The scope operator `::`** also works without a left side: `::write(…)` means the global function. You need it inside a class or
namespace that has its own `write`.

**Declaration or directive?** A using *declaration* brings one name in, as if it were declared at this place. If the name exists there
already, the compiler complains. A using *directive* only makes the names *visible*. A clash is then reported at the use, perhaps months later:

```cpp
#include <algorithm>
using namespace std;
int count = 0;
void tick() { count++; }          // error: `count` is ambiguous (std::count)
```

The code compiles until somebody includes `<algorithm>`, directly or through another header. Worse is a call that stays legal but selects a
different overload. That is why a directive must never stand in a header: every file that includes it is affected and cannot undo it.

**Private to a file.** Names in an unnamed namespace have *internal linkage*: other files can define the same names, and the compiler can
warn about unused functions and inline them more freely. `static` on a function or variable does the same; only the unnamed namespace also
works for classes. This matters: two files with different local `struct Item` definitions break the one-definition rule, and the
linker may silently keep one of two member functions with the same name.

**Linkage of constants.** A `const` or `constexpr` variable at namespace scope has internal linkage in C++, unlike in C. A constant can
therefore stand in a header, but each file gets its own copy if the address is needed. `inline constexpr` (C++17) gives one common object.

**Argument-dependent lookup.** An unqualified call also searches the namespaces of its argument types ([basic.lookup.argdep]):

```cpp
std::string s = "x";
std::cout << s;                   // finds std::operator<< through the types
auto it = begin(s);               // finds std::begin, because s is a std::string
```

Without this rule no operator from a library would be usable in normal notation. The practical advice: put a type, its operators and
its helper functions in the *same* namespace.

**No cost.** A namespace exists for the compiler only. It becomes a part of the mangled name (`_ZN3drv3adc4readEi`) and needs no memory
and no time. Long names make only the debug information larger.

**Common mistakes**
- An unnamed namespace *in a header*: every file gets its own copy of the variables, and changes in one file are invisible in the others.
- Deep nesting such as `company::product::layer::module::detail`. Two levels are normally enough.
- A namespace for each class. The class already is a scope.

#### 2. In the Reference Package
The package is C and solves both problems with conventions. A module prefix stands in every global name, and private state is
`static`; in `NeoEGRClgLP_Mon` it lives in the `_priv.h` header
([Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md)).
In C++ the prefix would be a namespace and the private header an unnamed one.

#### 3. Worked Example
Two drivers with the same function names, and one private helper in each. From
[namespaces.cpp](../02_example/02_namespaces_and_linkage/namespaces.cpp):

```text
adc::init -> 8 channels
can::init -> 500 kbit/s
local using: 8
ADL: speed 500 kbit/s
```

1. `adc::init` and `can::init` live side by side. In C the second definition would be an error at link time.
2. `using adc::init;` inside one block makes `init()` short there, and only there.
3. The last line calls `print(rate)` without a namespace. The argument has the type `can::BitRate`, so the compiler looks in `can` and finds
   `can::print`.

If you put `using namespace adc; using namespace can;` at the top of `main`, the program still compiles until the first unqualified
`init()`. Then the call is ambiguous.

#### 4. Elsewhere

| Language | Same job |
|---|---|
| C | Prefix by hand, `static` for private names ([C note 10](../../01_C/01_learning/10_storage_classes_and_linkage.md)) |
| Python | Each file is a module; `import x`, `from x import y` |
| Go | The package; names with a capital letter are visible outside |
| Rust | `mod`, `use`; private unless `pub` |

The C++ Core Guidelines say the same in short form: no `using namespace` at global scope in a header (SF.7), an unnamed namespace for
internal entities in source files (SF.22), none in headers (SF.21).

**Related**
- [01 Program structure and compilation](01_program_structure_and_compilation.md) · [07 Functions and overloading](07_functions_and_overloading.md) · [13 Operator overloading](13_operator_overloading.md)

### Summary Section
(I write this part myself, from memory, after practising.)
