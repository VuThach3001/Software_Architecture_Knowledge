---
id: c-n-25-double-and-void-pointers
title: Double pointers and void pointers
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.5, 6.3.2.3, 6.5, 6.5.3.2, 6.5.6, 6.7.6.1", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Arithmetic on void- and Function-Pointers", url: "https://gcc.gnu.org/onlinedocs/gcc/Pointer-Arith.html" }
    - { title: "MISRA C:2012", section: "Rules 11.3, 11.5, 18.5" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/data", symbols: [_merged_dat.c] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: draft
---

# Cornell Notes

## Topic: Double pointers and void pointers

### Cue Column
- When does a function need `T **` instead of `T *`?
- Why is `int **` not the type of a two-dimensional array?
- What may you do with a `void *`, and what not?
- Which information is lost when an address becomes a `void *`?
- Why is `void **` *not* a generic "pointer to any pointer"?
- How do you read a 32-bit value from an unaligned position in a byte buffer?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    PP["pp<br/>type int **"] -->|"*pp"| P["p<br/>type int *"]
    P -->|"**pp or *p"| X["x<br/>type int"]
    V["v<br/>type void *"] -.->|"address only,<br/>type unknown"| X
```
*A double pointer adds one step, and each step has a type. A void pointer keeps the address and forgets the type.*

**Why a pointer to a pointer?** C passes arguments by value. A function that shall change the caller's `int` gets an `int *`; one that shall
change the caller's *pointer* gets the address of that pointer:

```c
static int zero;
void bad(int *p)   { p = &zero; }    /* changes the local copy only */
void good(int **p) { *p = &zero; }   /* changes the caller's pointer */
```

Three uses cover almost everything:

- **Out-parameter.** `int channel_take(Channel **out)` returns a status and delivers the pointer through `out`. Write `*out` on
  every path, also on failure (`NULL`), so that the caller never holds garbage.
- **List of pointers.** `char *argv[]` as a parameter is really `char **argv`. `argv[argc]` is a null pointer, so
  the list ends itself.
- **Pointer to a link** in a list, which removes the special case for the first node ([30](30_abstract_data_types_and_linked_lists.md)).

**A table of pointers is not a matrix.** `int m[3][4]` is one block of 12 `int`. Used in an expression, it becomes a pointer
to its first *row*, type `int (*)[4]`. An `int **` points to a *pointer*. Casting `m` to `int **` makes the program read array
elements as addresses.

| Declaration | Memory (4-byte `int`) | Pass it as |
|---|---|---|
| `int m[3][4]` | 48 bytes in one block | `int (*p)[4]` |
| `int *row[3]` | 3 pointers: 12 bytes on a 32-bit CPU, 24 on a 64-bit CPU; the rows lie elsewhere | `int **p` |

**`const` at two levels.** `int *` converts to `const int *` by itself, but `int **` does not convert to `const int **`. Otherwise one
could store the address of a `const` object in a plain `int *`, and then write to it.

**`void *`: an address without a type.** Every object pointer converts to `void *` and back without a cast, and the value
survives the round trip (6.3.2.3). In C++ the way back needs a cast. What a `void *` cannot do:

- **No dereferencing.** The compiler knows neither size nor meaning.
- **No arithmetic in ISO C.** GCC allows `v + 1` as an extension, with a step of one byte; `-Wpedantic` warns. Convert to
  `unsigned char *` first.
- **No functions.** ISO C defines no conversion between function pointers and `void *`. POSIX demands it for `dlsym`
  ([27](27_static_and_shared_libraries.md)).

A generic function therefore needs what the type would have told it: the *size* (`memcpy`), the *number* of elements and a
comparison function (`qsort`), or a context that only the owner understands (callbacks, [26](26_function_pointers_and_callbacks.md)).

> [!WARNING]
> `void **` is not generic. It points to an object of type `void *`. Passing `(void **)&int_ptr` and writing through it accesses
> an `int *` as a `void *`, which breaks the aliasing rule (6.5). Return a `void *` instead.

**The way back must be right.** `void *` silences the compiler, so the check is yours. Convert back to the type that the object really
has. If the address is not aligned for the target type, the *conversion* is already undefined (6.3.2.3). On some CPUs the access then
traps, on others it is only slow.

**Embedded view.** Drivers take `void *` or byte pointers for payload, and tables of pointers select a data set. A `const` table
of `const` pointers stays in flash. Each level of indirection costs one more load, so copy `*pp` to a local variable before a loop.

#### 2. In the Reference Package
- **Calibration through pointer tables.** The parameters of a feature form one structure, and a constant pointer leads to
  it. The merged data file has 1,351 such pairs. The pointer only organises the access; when a tool calibrates in RAM, overlay hardware
  redirects the read
  ([Calibration and measurement data code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/06_calibration_and_measurement_data_code.md)).
- **Diagnostics about pointers.** Returning a pointer to a local variable is a compile error; a cast to a pointer with
  stricter alignment gives a warning
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).

#### 3. Worked Example
**A 32-bit value at an odd position.** A received frame has one id byte, then a 32-bit value.

```c
static uint32_t read_u32(const void *src)
{
    uint32_t value;
    memcpy(&value, src, sizeof value);
    return value;
}

uint32_t w = read_u32(&frame[1]);          /* defined on every CPU  */
/* uint32_t w = *(uint32_t *)&frame[1];       undefined             */
```

1. If `frame` starts at address 0x2000, the value starts at 0x2001. That is not a multiple of 4, so the cast is undefined.
2. Even at an aligned address, reading `unsigned char` elements as `uint32_t` breaks the aliasing rule. `memcpy` copies
   bytes and has neither problem.
3. It is not slow: with a constant size, compilers replace the call by one load, or by byte loads where the CPU needs them.
4. The byte *order* is still that of the CPU. If the sender uses the other one, swap the bytes.

The full program [pointers.c](../02_example/25_double_and_void_pointers/pointers.c) also shows the out-parameter, a list that ends with `NULL` and a generic
swap. Its last line is `word at offset 1: 0x12345678`.

#### 4. Elsewhere

| Need | C | C++ | Rust |
|---|---|---|---|
| Change the caller's pointer | `T **` | `T *&`, or return a smart pointer | `&mut Option<Box<T>>` |
| Any type | `void *` + size | Template, `std::span`, `std::any` | Generics, traits |
| Matrix parameter | `int (*p)[4]` | `std::array`, `std::mdspan` | `&[[i32; 4]]` |

MISRA C:2012: Rule 11.5 (advisory) warns about converting `void *` to an object pointer, Rule 11.3 forbids casts between
pointers to different object types (character types excepted), and Rule 18.5 (advisory) allows at most two levels of pointers.

**Related**
- [02 volatile, const and qualifiers](02_volatile_const_and_qualifiers.md) · [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md) · [16 Unions and type punning](16_unions_and_type_punning.md)
- [26 Function pointers and callbacks](26_function_pointers_and_callbacks.md) · [28 Assert and stdlib](28_assert_and_stdlib.md)

### Summary Section
(I write this part myself, from memory, after practising.)
