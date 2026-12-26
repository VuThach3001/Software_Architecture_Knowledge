---
id: c-n-26-function-pointers-and-callbacks
title: Function pointers and callbacks
kind: concept
packages: [NeoOs, NeoBswLib, NeoDSMBas, Mem, configuration_output]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.3.2.1, 6.3.2.3, 6.5.2.2, 6.7.6.3", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "MISRA C:2012", section: "Rules 11.1, 17.2" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c", symbols: [Os_Cbk_Set_SystemTimer, Os_Cbk_Now_SystemTimer] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset", symbols: [neo_Reset_Callback_Cfg] }
    - { package: NeoDSMBas, path: "NeoDSMBas/Det", symbols: [Det_ReportError] }
    - { package: configuration_output, path: "_neoout/Fls_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Function pointers and callbacks

### Cue Column
- How do you read `int (*f)(int)` and `int *f(int)`?
- Why do `f(5)` and `(*f)(5)` both work when `f` is a function pointer?
- When is a dispatch table better than a `switch`?
- What is the context pointer of a callback good for?
- In which context does a callback run, and what must it not do there?
- What does an indirect call cost the compiler, the analyser and the CPU?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant App as Application
    participant Drv as Driver
    participant HW as Hardware
    App->>Drv: register(on_done, &my_data)
    Note over App,Drv: before the interrupt is enabled
    HW->>Drv: interrupt
    Drv->>App: on_done(status, &my_data)
    Note over App: runs in the driver's context: keep it short
```
*The lower layer calls the upper one without knowing its name. That is the point of a callback, and also its danger.*

**A function pointer holds the address of a function** and its type says how to call it: parameters and return type. The
parentheses decide the meaning:

```c
int *f(int);               /* function that returns int *            */
int (*g)(int);             /* pointer to a function that returns int */
typedef int (*CmdHandler)(uint8_t arg);    /* the readable way       */
CmdHandler h = cmd_reset;  /* the same as &cmd_reset                 */
int r = h(3u);             /* the same as (*h)(3u)                   */
```

A function name turns into a pointer to the function almost everywhere (6.3.2.1), so `&` and `*` are optional. Use a
`typedef`: without it, an array of such pointers or a function that returns one is hard to read.

**The type must match.** You may convert one function pointer type to another and back, but a *call* through a type that is not
compatible with the function is undefined (6.3.2.3). A typical case is a comparison function written with `int *` parameters and
cast to fit `qsort`. Write it with `const void *` parameters and convert inside.

![The table stores function addresses. The same line in the loop runs a different function for each row.](assets/26_function_pointers_and_callbacks-dispatch-table.svg)
*The table holds addresses, the loop calls them. A new step needs a new row and no new code in the loop.*

**Three patterns**

| Pattern | Who chooses the function | Example |
|---|---|---|
| Strategy | The caller, per call | Comparison function for `qsort` |
| Dispatch table | An index or id at run time | Command or service handler, state machine |
| Callback | The upper layer, once | "Transmission finished", timer expired |

**Dispatch table.** A `const` array maps an id to a handler. A new command is one more line of data; the search loop does not change. Make
the array `const`: it then stays in flash, and a stray write cannot redirect a call. Always handle the unknown id. If the ids are used as
the array index, check the range first. A `switch` remains better for few cases, or when the cases share local variables; the compiler can also
check a `switch` over an `enum` for missing cases.

**Callback with context.** A callback needs to know *for whom* it runs. Pass a `void *ctx` at registration and hand it back
unchanged. One function can then serve several objects, without global variables. The object behind `ctx` must live as long as the
registration, so the address of a local variable is usually wrong.

**Common mistakes**
- Calling a null or uninitialised pointer. Define whether "no listener" is allowed, and check it in *one* place.
- Long work, waiting or blocking calls inside a callback. It may run in an interrupt: set a flag or activate a task.
- Changing the pointer while an interrupt can use it. Register first, then enable the interrupt.
- A callback that calls the driver again. Unless the driver's description allows it, this meets half-updated state.

**What it costs.** The CPU loads the address and branches, only a few cycles more than a direct call. The larger loss is knowledge: the
compiler can seldom inline the call, and tools for stack depth, run time and recursion cannot see the target unless you tell them the
candidates.

**By pointer or by name?** If the target is known when the program is built, no pointer is needed. The driver *declares* a function
with a fixed name, the application defines it, and the linker connects the two. That is cheaper and easy to analyse, but
allows only one receiver.

#### 2. In the Reference Package
Both forms occur:

- **By name.** The OS calls four functions per hardware counter, such as `Os_Cbk_Set_SystemTimer` and `Os_Cbk_Now_SystemTimer`; the OS shell
  implements them. The counter's name is part of the function name
  ([Target port layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).
- **By configuration.** The exception structure of `neo_Reset` names the trap logger as its log callback
  ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)), and `Det_ReportError`
  calls the configured error hooks
  ([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)).
- **Optional.** The flash driver has two job notification functions, job end and job error; a configuration can use them
  ([Flash driver](../../../19_AUTOSAR/09_Memory-Stack/01_learning/05_flash_driver.md)).
- Prototypes of callbacks for lower modules are in `_Cbk.h` headers
  ([Header suffix roles](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/08_header_suffix_roles.md)).

#### 3. Worked Example
**One callback, two monitors.** From [dispatch.c](../02_example/26_function_pointers_and_callbacks/dispatch.c), which also contains a command table:

```c
typedef void (*AlarmFn)(int value, void *ctx);
typedef struct { int limit; AlarmFn notify; void *ctx; } Monitor;

static void count_alarm(int value, void *ctx)
{
    int *counter = ctx;
    (void)value;
    (*counter)++;
}

const Monitor a = { 25, count_alarm, &alarms_a };
const Monitor b = { 50, count_alarm, &alarms_b };
```

| Level | Monitor a (limit 25) | Monitor b (limit 50) | `alarms_a` | `alarms_b` |
|---|---|---|---|---|
| 30 | calls back | silent | 1 | 0 |
| 60 | calls back | calls back | 2 | 1 |

1. Both monitors use the same function. Only `ctx` decides which counter goes up.
2. A third monitor with `notify = NULL` is legal, because `monitor_check` tests the pointer.
3. *Size of the command table:* an entry has a `uint8_t` id and a pointer. On a 32-bit CPU that is 1 + 3 padding + 4 = 8 bytes, on a
   64-bit CPU 16. Two commands need 16 bytes of flash on the ECU.

#### 4. Elsewhere

| Environment | The same idea |
|---|---|
| C++ | Virtual functions, lambdas, `std::function`, templates (can be inlined) |
| Linux kernel | Tables of operations, such as `struct file_operations` |
| CMSIS | Vector table; weak default handlers replaced by name |
| Python, JavaScript | Functions are values; closures carry the context |

MISRA C:2012 Rule 11.1 forbids conversions between a function pointer and any other type. Rule 17.2 (no recursion) also
covers indirect recursion, and callbacks can hide it.

**Related**
- [25 Double and void pointers](25_double_and_void_pointers.md) · [28 Assert and stdlib](28_assert_and_stdlib.md): `qsort` · [34 Signals](34_signals.md) · [21 Recursion](21_recursion.md)

### Summary Section
(I write this part myself, from memory, after practising.)
