---
id: c-n-12-typedef-and-initializers
title: typedef and initialisers
kind: concept
packages: [logs, configuration_output]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.5.2.5, 6.7, 6.7.8, 6.7.9", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Designated Initializers", url: "https://gcc.gnu.org/onlinedocs/gcc/Designated-Inits.html" }
    - { title: "MISRA C:2012", section: "Rules 9.1 to 9.5, Directive 4.6" }
  code:
    - { package: logs, path: "build.log" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: typedef and initialisers

### Cue Column
- Does `typedef` create a new type? What does the compiler still not check?
- What does `const BytePtr p` mean if `BytePtr` is a pointer typedef?
- How do you read and write a typedef for a function pointer?
- Which value do members get that an initialiser does not name?
- Why are designated initialisers safer for tables than plain lists?
- What is a compound literal, and how long does it live?

### Notes Section

#### 1. Essence

| Tool | What it gives you | What it does not give you |
|---|---|---|
| `typedef` | A second name for a type | A new type, or a check of units |
| `= { 1, 2 }` | Values by position | Protection when the order changes |
| `= { .max = 80 }` (C99) | Values by name, any order | A warning for forgotten members |
| `(Limits){ .max = 80 }` (C99) | An unnamed object in an expression | A longer life than its block |

**`typedef` names a type.** Write a normal declaration, put `typedef` in front, and the variable name becomes the type name:

```c
typedef uint16_t Speed;                 /* Speed is uint16_t            */
typedef int (*Handler)(uint8_t event);  /* pointer to a function        */
typedef struct { int16_t x, y; } Point; /* a name for an unnamed struct */
```

It is only an *alias* (6.7.8). With `typedef uint32_t Millimetre;` and `typedef uint32_t Second;` you can assign one
to the other, and no compiler complains. If the difference matters, wrap the number in a struct: two structs are different types.

**Typedef or macro?** A `#define` replaces text, a typedef is part of the language and follows scope. The difference shows with pointers:

```c
#define BYTE_PTR uint8_t *
typedef uint8_t *BytePtr;

BYTE_PTR a, b;       /* b is a plain uint8_t!                        */
BytePtr  c, d;       /* both are pointers                            */
const BytePtr p = c; /* p is const, *p is NOT: same as uint8_t *const */
```

The last line is the usual surprise. `const` applies to the whole alias, not to what the pointer points to. So many teams do not hide `*`
in a typedef, except for function pointers, where the name makes the code readable.

**When is a typedef worth it?** For fixed-width and platform types, function pointers, and opaque handles
(`typedef struct Motor Motor;` with the members only in the `.c` file). For plain structs it is a matter of style: the Linux kernel writes
`struct x`, embedded projects mostly use typedefs. Stay with one style. C11 allows the same typedef twice in one scope (6.7); C99 does not.

![When two struct members swap places, a positional initialiser gives wrong values, designated initialisers stay right.](assets/12_typedef_and_initializers-by-name.svg)
*Someone swaps two members of the struct. The list by position is now wrong without an error, the list by name stays right.*

**What an initialiser guarantees.** All members that the initialiser leaves out are set like static objects: zero, 0.0 or `NULL`
(6.7.9). `Config c = { 0 };` therefore clears every member. Padding bytes between members are not guaranteed, so do not compare structures with `memcmp`.
A local variable *without* an initialiser has an indeterminate value.

**Designated initialisers** name the target:

```c
int limits[5]  = { [0] = 10, [4] = 50 };       /* 10 0 0 0 50              */
int follow[]   = { [3] = 7, 8 };               /* 5 elements: 0 0 0 7 8    */
Point origin   = { .y = 3 };                   /* x is 0                   */
```

- The order is free, and a value without a name continues after the last designator. An array without a size becomes as long as its highest index
  plus one.
- When somebody inserts a member in the structure, the positions shift but the names stay right.
- The same target twice: the last one wins. GCC reports it with `-Woverride-init` (in `-Wextra`).
- A forgotten member is silently zero. GCC warns with `-Wextra` for `{ 1, 2 }`, but *not* for a designated list. So make zero a safe value, or
  check the table in a test.

Initialisers of static objects must be constants. `static int m = n;` is an error, even if `n` is a `const` variable (some compilers accept that as an extension).

**Compound literals.** `(Type){ … }` creates an object without a name (6.5.2.5). It is useful for arguments and for setting a whole structure:

```c
Motor_Setup(&(MotorConfig){ .pwm_hz = 20000u, .poles = 4u });
state = (State){ 0 };                          /* reset all members        */
```

Inside a function the object lives until the enclosing block ends. Do not store its address for later.

**In embedded code** the combination of `static const`, an `enum` as index and designated initialisers gives configuration tables that
stay in flash and can be read like a data sheet.

#### 2. In the Reference Package
- Typedefs come from shared generated headers, and some exist twice. "A typedef declared twice with the same type" is a typical
  compiler warning of a large build. The code is compiled as C99, where this is not allowed; in C11 it would be legal
  ([Build logs and failure triage](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)).
- The diagnostic "not enough initialisers" is set to warning level
  ([Compiler flags explained](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/02_compiler_flags_explained.md)).
- Configuration ends in generated constant tables, and code uses symbolic names such as `NvMConf_NvMBlockDescriptor_<name>`
  as index, never the number
  ([Generated configuration code](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/08_generated_configuration_code_and_reports.md)).
  Whether the generated tables use designated initialisers is not recorded in these notes (to verify).

#### 3. Worked Example
**A command table that cannot get out of step.** From
[command_table.c](../02_example/12_typedef_and_initializers/command_table.c):

```c
typedef enum { CMD_STOP, CMD_START, CMD_RESET, CMD_COUNT } Command;
typedef int (*CommandHandler)(void);
typedef struct { const char *name; CommandHandler run; } CommandRow;

static const CommandRow table[CMD_COUNT] = {
    [CMD_START] = { .name = "START", .run = Motor_Start },
    [CMD_STOP]  = { .name = "STOP",  .run = Motor_Stop },
    [CMD_RESET] = { .name = "RESET" },
};
```

1. The rows are not in the order of the `enum`, and `table[CMD_STOP]` is still right.
2. `CMD_RESET` has no handler, so `.run` is `NULL`. The program tests this before the call and prints "RESET -> not implemented".
3. Somebody adds `CMD_TEST` before `CMD_COUNT`: the table grows, and the new row is all zero. Then `.name` is `NULL` as well, so a check of the
   complete table at start-up is a good idea.
4. The program also passes `&(Limits){ .max = 80, .step = 1 }`; the function prints `min 0, max 80, step 1`.

#### 4. Elsewhere

| Language | Alias | Real new type | Initialise by name |
|---|---|---|---|
| C++ | `using Speed = uint16_t;` | `enum class`, class | C++20, only in member order; no `[i] =` for arrays |
| Rust | `type Speed = u16;` | `struct Speed(u16);` | Always; every field is needed, or `..default` |
| Go | `type Speed = uint16` | `type Speed uint16` | `Limits{Max: 80}` |
| Python | `Speed = int` | `NewType` (checked by tools) | Keyword arguments |

MISRA C:2012: typedefs that show size and sign instead of basic types (Directive 4.6, advisory), no read before a value is set (9.1),
braces for nested aggregates (9.2), arrays not partially initialised, with exceptions (9.3), no element initialised twice (9.4),
explicit size with designators (9.5).

**Related**
- [01 Fixed-width and platform types](01_fixed_width_and_platform_types.md) · [04 Macro layers and compiler abstraction](04_macro_layers_and_compiler_abstraction.md) · [26 Function pointers and callbacks](26_function_pointers_and_callbacks.md) · [30 Abstract data types and linked lists](30_abstract_data_types_and_linked_lists.md)

### Summary Section
(I write this part myself, from memory, after practising.)
