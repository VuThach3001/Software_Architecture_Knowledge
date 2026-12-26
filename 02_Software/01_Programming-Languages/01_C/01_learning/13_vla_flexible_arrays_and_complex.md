---
id: c-n-13-vla-flexible-arrays-and-complex
title: "Variable-length arrays, flexible array members and complex numbers"
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.5.3.4, 6.7.2.1, 6.7.6.2, 6.10.8.3, 7.3, Annex G", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Arrays of Length Zero; Arrays of Variable Length", url: "https://gcc.gnu.org/onlinedocs/gcc/Zero-Length.html" }
    - { title: "MISRA C:2012", section: "Rules 18.7, 18.8" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Variable-length arrays, flexible array members and complex numbers

### Cue Column
- What is variable in a variable-length array, and what is not?
- Why is a VLA dangerous on a small stack, and what do you use instead?
- How do you calculate the memory for a structure with a flexible array member?
- Why does `*b = *a` not copy such a structure completely?
- Which of the three features may a C11 compiler leave out?
- Where do complex numbers help an engineer, and why are they rare on targets?

### Notes Section

#### 1. Essence

C99 added three features that are often taught together. They solve different problems:

| Feature | Looks like | Idea | Optional in C11? | MISRA C:2012 |
|---|---|---|---|---|
| Variable-length array (VLA) | `double v[n];` | Local array, size from a run-time value | Yes, `__STDC_NO_VLA__` | Forbidden (18.8) |
| Flexible array member | `uint8_t data[];` as last member | Header and payload in one block | No | Forbidden (18.7) |
| Complex numbers | `double complex z;` | Arithmetic with real and imaginary part | Yes, `__STDC_NO_COMPLEX__` | — |

*Two of them deal with sizes known only at run time; the third is a number type.*

##### Variable-length arrays

The size is calculated when the declaration is reached, and then it stays. "Variable" describes the *length expression*, not an array that
can grow: after `int n = 5; double v[n]; n = 9;` the array still has five elements. `sizeof v` is calculated at run time (6.5.3.4).
A VLA cannot be static, cannot be at file level and cannot have an initialiser list.

What makes it risky:

- **No error handling.** `malloc` can return `NULL`; a VLA that is too large just overflows the stack.
- **No limit.** If `n` comes from a message, the sender decides how much stack you use. `n` = 0 or negative is undefined behaviour (6.7.6.2).
- **No stack analysis.** For `void f(int n) { char b[n]; use(b); }`, `gcc -fstack-usage` reports `8 dynamic` instead of a fixed number.

Use an array with the maximum size and check `n` against it. That costs the same stack in the worst case, and the worst case is what you must
plan for anyway. `-Wvla` finds every VLA.

One relative is useful and allocates nothing: a parameter `int a[n][m]`. It lets a function take a matrix of any size and index it
normally. MISRA and `-Wvla` reject it as well. C23 makes this parameter form mandatory for compilers again, while VLA objects stay optional.

##### Flexible array members

The last member of a structure may be an array without a size (6.7.2.1). It adds nothing to `sizeof`; the memory behind it must be provided:

```c
typedef struct {
    uint16_t id;
    uint8_t  length;
    uint8_t  data[];          /* must be last, not the only member */
} Frame;

Frame *f = malloc(sizeof(Frame) + length);
```

One allocation instead of two: header and data lie side by side, one `free` releases both. The pattern fits messages, log entries and strings with a length.

![A flexible array member adds nothing to sizeof. malloc provides the bytes behind the header.](assets/13_vla_flexible_arrays_and_complex-frame.svg)
*The array adds nothing to `sizeof`. Header and data come from one `malloc` and go back with one `free`.*

Mistakes:

- **Assignment copies only the header.** `*b = *a` ignores the flexible part. Use `memcpy` with the full size.
- **`sizeof` is not the start of the data.** Here `sizeof(Frame)` is 4 because of padding, but `data` begins at offset 3. `sizeof(Frame) + length` is a safe size,
  slightly too large. `offsetof(Frame, data) + length` is the exact number of bytes in use.
- **No arrays of it, and no member of another structure.** GCC accepts some of these cases, and also a static initialiser for the flexible part, as extensions.
- **`length` can lie.** Check it against the memory that is really there.

Older code writes `data[1]` or the GNU form `data[0]`. Access beyond the declared size of `data[1]` is undefined; `data[]` is the
correct form.

##### Complex numbers

`<complex.h>` gives the type `double complex` (also `float`, `long double`), the constant `I`, the operators `+ - * /` and functions such as
`cabs` (magnitude), `carg` (angle), `creal`, `cimag`, `conj` and `cexp`. The memory layout is an array of two: real part, imaginary part. There
is no `<` for complex numbers.

`double imaginary` exists only if the compiler supports the optional Annex G. GCC does not: `_Imaginary` is a syntax error there. If the
name `I` disturbs you, use `#undef I` and `_Complex_I`.

On a target, complex arithmetic pulls in library code, and a multiplication handles special cases such as infinity. Signal-processing libraries therefore use plain arrays with
real and imaginary part in turn. For calculations on a PC, `complex` is exactly right.

#### 2. In the Reference Package
Variable-length arrays are switched off for all C code: the compile command contains `--no_vla` next to `-c99`
([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)). A
violation is thus a compile error, not a finding in a review. The notes in this repository record no use of flexible array members or of `<complex.h>`; the
sources were not searched for them (to verify).

#### 3. Worked Example
**A frame with 10 data bytes.** [flexible_frame.c](../02_example/13_vla_flexible_arrays_and_complex/flexible_frame.c) copies a frame into a new
block and prints:

```text
sizeof(Frame) = 4, data starts at 3
10 payload bytes: 13 bytes needed
copy: id 0x123, length 10, last byte 9
```

`malloc(sizeof(Frame) + 10)` would ask for 14 bytes; 13 are used. The code never asks for less than `sizeof(Frame)`, because a structure object must be complete even
when the payload is empty.

**An RC low-pass, as a formula and as code.** With $H = 1 / (1 + j\,2\pi f R C)$, $R$ = 10 kΩ and $C$ = 100 nF, the core of
[rc_filter.c](../02_example/13_vla_flexible_arrays_and_complex/rc_filter.c) is one line:

```c
double complex h = 1.0 / (1.0 + I * (2.0 * pi * f * R * C));
```

| Frequency | `cabs(h)` | `carg(h)` in degrees |
|---:|---:|---:|
| 15.9 Hz | 0.995 | −5.7 |
| 159.2 Hz (cut-off) | 0.707 | −45.0 |
| 1,591.5 Hz | 0.100 | −84.3 |

At the cut-off frequency the gain is $1/\sqrt{2}$, ten times higher it falls to a tenth: the expected 20 dB per decade.

#### 4. Elsewhere

| Need | C++ | Rust | Linux kernel |
|---|---|---|---|
| Array with run-time size | `std::vector` (VLA only as extension) | `Vec` | No VLAs since 4.20; `kmalloc` |
| Header plus payload | No flexible members in the standard | Slice as last field | Common, with `struct_size()` against overflow |
| Complex numbers | `std::complex<double>` | crate `num-complex` | Not needed |

**Related**
- [08 C standards and coding rules](08_c99_subset_and_coding_rules.md) · [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md) · [15 Packing data and bit-fields](15_packing_data_and_bit_fields.md)

### Summary Section
(I write this part myself, from memory, after practising.)
