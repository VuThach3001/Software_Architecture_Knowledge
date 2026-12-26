---
id: zig-n-02-types-errors-and-optionals
title: Types, errors and optionals
kind: concept
packages: [configuration_output]
sources:
  ref:
    - { title: "Zig Language Reference 0.17.1", section: "Integers; Assignment; Casting; Precedence; struct; enum; union; switch; defer; Errors; Optionals; Illegal Behavior", url: "https://ziglang.org/documentation/0.17.1/" }
    - { title: "Zig 0.17.0 Release Notes", section: "Added @backingInt and @fromBackingInt; errdefer Capture Removed", url: "https://ziglang.org/download/0.17.0/release-notes.html" }
    - { title: "Zig standard library 0.17.1", section: "std.fmt.parseInt; std.mem.splitScalar", url: "https://ziglang.org/documentation/0.17.1/std/" }
  spec:
    - { release: R19-11, document: SWS_StandardTypes, section: "8.1.1" }
  code:
    - { package: configuration_output, path: "_neoout", symbols: [Platform_Types.h] }
status: reviewed
---

# Cornell Notes

## Topic: Types, errors and optionals

### Cue Column
- What happens when `u8` 255 plus 1 is calculated with `+`, with `+%` and with `+|`?
- Which conversions happen by themselves, and which need a builtin?
- What is the difference between `?T` and `E!T`?
- What do `try`, `catch` and `orelse` do?
- When does `errdefer` run?
- Why is a `switch` without `else` useful?

### Notes Section

#### 1. Essence
*Written for Zig 0.17.1.* The types say what can go wrong: a value that may be missing and a call that may fail look different from a plain value, and the compiler does not let you
forget either.

**Variables.** `const` cannot be changed, `var` can. Each needs a start value; `undefined` leaves the memory without one. A local name must not hide another name, and an unused result or variable
is a compile error (`_ = x;` says "on purpose").

**Integers** have any width from 0 to 65535 bits: `u1`, `u7`, `i16`, `u32`. `usize` has the size of a pointer.

| Written | 255 + 1 in a `u8` |
|---|---|
| `a + b` | Error: stops in `debug` and `safe`, unchecked in `fast` and `small` |
| `a +% b` | 0, wraps on purpose |
| `a +\| b` | 255, stays at the limit |

Unlike in C, a normal `+` is not allowed to overflow for unsigned numbers either. A checksum or a counter that wraps needs `+%`.

**Conversions.** Zig converts by itself only when every value fits: `u8` to `u16` or to `i16`. Everything else is written down:

| Builtin | Does |
|---|---|
| `@intCast(x)` | Same number in another type; checked, stops if it does not fit |
| `@truncate(x)` | Keeps only the low bits; always allowed |
| `@bitCast(x)` | Same bits, other type of the same size |
| `@backingInt(e)`, `@fromBackingInt(n)` | Enum or packed struct to its integer and back (new in 0.17; before: `@intFromEnum`, `@enumFromInt`) |

These builtins take the target type from the place where the result goes: `const low: u8 = @truncate(word);`. In an expression use `@as(u8, @truncate(word))`.

**Own types**

- `struct`: fields and functions together. The compiler chooses the order of the fields, unless it is an `extern` or a `packed` struct ([note 06](06_bare_metal_and_microzig.md)).
- `enum`: a fixed list of names. `enum(u8)` sets the integer type.
- `union(enum)`: one of several fields plus a tag that says which one. Only the right field can be read inside a `switch`.

A `switch` must cover all values. Leave out `else` for own enums: then a new name leads to a compile error in each `switch` that forgot it.

**Optional or error?**

| | Optional `?T` | Error union `E!T` |
|---|---|---|
| Meaning | A value or `null` | A value or the reason why there is none |
| For | "Not found" is normal | Something failed |
| Default value | `x orelse 0` | `x catch 0` |
| Pass on | `x orelse return null` | `try x` |
| Look inside | `if (x) \|v\| … else …` | `if (x) \|v\| … else \|err\| …` |
| "Cannot happen" | `x.?` | `x catch unreachable` |

