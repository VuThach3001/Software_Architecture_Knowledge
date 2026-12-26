---
id: rust-n-02-ownership-borrowing-and-lifetimes
title: Ownership, borrowing and lifetimes
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Understanding Ownership; Validating References with Lifetimes; Smart Pointers", url: "https://doc.rust-lang.org/book/" }
    - { title: "The Rustonomicon", section: "Ownership and Lifetimes; Lifetime Elision; Leaking", url: "https://doc.rust-lang.org/nomicon/" }
    - { title: "Rust standard library", section: "Module core::cell", url: "https://doc.rust-lang.org/core/cell/" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Ownership, borrowing and lifetimes

### Cue Column
- Who frees a value, and when?
- What happens to `a` after `let b = a;` for a vector, and for a number?
- Which two kinds of borrow exist, and which rule connects them?
- When does a borrow end?
- What does `'a` in a function signature say, and what does it not do?
- When do you need `Cell`, `RefCell`, `Rc` or `Box`?
- Which bugs of C does this prevent, and which not?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> Owned: let v = ...
    Owned --> Shared: &v
    Shared --> Owned: last use
    Owned --> Exclusive: &mut v
    Exclusive --> Owned: last use
    Owned --> Moved: let w = v
    Owned --> [*]: end of scope
```
*Any number of shared borrows, or one exclusive borrow: while somebody reads, nobody writes. While somebody writes, nobody else reads. The compiler checks this; nothing of it exists at run time.*

**Ownership.** Each value has exactly one owner, a variable or a field. When the owner goes out of scope, the value is *dropped*: memory is freed, files and locks are closed. Variables are dropped in
reverse order of their declaration. Your own clean-up goes into `impl Drop`.

**Move and copy**

| | Types | After `let b = a;` |
|---|---|---|
| Move | `Vec`, `String`, `Box`, most structs | `a` can no longer be used |
| Copy | Numbers, `bool`, `char`, `&T`, small structs with `#[derive(Clone, Copy)]` | Both are valid |

A move copies the few bytes of the value itself, never the heap data behind it. Passing to a function and returning are moves too. A real second copy is always visible: `a.clone()`.

![Code and memory side by side: a vector moves from first to second, is borrowed by view, grows after the borrow has ended, and is freed at the end of the scope](assets/02_ownership_borrowing_and_lifetimes-move-and-borrow.svg)
*A move changes the owner; the numbers on the heap stay where they are. A push during the borrow would be error E0502.*

**Borrowing** gives access without giving away the value:

```rust
fn count(data: &[u8]) -> usize {
    data.len() // reads: shared borrow
}

fn append(data: &mut Vec<u8>, value: u8) {
    data.push(value); // changes: exclusive borrow
}
```

The caller writes `count(&v)` and `append(&mut v, 4)`, so a change is visible at the call. A borrow ends at its *last use*, not at the end of the block.

**What the compiler says**

| Error | Situation |
|---|---|
| E0382 | Use after move |
| E0502 | `push` while a reference to an element is still used |
| E0499 | Two exclusive borrows at the same time |
| E0505 | Move of a value that is borrowed |
| E0597 | A reference lives longer than its value |
| E0106 | Lifetime missing in a signature |

`rustc --explain E0502` prints an explanation with an example.

**Slices** (`&[T]`, `&str`) are an address with a length. A parser can return parts of its input without copying, and the compiler makes sure that the buffer is still there. As parameter prefer
`&[T]` to `&Vec<T>` and `&str` to `&String`: then arrays and literals fit too.

**Lifetimes** give a name to "how long is this reference valid":

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}
```

This says: the result may point into `a` or `b`, so use it only while both are valid. A lifetime never extends the life of a value; it only describes a relation that the compiler then checks. With one reference as input, or with `&self`, you can leave it
out. A struct that contains a reference needs one: `struct Parser<'a> { input: &'a [u8] }`. `'static` means "may live until the end of the program", as for texts in the source and for `static` variables.

**When one owner is not enough**

| Type | For | Price |
|---|---|---|
| `Box<T>` | Value on the heap, recursive types | An allocation |
| `Rc<T>`, `Arc<T>` | Several owners; `Arc` also between threads | A counter |
| `Cell<T>` | Change a small value behind `&` | None; only get and set, one thread |
| `RefCell<T>` | Borrow rule checked at run time | A flag; panics if the rule is broken |
| `Mutex<T>` | The same between threads | Waiting |

If the compiler refuses a design, the first question is not "which of these types?", but "who should own this?". Often it helps to copy a number out, to borrow for a shorter time, or to use an index instead of a reference.

**What is not prevented:** memory leaks (two `Rc` that point to each other, `mem::forget`), deadlocks, and wrong logic. All of these are possible in safe code.

#### 2. In the Reference Package
The C compiler there covers one small part of these rules: returning a pointer to a local variable is raised to an error ([C: stack, heap and lifetime](../../01_C/01_learning/11_stack_heap_and_lifetime.md)). Who may write shared
data is a matter of design: each module protects its state by exclusive areas ([C: volatile and const](../../01_C/01_learning/02_volatile_const_and_qualifiers.md)). In Rust both would be a question
for the type checker. No Rust is recorded there.

#### 3. Worked Example
[ownership.rs](../02_example/02_ownership_borrowing_and_lifetimes/ownership.rs) prints:

```text
moved: [1, 2, 3], copy of a number: 7 7
length 3, after push [1, 2, 3, 4]
header [2, 2], payload [98, 1]
longest: engine
close port B
close port A
end of main
```

1. *Move:* the vector goes from `first` to `second`. Printing `first` afterwards is error E0382.
2. *Frame:* `split` returns two slices of the received bytes. A length byte that is too large gives `None`, not a read behind the buffer.
3. *Drop:* the ports close at the inner brace, the last one first.

[fails.rs](../02_example/02_ownership_borrowing_and_lifetimes/fails.rs) has four programs that must not compile. The one for E0502 is the classic bug of C and C++: `push` can move the elements, and the old reference would point to freed memory.

#### 4. Elsewhere

| Language | Who frees | Shared access |
|---|---|---|
| C | The programmer | By agreement |
| C++ | Destructors, smart pointers; a moved-from object stays valid, but its content is open | By agreement, `const` |
| Go, Python, Java | Garbage collector | Locks by hand |
| Rust | The owner, decided at compile time | Checked by the compiler |

**Related**
- [03 Types](03_types_enums_and_pattern_matching.md) · [06 Closures and captures](06_collections_iterators_and_closures.md) · [07 Unsafe](07_unsafe_and_c_interoperability.md) · [10 Shared state](10_interrupts_and_shared_state.md)

### Summary Section
(I write this part myself, from memory, after practising.)
