---
id: c-n-02-volatile-const-and-qualifiers
title: "volatile, const and the other qualifiers"
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "5.1.2.3, 5.1.2.4, 6.7.3, 6.7.3.1, 7.17", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "When is a Volatile Object Accessed?", url: "https://gcc.gnu.org/onlinedocs/gcc/Volatiles.html" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
status: reviewed
---

# Cornell Notes

## Topic: volatile, const and the other qualifiers

### Cue Column
- What exactly does `volatile` force the compiler to do, and what does it not promise?
- Why is `volatile` not enough to share a counter between an interrupt and a task?
- How do you read `const uint8_t *p` and `uint8_t *const p`?
- When does a `const` object end up in flash, and when not?
- What does a register that is `const volatile` look like in practice?
- What promise does the programmer make with `restrict`?

### Notes Section

#### 1. Essence

| Qualifier | Who is told what | Typical use |
|---|---|---|
| `const` | This code will not write through this name | Tables, calibration values, input buffers |
| `volatile` | Every read and write in the source must happen, in order | Registers, flags changed by an interrupt |
| `restrict` (C99) | Only this pointer reaches the data while it is in use | Copy and signal-processing loops |
| `_Atomic` (C11) | Accesses are indivisible and may order other accesses | Data shared between threads or cores |

**`const` is a promise about access.** Read a declaration from the name outwards:

```c
const uint8_t *in;          /* pointer to const data: *in = 0 is an error    */
uint8_t *const reg = base;  /* const pointer: reg = x is an error            */
const uint8_t *const t = lut;  /* neither may change                         */
```

Assigning to a `const` object breaks a constraint, so the compiler *must* report it. Casting the
`const` away and writing to an object that was *defined* `const` compiles, but is undefined
behaviour (6.7.3): the object may be in flash, or its value may already be folded into the code.
Only `const` objects with static storage duration normally go to read-only memory; a `const` local
variable lives in a register or on the stack like any other. Unlike a `#define`, a `const` object has a type, a
scope and an address, but in C it is not a constant expression: it cannot size a file-scope array
or label a `case`.

![An interrupt changes a flag in memory. Without volatile the loop keeps testing an old copy in a CPU register.](assets/02_volatile_const_and_qualifiers-flag.svg)
*Without `volatile` the loop tests an old copy in a register. With it, every pass reads the memory again.*

**`volatile` is about the generated accesses.** Normally the compiler may keep a value in a
register, merge two writes or drop a read whose result is unused. A volatile access is a *side
effect*: it is carried out exactly as the abstract machine says and is not reordered against other
volatile accesses (5.1.2.3).

```mermaid
flowchart TB
    Q{"Who else changes or sees the object?"}
    Q -->|"hardware register"| V["volatile"]
    Q -->|"interrupt on the same core,<br/>one aligned word, single writer"| V
    Q -->|"interrupt, wider than a word<br/>or read-modify-write"| L["volatile + short interrupt lock"]
    Q -->|"another thread or core"| A["_Atomic, mutex or OS service<br/>volatile is not enough"]
```
*`volatile` fixes the compiler's view of one object. It gives no indivisibility and no ordering towards other data.*

What `volatile` does **not** do:

- **No atomicity.** `counter++` is a read, an add and a write; an interrupt can come in between. A
  64-bit value on a 32-bit CPU needs two bus accesses and can be read half old, half new.
- **No ordering of ordinary data.** Filling a normal buffer and then setting a volatile `ready` flag
  lets the compiler move the buffer writes past the flag. It needs a barrier, a lock or an atomic.
- **No hardware ordering.** CPU, write buffer and cache may still reorder; on multicore or with DMA, use
  barrier instructions and cache maintenance.

A textbook rule says that globals shared between tasks "should be volatile". This is the
misconception behind many data races: between threads, unsynchronised access is a data race and undefined
behaviour, volatile or not (5.1.2.4).

**Both together.** `const volatile` means "this code only reads it, but it changes": a status or timer
register, or a calibration value that a tool may change while the ECU runs.

**`restrict`** lets the compiler assume that no other pointer reaches the same data if it is
modified (6.7.3.1), so it can keep values in registers and vectorise. That is the difference
between `memcpy` (restrict, no overlap) and `memmove`. A false promise is undefined behaviour, and
no diagnostic is required. C++ has no `restrict`.

#### 2. In the Reference Package
Data headers are generated: each unit's `<unit>_dat.h` declares its variables with
plain `extern` lines and its constant parameters with `extern const` lines (see
[Calibration and measurement data code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/06_calibration_and_measurement_data_code.md)).
The `const` there is what sends parameters to read-only sections that the linker file places
together. Whether those declarations are also volatile is not recorded in these notes (to verify).

For shared data the package does not rely on `volatile`: module state is protected by exclusive
areas, as shown for NvM in
[BSW scheduler headers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/12_bsw_scheduler_headers.md).

#### 3. Worked Example
An interrupt counts pulses in a 32-bit variable; the main loop reads and clears it.

```c
static volatile uint32_t pulses;      /* written by the ISR, one word */

void Pulse_Isr(void) { pulses++; }

uint32_t Pulse_TakeCount(void)
{
    uint32_t taken;
    irq_disable();            /* read and clear must not be split */
    taken = pulses;
    pulses = 0u;
    irq_enable();
    return taken;
}
```

- Without `volatile`, a loop `while (pulses == 0u) {}` may read once and spin forever.
- Without the lock, a pulse that arrives between the read and the clear is lost. `volatile` would not
  show any error; the count would just be wrong now and then.
- `irq_disable` stands for the platform's function. It must also be a compiler barrier, as the CMSIS
  intrinsics and OS services are. If the caller may already have interrupts locked, save and restore the old state instead.

#### 4. Elsewhere

| Need | Bare-metal C | AUTOSAR Classic | Linux kernel | C11 / C++11 |
|---|---|---|---|---|
| Register access | `volatile` pointer (CMSIS `__IO`) | the same, inside MCAL | `readl()`, `writel()` | `volatile` |
| Flag from interrupt | `volatile` + lock | exclusive area | `READ_ONCE()`, atomics | `sig_atomic_t`, atomics |
| Shared between cores | barrier + lock | spinlock, IOC | spinlock, RCU | `_Atomic`, `std::atomic` |

In Java and C#, `volatile` *does* order other accesses. The same word means less in C.

**Related**
- [10 Storage classes and linkage](10_storage_classes_and_linkage.md) · [25 Double and void pointers](25_double_and_void_pointers.md) · [36 Thread synchronisation](36_thread_synchronization.md)
- [Memory mapping](../../../19_AUTOSAR/05_BSW-General/01_learning/04_memory_mapping.md): how constants reach their section

### Summary Section
(I write this part myself, from memory, after practising.)
