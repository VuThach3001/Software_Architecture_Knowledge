---
id: rust-n-05-traits-and-generics
title: Traits and generics
kind: concept
packages: [NeoCdGen, NeoOs]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Generic Data Types; Defining Shared Behavior with Traits; Using Trait Objects to Abstract over Shared Behavior; Advanced Traits", url: "https://doc.rust-lang.org/book/" }
    - { title: "The Rust Reference", section: "Traits: Dyn compatibility; Implementations; Generic parameters; Associated items; Trait objects; Impl trait; Derive", url: "https://doc.rust-lang.org/reference/" }
  code:
    - { package: NeoCdGen, path: "NeoCdGen/CodeGen_Simulink" }
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c", symbols: [Os_Cbk_Set_SystemTimer] }
status: reviewed
---

# Cornell Notes

## Topic: Traits and generics

### Cue Column
- What does a trait describe, and who implements it?
- What does the compiler make of a generic function?
- When do you need `dyn`, and what does it cost?
- When is an associated type better than a type parameter?
- Why can you not implement a foreign trait for a foreign type?
- What is `const N: usize` in a type good for?
- What does `#[derive(…)]` do?

### Notes Section

#### 1. Essence

A **trait** is a list of functions that a type promises to have. A **generic** function works for every type that keeps the promise.

```rust
trait Sensor {
    fn read(&mut self) -> Option<i32>;

    fn read_or(&mut self, default: i32) -> i32 {
        self.read().unwrap_or(default) // written once for all
    }
}

fn hottest<S: Sensor>(sensors: &mut [S]) -> Option<i32> {
    sensors.iter_mut().filter_map(|s| s.read()).max()
}
```

`S: Sensor` is a *bound*: inside the function only what `Sensor` promises can be used. An error in a generic function is found at its definition, not only when somebody uses it with the wrong type.

**Two ways to call**

| | Static: `fn f<S: Sensor>(s: &mut S)`, `s: &mut impl Sensor` | Dynamic: `fn f(s: &mut dyn Sensor)` |
|---|---|---|
| The function is known | At compile time | At run time, through a table |
| Machine code | One copy per type (*monomorphisation*) | One copy |
| Can be inlined | Yes | Usually not |
| Different types in one list | No | Yes |
| Size of the reference | 1 pointer | 2 pointers: data and table |

*Start with static dispatch. Take `dyn` for mixed lists, for plug-ins, or when many copies cost too much flash.*

![Left: the generic function becomes two machine-code copies, one for Coolant and one for Battery. Right: a dyn reference with a data pointer and a table pointer leads to Battery::read](assets/05_traits_and_generics-static-and-dynamic.svg)
*Left the compiler decides which function is called, right the table decides while the program runs.*

Not every trait works with `dyn`. A method that returns `Self` or has its own type parameters, or a constant in the trait, prevents it (error E0038).

**Associated type or type parameter?**

| | Meaning | Example |
|---|---|---|
| `trait Sensor { type Value; }` | The implementation chooses one type | `Iterator::Item` |
| `trait From<T>` | One type can implement it several times | `From<u8>` and `From<u16>` for `u32` |

**Numbers as parameters.** `struct Mean<const N: usize> { values: [u32; N] }` has its buffer inside. The size is fixed at compile time, different sizes are different types, and no heap is needed. This is the usual
pattern for buffers on a microcontroller.

**Ready-made implementations**

- `#[derive(Debug, Clone, PartialEq, Default)]` writes the code field by field.
- `impl<T: Display> Report for T { }` gives a trait to *all* types with `Display` (*blanket implementation*). The standard library uses this: whoever implements `From` gets `Into` for free.
- Operators are traits: `impl Add for Volt` makes `a + b` work.

**The orphan rule.** You may write `impl Trait for Type` only if the trait or the type is from your own crate (error E0117). Otherwise two libraries could define the same thing differently. The way around is a newtype: `struct Mine(TheirType);`.

**Traits instead of inheritance.** There are no base classes. Shared data goes into a field, shared behaviour into a trait. A trait can require another one: `trait Logger: Display`.

**`impl Trait` as a result** hides the exact type: `fn evens() -> impl Iterator<Item = u32>`. The compiler still knows it, so there is no table and no heap. It is always *one* type; two different closures in an `if` do not work.

**Testing.** A driver that is generic over a trait can be tested on the PC with a fake implementation. The crate `embedded-hal` is built on this idea ([note 09](09_registers_pac_and_hal.md)).

#### 2. In the Reference Package
The same two ideas appear there in the clothes of C:

- *One copy per type:* `CodeGen_Simulink` has several variants of a division function, for different rounding and saturation, and the generator picks one ([C: fixed-point arithmetic](../../01_C/01_learning/06_fixed_point_arithmetic.md)).
- *One interface, implementation elsewhere:* the OS calls functions for each hardware counter, such as `Os_Cbk_Set_SystemTimer`, and the OS shell implements them. The connection is only the name ([C: callbacks](../../01_C/01_learning/26_function_pointers_and_callbacks.md)).

No Rust is recorded there.

#### 3. Worked Example
[sensors.rs](../02_example/05_traits_and_generics/sensors.rs) has two sensors with different value types:

```text
coolant: 85 °C
battery: 13.8 V
broken: no value
static dispatch: Ok(85)
mean of 4: 25
&Coolant like 1 pointer, &dyn Describe like 2: true true
```

1. `Sensor` has a constant and an associated type, so `dyn Sensor` is not possible here.
2. The second trait, `Describe`, returns only text. `impl<S: Sensor> Describe for Line<S>` connects the two: one implementation for all sensors.
3. The list has the type `[&mut dyn Describe; 3]`, so a temperature and a voltage can stand side by side.
4. `Mean<4>` contains its four values; (10 + 20 + 30 + 40) / 4 = 25.

#### 4. Elsewhere

| Need | C | C++ | Go |
|---|---|---|---|
| Interface | `struct` of function pointers | Abstract class; concepts (C++20) | Interface, fulfilled without naming it |
| Generic code | Macros, `void *` | Templates | Type parameters |
| Error in generic code | At use, or never | At use; with concepts earlier | At the definition |

**Related**
- [04 From and Display](04_errors_option_result_and_panic.md) · [06 Iterator, Fn traits](06_collections_iterators_and_closures.md) · [09 embedded-hal](09_registers_pac_and_hal.md) · [10 Send and Sync](10_interrupts_and_shared_state.md)

### Summary Section
(I write this part myself, from memory, after practising.)
