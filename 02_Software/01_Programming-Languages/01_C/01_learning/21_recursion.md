---
id: c-n-21-recursion
title: Recursion
kind: concept
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.5" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.5.2.2", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Program Instrumentation Options: -fstack-usage", url: "https://gcc.gnu.org/onlinedocs/gcc/Instrumentation-Options.html" }
    - { title: "MISRA C:2012", section: "Rule 17.2" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsMeasmt/neo_OsMeasmt_MultiStackTrace.c" }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_MultiStackTrace/neo_MultiStackTrace_Cfg.h" }
status: draft
---

# Cornell Notes

## Topic: Recursion

### Cue Column
- Which two parts does every correct recursive function have?
- What does each active call keep on the stack?
- How do you estimate the stack that a recursion needs?
- Why is the naive Fibonacci function slow, although its depth is small?
- What is a tail call, and can you rely on the compiler to turn it into a loop?
- How do you change a recursion into a loop, and when do you need your own stack?
- Why do safety rules forbid recursion?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    A["sum(3)"] -->|"calls"| B["sum(2)"] -->|"calls"| C["sum(1)"] -->|"calls"| D["sum(0) = 0<br/>base case"]
    D -.->|"0"| C
    C -.->|"1 + 0 = 1"| B
    B -.->|"2 + 1 = 3"| A
    A -.-> R["3 + 3 = 6"]
```
*Going down, every call waits for the next one. The work is done on the way back. At the deepest point, all four calls
have a frame on the stack.*

**Two parts.** A recursive function calls itself, directly or through another function. It needs a **base case** that
answers without a further call, and a **step** that makes the problem smaller, so that the base case is really
reached:

```c
uint32_t sum(uint32_t n)      /* 0 + 1 + ... + n */
{
    if (n == 0u) { return 0u; }
    return n + sum(n - 1u);
}
```

With a signed parameter, `sum(-1)` would run away from the base case. Check foreign input *before* the first call.

**What a call costs.** Every active call has its own *frame*: return address, saved registers, its local variables and
sometimes its arguments. The code itself exists only once; it is a common mistake to say that the function is copied.
So

$$\text{stack needed} \approx \text{maximum depth} \times \text{frame size}$$

The depth is what counts for memory, the number of calls for time. These two can be very different:

| Function | Calls for n | Depth |
|---|---|---|
| `sum(n)` | n + 1 | n + 1 |
| Naive `fib(n)` | grows about 1.62 times per step | n |
| Binary search in n values | about log₂ n | about log₂ n |
| Walk through a balanced tree of n nodes | about 2n (empty children included) | about log₂ n |
| Walk through a degenerate tree | about 2n | n |

A halving recursion is harmless: 1,000 values need about ten levels. A recursion that goes down by one step per
element is not.

**When recursion fits.** Data that contains itself: trees, nested brackets, a directory with directories, divide and
conquer. The code follows the shape of the data and is short. For a sum, a factorial or a list, a loop is
as short, faster and needs no stack.

**Repeated work.** `fib(n) = fib(n-1) + fib(n-2)` computes the same values again and again. The cure is not less
recursion but memory: store results in a table, or go upwards with the last two values.

**Tail calls.** If the recursive call is the very last action, nothing in the current frame is needed any more, and
the compiler can turn the call into a jump. `return n + sum(n - 1u);` is *not* a tail call, because the addition comes
later. With an accumulator it is: `return sum_acc(n - 1u, acc + n);`. The C standard does not promise this
optimisation. At `-O0` GCC normally does not do it, so a debug build may overflow the stack while the release build
works.

**From recursion to a loop**

1. *Tail recursion:* the parameters become variables, the call becomes the next round.
2. *One recursive call with work afterwards:* find an accumulator or run upwards from the base case.
3. *Several recursive calls (trees):* keep your own stack in an array. Its size is fixed, and a full stack is an error
   that you can handle.

> [!WARNING]
> On a PC a stack overflow usually ends the program at once. On a small controller without an MPU, the stack grows
> silently into other data, and the error shows somewhere else.

#### 2. In the Reference Package
The notes in this repository record no recursive function there. They do show how much care the stack gets:
`neo_OsMeasmt_MultiStackTrace.c` writes known markers to fixed positions of the stack and looks which ones have been
overwritten. This gives the deepest use so far. AUTOSAR OS can also check the stack for an overflow at a context
switch (SWS_OS 7.5). Both are described in [Runtime and stack measurement](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/14_runtime_and_stack_measurement.md).
A measurement only sees the paths that were run, so a recursion with an unknown depth would make its result worth
little.

#### 3. Worked Example
[recursion_cost.c](../02_example/21_recursion/recursion_cost.c) counts calls and depth:

| Function | Result | Calls | Depth |
|---|---|---|---|
| `fib(20)`, recursive | 6765 | 21,891 | 20 |
| `fib_loop(20)` | 6765 | 1 | 1 |
| `find`, the last of 1,000 sorted values | index 999 | 9 | 9 |

**Check by hand.** Let $c_n$ be the number of calls: $c_0 = c_1 = 1$ and $c_n = c_{n-1} + c_{n-2} + 1$. This gives
$c_n = 2F_{n+1} - 1$, and $2 \times 10946 - 1 = 21891$.

**Stack.** `gcc -O0 -fstack-usage` writes a `.su` file with the frame size of each function. For `fib` it reports 80
bytes (GCC 13.1, x86-64 Windows). At depth 20 that is 20 × 80 = 1,600 bytes: nothing on a PC, but more than a whole
task stack of 1 KiB. A function of the kind "one level per element" with 1,000 elements and the same frame would need
80,000 bytes.

**Tail call.** For both versions of `sum`, plain and with accumulator, the assembly at `-O0` contains a recursive
call, with 48 bytes per frame. At `-O2` it contains none. GCC even found the accumulator for the plain version. It is
nice to have, but not something to plan with.

#### 4. Elsewhere

| Language or tool | Recursion |
|---|---|
| Scheme | Tail calls must not use up the stack |
| Python | Limit of 1,000 levels by default, then `RecursionError` |
| C++ | `constexpr` functions and templates recurse at compile time, without a stack on the target |
| Linux kernel | Small fixed stacks (often 16 KiB); deep recursion is avoided |
| Static stack analysis | Needs an upper bound for the depth from the user, or reports an error |

MISRA C:2012 Rule 17.2 forbids recursion, direct and indirect (required): without a bound on the depth, nobody can
prove that the stack is large enough. Indirect recursion, `a` calls `b` calls `a`, is hard to see in a review, but a
call graph shows it as a cycle.

**Related**
- [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md) · [31 Stacks and queues](31_stacks_and_queues.md): your
  own stack · [32 Trees and hash maps](32_trees_hash_maps_and_sliding_window.md)
- [24 Profiling and static analysis](24_profiling_and_static_analysis.md)

### Summary Section
(I write this part myself, from memory, after practising.)