The last row stops the program in `debug` and `safe` if you were wrong.

**Errors are names, not objects.** An error set lists them: `error{ MissingValue, OutOfRange }`. An error carries no text and no data. `!T` alone lets the compiler collect the set; written out it is
part of the interface and can be checked by the caller's `switch`. `anyerror` contains every error of the program and says nothing, so avoid it.

`try x` is short for `x catch |err| return err`. In `debug`, an error that leaves `main` is printed with every place that passed it on.

**Clean up where you open**

```zig
fn sample(broken: bool) error{SensorFault}!u16 {
    powerOn();
    defer powerOff();       // on every way out
    errdefer storeFault();  // only when an error is returned
    if (broken) return error.SensorFault;
    return 512;
}
```

![Animation: the function sample collects powerOff and storeFault and runs them at its end, storeFault only after an error](assets/02_types_errors_and_optionals-defer.svg)
*The same function left in two ways: step 4 is the normal return, step 5 the returned error.*

Deferred calls run in reverse order when the block ends: here first `storeFault`, then `powerOff`. Unlike in Go, the end of the *block* counts, not that of the function.

> [!WARNING]
> `catch unreachable` is a promise, not error handling. In `fast` and `small` a broken promise is undefined behaviour without a message.

#### 2. In the Reference Package
C has the same three questions, solved by rules instead of types:

- **Width.** The names `uint8` to `uint64` come from the generated `Platform_Types.h` ([C: fixed-width types](../../01_C/01_learning/01_fixed_width_and_platform_types.md)).
- **Failure.** A function returns `Std_ReturnType` with `E_OK` or `E_NOT_OK`, and details go as numbers to `Det_ReportError`
  ([Development and production errors](../../../19_AUTOSAR/05_BSW-General/01_learning/06_development_and_production_errors.md)). Nothing in C forces the caller to look at the result.
- **Limits.** Helpers with and without saturation are chosen by what the generated code needs ([C: fixed-point arithmetic](../../01_C/01_learning/06_fixed_point_arithmetic.md)); in Zig the operator says it.

#### 3. Worked Example
[sensor.zig](../02_example/02_types_errors_and_optionals/sensor.zig) reads lines such as `speed=85` and prints:

```text
wrap 0, saturate 255
speed=85: speed is 85
temp=-12: temperature is -12
speed: no value
rpm=900: unknown sensor
speed=fast: not a number
speed=99999: does not fit into i16
power on, power off
power on, store fault, power off
samples: 512 and 0
```

1. `sensorByName` returns `?Sensor`: an unknown name is no failure for this function. `parse` turns the `null` into `error.UnknownSensor`.
2. `std.fmt.parseInt` knows two errors. The `switch` translates them into the names of this module.
3. `show` handles all four errors without `else`. A fifth error in `ParseError` would not compile until `show` knows it.
4. In the last sample `errdefer` adds "store fault", before `defer` switches the power off.

#### 4. Elsewhere

| | Zig | C | Rust | Go |
|---|---|---|---|---|
| Missing value | `?T` | `NULL`, special numbers | `Option<T>` | `nil`, second result |
| Failure | `E!T` | return code | `Result<T, E>` | second result `error` |
| Data in the error | no | no | yes | yes |
| Unsigned overflow with `+` | checked by mode | wraps | checked in debug builds | wraps |
| Clean-up | `defer`, `errdefer` | by hand | destructor (`Drop`) | `defer` |

**Related**
- [01 Toolchain](01_toolchain_and_build_system.md) · [03 Pointers and allocators](03_pointers_slices_and_allocators.md)
- [C: jumps and goto](../../01_C/01_learning/17_jumps_goto_and_setjmp.md): the clean-up pattern that `defer` replaces

### Summary Section
(I write this part myself, from memory, after practising.)
