---
id: rust-n-09-registers-pac-and-hal
title: "Registers, PAC and HAL"
kind: concept
packages: [generated_intermediates]
sources:
  ref:
    - { title: "The Embedded Rust Book", section: "Memory Mapped Registers; Peripherals; Static Guarantees; Portability; HAL Design Patterns", url: "https://docs.rust-embedded.org/book/" }
    - { title: "Rust standard library", section: "Function core::ptr::read_volatile", url: "https://doc.rust-lang.org/core/ptr/fn.read_volatile.html" }
    - { title: "Crate svd2rust 0.37", section: "Peripheral API; read / modify / write API; Interrupt API", url: "https://docs.rs/svd2rust/" }
    - { title: "Crate embedded-hal 1.0", section: "Design goals; Companion crates; Platform agnostic drivers", url: "https://docs.rs/embedded-hal/" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/prj_linker_cmd.lcf" }
status: reviewed
---

# Cornell Notes

## Topic: Registers, PAC and HAL

### Cue Column
- What does a volatile access guarantee, and what does it not?
- Which layers lie between a register and a driver?
- Where does the code of a PAC come from?
- Why does `Peripherals::take()` return an `Option`?
- What is the danger of `modify`?
- How can the compiler refuse to write to an input pin?
- Why does a sensor driver depend on `embedded-hal` and not on a chip?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    A["Application"] --> D["Driver crate<br/>sensor, display"]
    D --> T["embedded-hal<br/>traits only"]
    H["HAL of the chip<br/>pins, UART, SPI with states"] -.->|"implements"| T
    A --> H
    H --> P["PAC<br/>one type per register, generated"]
    P --> R["Registers"]
```
*The driver knows only the traits. Which chip is below is decided by the application.*

**Volatile.** A register can change by itself, and reading it can have an effect. So the compiler must not drop, repeat or reorder such accesses among each other:

```rust
fn wait_until_sent(status: *const u32) {
    // SAFETY: the caller passes the address of the status register.
    while unsafe { status.read_volatile() } & 0x20 == 0 {}
}
```

In C `volatile` belongs to the variable, in Rust to the single access. Volatile is no synchronisation: it gives no order against normal memory accesses and does not make read–change–write indivisible.

**PAC, the peripheral access crate.** Chip makers describe their registers in an SVD file. The tool `svd2rust` turns it into Rust: a type for each register and a function for each field.

```rust
let dp = pac::Peripherals::take().unwrap();
dp.TIM2.cr1().modify(|_, w| w.cen().set_bit());
let running = dp.TIM2.cr1().read().cen().bit_is_set();
```

*(Needs a PAC; not compiled here.)*

| Access | Does |
|---|---|
| `read()` | One volatile read; then look at fields |
| `write(\|w\| …)` | One write; fields you do not name get their *reset value* |
| `modify(\|r, w\| …)` | Read, change, write; other fields stay |

`w.bits(…)` is often `unsafe`, because the SVD file does not say which values are allowed.

> [!WARNING]
> `modify` is several instructions. If an interrupt changes the same register in between, its change is lost. Use set/clear registers, bit-banding, or a critical section ([note 10](10_interrupts_and_shared_state.md)).

**One owner per peripheral.** `Peripherals::take()` gives the set away once; the second call returns `None`. From then on the normal rules of ownership apply: who has `TIM2` can use it, nobody else. `steal()` goes around this and is `unsafe`.

**Types as states (typestate).** The HAL puts the configuration into the type:

```rust
struct Input;
struct Output;
struct Pin<Mode> { number: u8, _mode: core::marker::PhantomData<Mode> }

impl Pin<Input> {
    fn into_output(self) -> Pin<Output> { // uses up the input pin
        Pin { number: self.number, _mode: core::marker::PhantomData }
    }
}
impl Pin<Output> {
    fn set_high(&mut self) { /* write the register */ }
}
```

`set_high` on an input is no run-time error, it does not compile (E0599). The state exists only in the types and costs nothing. It fits a configuration that is fixed after the start. If the mode changes while running, use an `enum`.

![A pin of type Input has no set_high; into_output uses it up, sets the mode bits to 01 and returns a pin of type Output, whose set_high sets the output bit](assets/09_registers_pac_and_hal-pin-states.svg)
*Type and register change together. The old pin is used up, so nobody can go on with the old state.*

**`embedded-hal`** defines only traits: `digital::OutputPin`, `spi::SpiDevice`, `i2c::I2c`, `pwm::SetDutyCycle`, `delay::DelayNs`. Each has its own error type, because an SPI pin expander can fail where a register cannot. For `async` there is `embedded-hal-async` with the same structure, for serial data `embedded-io`. So one driver works on every chip whose HAL
implements the traits, and on the PC with a fake.

**Where is the border?** A PAC exposes everything and protects little. A HAL is comfortable, but covers only what its authors needed. Both can be mixed: take the PAC for the one special timer mode.

#### 2. In the Reference Package
The register addresses are generated there too, in another way: the base addresses of peripherals are plain symbols in the linker file, and C code uses them as `extern` objects ([Linker file anatomy](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/07_linker_file_anatomy.md)). The addresses have a common source, but the language has no idea who may use which peripheral. In AUTOSAR this
is a matter of the layers: only the drivers of the MCAL access the peripherals of the microcontroller ([MCAL](../../../19_AUTOSAR/11_MCAL/README.md)). No Rust is recorded there.

#### 3. Worked Example
[registers.rs](../02_example/09_registers_pac_and_hal/registers.rs) builds all layers in one file. Its "peripheral" is ordinary memory, so it runs on the PC:

```text
second take: true
mode 0x00000400, out 0x00000020
blink: out 0x00000000
pin has 0 bytes
fake pin: [true, false]
```

1. *take:* an atomic flag remembers that the peripheral is gone.
2. *Mode:* pin 5 has two bits at position 10. The value 01 there is 0x400. The output bit 5 is 0x20.
3. *Zero bytes:* number and mode of the pin are in the type; what remains is the reference to the registers. In a real HAL even this is usually not stored.
4. *Fake:* `Led` works with the simulated pin and with a list that writes down the calls. That is a test without hardware.
5. With `--cfg e0599` the file calls `set_high` on an input, and the compiler refuses.

#### 4. Elsewhere

| | C | AUTOSAR | C++ |
|---|---|---|---|
| Register description | Header of the chip maker (CMSIS) | Inside the MCAL | The same headers, or templates |
| Common interface | By convention | Standardised functions and channel numbers | Templates, concepts |
| Wrong pin direction | Found while testing | Configuration tool | Possible with types |

**Related**
- [05 Traits](05_traits_and_generics.md) · [07 Unsafe](07_unsafe_and_c_interoperability.md) · [08 Start-up](08_no_std_and_bare_metal_startup.md) · [11 Async drivers](11_embedded_async.md)
- [C: volatile](../../01_C/01_learning/02_volatile_const_and_qualifiers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
