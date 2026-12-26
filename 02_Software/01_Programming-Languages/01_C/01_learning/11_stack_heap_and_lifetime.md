---
id: c-n-11-stack-heap-and-lifetime
title: "Stack, heap and lifetime"
kind: concept
packages: [NeoOs, NeoBswLib, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1, 7.5" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.4, 7.22.3", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Program Instrumentation Options (-fstack-usage)", url: "https://gcc.gnu.org/onlinedocs/gcc/Instrumentation-Options.html" }
    - { title: "MISRA C:2012", section: "Rules 17.2, 18.6, 21.3, Directive 4.12" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_MultiStackTrace.c" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main", symbols: [NEO_MAIN_STACK_INIT] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/compiler/mak/_prj_c_compilegroup_tool_cmd.mak" }
status: reviewed
---

# Cornell Notes

## Topic: Stack, heap and lifetime

### Cue Column
- Which three kinds of memory hold a C program's data, and who frees each?
- What is in a stack frame, and what happens when the stack is too small?
- What is a dangling pointer, and in which three ways does it arise?
- How do you call `malloc` and `realloc` correctly?
- Why do most ECUs work without a heap, and what replaces it?
- How do you find the stack size that a task needs?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph RAM["RAM of a small target (a typical layout)"]
        direction TB
        ST["Stack: locals, saved registers<br/>grows downwards"]
        FREE["free"]
        HP["Heap: malloc, grows upwards<br/>(often absent)"]
        BSS[".bss: static, zero at start"]
        DATA[".data: static, initial value from flash"]
        ST --- FREE --- HP --- BSS --- DATA
    end
```
*The linker fixes `.data` and `.bss`. Stack and heap change while the program runs, and without protection nothing stops them from meeting.*

| | Static | Stack (automatic) | Heap (allocated) |
|---|---|---|---|
| Lives | Whole run | Until its block ends | From `malloc` to `free` |
| Size known | At link time | Per function, worst case by analysis | At run time only |
| Start value | Given or zero | Indeterminate | Indeterminate (`calloc`: zero bytes) |
| Cost of getting it | None | One change of the stack pointer | A search, time varies |
| Typical failure | Does not fit: the linker reports it | Overflow at run time | `NULL`, leak, fragmentation |

The C standard speaks only of *storage duration* (6.2.4); "stack" and "heap" are how compilers and libraries
implement it. Static variables are never on the heap: they are in `.data` or `.bss`.

**A stack frame** holds what one call needs: return address, saved registers and those local variables that do not fit into
registers. Returning only moves the stack pointer back. The bytes stay, until the next call overwrites them. This is why an error with a
dead variable often *seems* to work.

**Stack overflow.** On a PC the operating system stops the program. On a microcontroller without a guard the stack simply writes over the
neighbouring variables, and the fault appears somewhere else. Typical causes are large local arrays, `printf`, recursion and nested
interrupts.

**Dangling pointers.** A pointer is only valid as long as its object lives (6.2.4). Three ways to break this:

```c
const uint8_t *Id_Get(void) { uint8_t id[4] = {1, 2, 3, 4}; return id; } /* 1 */

int *p = NULL;
{ int x = 3; p = &x; }        /* 2: x is gone after the brace   */

free(buf);
buf[0] = 1u;                  /* 3: use after free              */
```

GCC 13 with `-Wall -O2` warns about all three, but only in such simple cases. Repairs: let the caller supply the buffer, make the object
static (then it is shared by all callers), or return it by value.

![A function returns the address of a local array. Its stack frame is released and the next call overwrites it.](assets/11_stack_heap_and_lifetime-dangling.svg)
*Case 1 in pictures: the pointer survives, the object does not. The next call uses the same place on the stack.*

**Heap rules**

- Test the result: `malloc` returns `NULL` when nothing fits.
- Write `p = malloc(n * sizeof *p);` and check that `n * sizeof *p` cannot overflow; `calloc(n, size)` checks it in modern libraries.
- Never `p = realloc(p, n);`. If it fails, it returns `NULL`, the old block still exists, and you have lost its address: a *leak*. Use
  a second pointer.
- Each block is freed exactly once. Setting the pointer to `NULL` afterwards makes a later mistake visible. `free(NULL)` is allowed.
- Heap data is not "global". Whoever has the pointer can reach it, so decide who *owns* the block.

**Why embedded software avoids the heap.** The run time of `malloc` has no simple upper limit. After months of
operation, free memory may be split into pieces that are all too small (*fragmentation*). And what should a brake controller do with `NULL`? The usual
replacements are static objects with a fixed maximum size, and *pools* of equal blocks: constant time, no fragmentation. Many projects
allow allocation during start-up only.

#### 2. In the Reference Package
- The operating system is static: tasks, counters and resources come from generated tables, and nothing is created at run time (SWS_OS 7.1). The
  notes in this repository record no heap; whether one is configured anywhere was not examined (to verify).
- Each core sets one stack for each processor mode early in the start-up code (`NEO_MAIN_STACK_INIT`)
  ([Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).
- `neo_OsMeasmt_MultiStackTrace.c` measures stack use with watermarks: known words are written into the stack, and a periodic process looks which ones
  were overwritten
  ([Runtime and stack measurement](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md)).
- Returning a pointer to a local variable is a compile *error* here, not a warning
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).

#### 3. Worked Example
**How much stack does a call chain need?** A task calls `Log_Value`, which has `char line[64]` and calls `Log_Format` with
`char digits[10]`. Compiled for a Cortex-M4 (GCC 10.3, `-Os -fstack-usage`), the `.su` file says:

| Function | Frame |
|---|---:|
| `Task_10ms` | 0 bytes |
| `Log_Value` | 72 bytes |
| `Log_Format` | 40 bytes |

1. The deepest path adds up: 0 + 72 + 40 = 112 bytes.
2. `Log_Value` also calls `Uart_Send` from another file. Its frame is not in this `.su` file; if it needs more than 40 bytes, *that*
   path is the deepest one.
3. An interrupt on the same stack comes on top: a Cortex-M4 saves 32 bytes by itself (without floating-point registers), then the handler's own frame follows. With nested
   priorities, count one interrupt per level.
4. Calls through function pointers and recursion are not visible in the list. Measure with a watermark as a cross-check, then add a reserve.

**A pool instead of `malloc`:** [block_pool.c](../02_example/11_stack_heap_and_lifetime/block_pool.c) serves four blocks of 32 bytes from a static
array. Of five requests it serves 4 and refuses 1. After one block is returned, the next request succeeds. Its high-water mark, 4, tells whether the
pool has the right size.

#### 4. Elsewhere

| Environment | Memory management |
|---|---|
| Linux, Windows | Guard page below each thread stack; stack often 8 MB (Linux) or 1 MB (Windows) by default |
| FreeRTOS | One stack per task; `uxTaskGetStackHighWaterMark`; several heap versions or fully static creation |
| C++ | Destructors and `std::unique_ptr` free automatically |
| Rust | The compiler rejects dangling references |
| Java, Python | Garbage collector; pauses are hard to bound |

On a PC, `-fsanitize=address` or Valgrind finds leaks and use after free. MISRA C:2012 forbids `malloc` and `free` (21.3), dynamic allocation in
general (Directive 4.12), recursion (17.2) and keeping an address longer than its object lives (18.6).

**Related**
- [03 Sections and pragmas](03_sections_and_pragmas.md) · [10 Storage classes and linkage](10_storage_classes_and_linkage.md) · [21 Recursion](21_recursion.md) · [23 Debugging with GCC and GDB](23_debugging_with_gcc_and_gdb.md)
- [RAM initialisation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)

### Summary Section
(I write this part myself, from memory, after practising.)
