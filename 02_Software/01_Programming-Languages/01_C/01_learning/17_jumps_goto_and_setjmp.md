---
id: c-n-17-jumps-goto-and-setjmp
title: "Jumps: goto, setjmp and small statements"
kind: concept
packages: [NeoBswLib]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.5.17, 6.8.3, 6.8.6, 7.13", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "MISRA C:2012", section: "Rules 12.3, 15.1, 15.2, 15.3, 15.5, 21.4" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler] }
status: reviewed
---

# Cornell Notes

## Topic: Jumps: goto, setjmp and small statements

### Cue Column
- Which two uses of `goto` do many experienced C programmers accept, and why?
- What may a `goto` not do?
- How does a cleanup chain with `goto` release exactly what was acquired?
- What does `setjmp` save, and what does it not restore?
- Which local variables have a defined value after `longjmp`?
- When does a lonely `;` help, and when is it a bug?
- How does the comma operator differ from the comma between arguments?

### Notes Section

#### 1. Essence

| Jump | Reach | Use |
|---|---|---|
| `break`, `continue` | The innermost loop (`break` also `switch`) | Normal loop control |
| `return` | Out of the function | Result found, argument wrong |
| `goto label` | Anywhere in the *same* function | Cleanup, leaving nested loops |
| `longjmp` | Back into a function that is still active | Error exit through many calls |

**`goto`.** It continues at a label in the same function, before or after the `goto`. A label has its own name space
and belongs to a statement; before C23, a label directly before a declaration or the closing brace needs an empty
statement (`done: ;`). A `goto` must not jump into the scope of a variable-length array (6.8.6.1). It *may* jump over
an ordinary initialisation, and then the variable has no defined value.

Its bad name comes from code where jumps replace loops and functions, so that no block can be read alone. Two uses
remain:

*1. One cleanup chain.* C has no destructors. When an initialisation fails half-way, the steps already done must be
undone in reverse order:

```c
int driver_init(void)
{
    if (!clock_open()) { goto fail; }
    if (!pins_open())  { goto close_clock; }
    if (!dma_open())   { goto close_pins; }
    return 0;

close_pins:
    pins_close();
close_clock:
    clock_close();
fail:
    return -1;
}
```

![Clock and pins are opened, the DMA fails. goto jumps to the label that undoes the finished steps in reverse order.](assets/17_jumps_goto_and_setjmp-cleanup.svg)
*The DMA fails, so only pins and clock are closed, in reverse order. The labels stand in the order of the cleanup.*

Each new step adds one `if` and one label. Without `goto` you nest the calls deeper and deeper or repeat the
cleanup in every branch. All jumps go *forward*, and the labels say what they do.

*2. Leaving nested loops.* `break` ends only the innermost loop. A `goto found;` is clearer than a flag that every
loop must test. Moving the loops into a function and using `return` is often better still.

**`setjmp` and `longjmp`** (`<setjmp.h>`) jump between functions. `setjmp(env)` stores the calling environment, in
practice stack pointer, program counter and the registers that a function must preserve, and returns 0. A later
`longjmp(env, n)` makes the same `setjmp` return a second time, with the value `n` (1 if `n` is 0).

```mermaid
sequenceDiagram
    participant A as try_parse
    participant B as parse
    participant C as parse, nested
    A->>A: setjmp(env) returns 0
    A->>B: call
    B->>C: call
    C-->>A: longjmp(env, 1)
    Note over B,C: no return, no cleanup in these functions
    A->>A: setjmp(env) returns 1
```
*The functions in between are dropped. Whatever they had open stays open.*

The rules are strict:

- The function that called `setjmp` must still be active. If it has returned, its stack frame is gone and the
  behaviour is undefined.
- **Local variables** of that function that are not `volatile` and were changed after `setjmp` have indeterminate
  values (7.13.2.1): they may have lived in a register that was restored. Make them `volatile`.
- Call `setjmp` only as a whole condition or its comparison with a constant, as in `if (setjmp(env) == 0)`. Storing its
  result (`x = setjmp(env)`) is not allowed (7.13.1.1).
- Nothing is released: memory, files, mutexes and interrupt locks of the skipped functions stay as they were.

The saved environment is *not* destroyed by the jump; it can be used again as long as the function is active.

**The null statement.** A single `;` does nothing. It serves as the body of a loop that does all its work in the
header: `while ((*dst++ = *src++) != 0) { }`. Prefer empty braces or a `;` on its own line, because the same character
is a classic bug: `if (error);` ends the `if`, and the next block always runs. GCC warns with `-Wempty-body` (in
`-Wextra`).

**The comma operator.** `a, b` evaluates `a`, drops its value, then evaluates `b` and yields it. There is a sequence
point between them (6.5.17). It has the lowest precedence, so `x = 1, 2;` stores 1. Its normal place is a `for`
header: `for (i = 0, j = n; i < j; i++, j--)`. The commas between function arguments or in declarations are only
separators: the order in which arguments are evaluated is unspecified.

#### 2. In the Reference Package
The notes in this repository record no use of `goto` or `setjmp` there. What they do show is the opposite of a
`longjmp` recovery: after a CPU exception, control does not go back to a safe point in the program.
`neo_TrapLog_Handler` saves the state and the core is reset, so every module starts again from a known state ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)).

#### 3. Worked Example
[error_paths.c](../02_example/17_jumps_goto_and_setjmp/error_paths.c) runs the cleanup chain with a planted failure in
each step:

| Failing step | Output |
|---|---|
| none | open clock, open pins, open dma |
| 1 | nothing opened, nothing closed |
| 2 | open clock, close clock |
| 3 | open clock, open pins, close pins, close clock |

Its second part is a recursive parser that uses `longjmp` for a missing bracket.

**The lost variable.** This short test needs only a function `fail()` that calls `longjmp(env, 1)`:

```c
int a = 0;
volatile int b = 0;
if (setjmp(env) == 0) { a = 7; b = 7; fail(); }
printf("a=%d b=%d\n", a, b);
```

With GCC 13.1 the program prints `a=7 b=7` at `-O0` and `a=0 b=7` at `-O2`. The optimiser knew that `a` was 0 at the
`setjmp` and used that value. Only `b` can be trusted.

#### 4. Elsewhere

| Language or system | Cleanup and far exit |
|---|---|
| C++ | Destructors (RAII) and exceptions; a `longjmp` that skips destructors is undefined |
| Rust, Go | `Drop`; `defer`, with errors as return values |
| GCC and Clang | `__attribute__((cleanup(f)))` on a variable, an extension |
| Linux kernel | `goto err_…` chains everywhere, and newer helpers built on `cleanup` |
| POSIX | `sigsetjmp`, `siglongjmp` also handle the signal mask |

MISRA C:2012: `goto` should not be used (Rule 15.1, advisory). If it is, it jumps forward (15.2) to a label in the
same or an enclosing block (15.3). A function should have one exit at its end (15.5, advisory), `<setjmp.h>` is banned
(21.4, required), and the comma operator should not be used (12.3, advisory).

**Related**
- [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md): why the frame must still exist · [13 VLA and flexible arrays](13_vla_flexible_arrays_and_complex.md) · [34 Signals](34_signals.md)
- [08 Coding rules](08_c99_subset_and_coding_rules.md): advisory, required, deviation

### Summary Section
(I write this part myself, from memory, after practising.)
