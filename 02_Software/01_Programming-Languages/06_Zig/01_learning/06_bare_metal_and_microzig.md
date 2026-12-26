---
id: zig-n-06-bare-metal-and-microzig
title: Bare metal and MicroZig
kind: concept
packages: [NeoBswLib, NeoConf]
sources:
  ref:
    - { title: "Zig Language Reference 0.17.1", section: "packed struct; volatile; Assembly; Atomics; Entry Point; Panic Handler; Targets", url: "https://ziglang.org/documentation/0.17.1/" }
    - { title: "Zig repository, tag 0.17.1", section: "lib/std/start.zig; lib/std/debug/no_panic.zig", url: "https://codeberg.org/ziglang/zig/src/tag/0.17.1/lib/std/start.zig" }
    - { title: "MicroZig documentation", section: "Getting Started", url: "https://microzig.tech/docs/getting-started/" }
    - { title: "MicroZig repository", section: "README; ARCHITECTURE.md; core/src/mmio.zig", url: "https://github.com/ZigEmbeddedGroup/microzig" }
    - { title: "STMicroelectronics cmsis-device-f4", section: "stm32f407xx.h", url: "https://github.com/STMicroelectronics/cmsis-device-f4" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_Main/neo_Main_Cfg_<Device>.c", symbols: [neo_Main_JumpTable_cau32] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_MemLay/neo_MemLay_RamInit.h" }
status: reviewed
---

# Cornell Notes

## Topic: Bare metal and MicroZig

### Cue Column
- What does the target `freestanding` leave to you?
- What must happen between reset and the first line of the application?
- How does a `packed struct` describe a register?
- Why must a register be written as a whole and not field by field?
- What does MicroZig generate, and from what?
- When is plain C still the better choice for a product?

### Notes Section

#### 1. Essence
*Written for Zig 0.17.1 and MicroZig 0.17.46.* The normal Zig compiler can build for a microcontroller: the target system is `freestanding`. There is no runtime to port, because the language has none.
But nobody calls `main` for you.

```mermaid
flowchart LR
    R["Reset"] --> V["Vector table<br/>stack address, first function"]
    V --> D["Copy .data<br/>flash to RAM"]
    D --> B["Set .bss to 0"]
    B --> A["Application<br/>never returns"]
    classDef hw fill:#ffd6d6,stroke:#b85450
    classDef boot fill:#fff3b0,stroke:#a89120
    classDef app fill:#cfe8ff,stroke:#4a7ebb
    class R,V hw
    class D,B boot
    class A app
```
*From reset to the application on a Cortex-M. The processor does the red steps, your code the others.*

| You provide | In Zig |
|---|---|
| Vector table at a fixed address | `export const` with `linksection(".vectors")` |
| Memory layout | A linker script, the same as for C |
| Start-up code | A function with `callconv(.c) noreturn` |
| Reaction to a failed safety check | A `panic` declaration in the root file |
| Memory for allocators | A `FixedBufferAllocator` with your own array ([note 03](03_pointers_slices_and_allocators.md)) |

The parts of the standard library that need no system still work: `std.mem`, `std.math`, formatting into a buffer, containers with a given allocator.

**Registers.** Two ideas from the language fit well:

- A `packed struct(u32)` is a number with named groups of bits. The first field has the lowest bits, and the compiler checks that the widths add up to 32. The order of the bits is defined, unlike in C bit-fields.
- `*volatile T` says that each read and write has an effect: all accesses happen, in this order.

```zig
const Bsrr = packed struct(u32) { set: u16 = 0, reset: u16 = 0 };
const gpiod_bsrr: *volatile Bsrr = @ptrFromInt(0x4002_0C18);

gpiod_bsrr.* = Bsrr{ .set = 1 << 12 }; // one write of 32 bits
```

![Animation: the short literal causes two reads and two writes of the register, the literal with the type name a single write](assets/06_bare_metal_and_microzig-register_write.svg)
*Bus accesses of both forms, seen in the emulator QEMU. The LED turns on both ways, but the first form is four accesses, not one.*

> [!WARNING]
> Do not write `gpiod_bsrr.set = …`. An assignment to one field is a read, a change and a write, and not atomic. The short form `gpiod_bsrr.* = .{ .set = … }` is no better: in the machine code of 0.17.1 it became one read and
> one write *for each field*. Name the type, as above, or build the value in a `const` first. To change a register, read it once into a variable, change the variable, and write it back once. An interrupt that changes the
> same register in between still needs a critical section.

`volatile` is only for registers. Data shared with an interrupt or another core needs `@atomicLoad`, `@atomicStore`, `@atomicRmw` or a critical section.

**Assembly.** `asm volatile ("nop")` inserts an instruction. Inputs, outputs and changed registers are listed as in GCC, with a Zig syntax of its own. The rules for inputs and outputs are still marked as unstable.

**Panic.** In `debug` and `safe`, a failed check calls the panic handler. On a chip without an output, the smallest answer is a trap: `pub const panic = std.debug.no_panic;`. In a product you would switch the outputs to a
safe state, store the reason and reset. In `small` the checks are gone.

**MicroZig** is a framework on top: a community project in development whose API still changes. It brings

| Part | What it does |
|---|---|
| Ports | Definitions of chips and boards, for example RP2040, RP2350, STM32, nRF5x, ESP32 |
| `regz` | Generates typed registers from the description files of the vendor (SVD, ATDF) |
| Start-up code and linker script | Generated for the chip |
| HAL | Pins, UART, SPI, I2C, timers, depending on the port |
| Drivers | Displays, sensors and others, independent of the chip |

Its register type has `read`, `write` and `modify`; `modify` does the read-change-write from the warning above in one call. The main part of a program for the
Raspberry Pi Pico, which flashes twice and then pauses (not compiled, not run):

```zig
const pin_config: microzig.hal.pins.GlobalConfiguration = .{
    .GPIO25 = .{ .name = "led", .direction = .out },
};

pub fn main() !void {
    const pins = pin_config.apply();
    while (true) {
        for ([_]u32{ 100, 100, 100, 700 }) |pause_ms| {
            pins.led.toggle();
            microzig.hal.time.sleep_ms(pause_ms);
        }
    }
}
```

The root file also needs three fixed declarations: `panic`, `std_options` and a `comptime` block that calls `microzig.export_startup()`.
`pins` has a field `led` because the configuration is evaluated at compile time ([note 04](04_comptime.md)): a wrong name does not compile. MicroZig and Zig must fit together; its README names the Zig version.

**For a product?** Zig without a 1.0 release means: no stable language, no long-term support, and no qualified compiler that these notes know of (to verify). It is a good choice for learning, prototypes and PC tools.

#### 2. In the Reference Package
The same steps exist there, for several cores and with more conditions:

- Each core starts through a jump table, `neo_Main_JumpTable_cau32`, and there is no `main` ([Reset vector to boot control](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/01_reset_vector_to_boot_control.md)).
- Several RAM areas take the place of one `.data` and one `.bss`; which of them are initialised depends on the kind of reset ([RAM initialisation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)).
- The linker file declares many named memory regions instead of two ([Linker file anatomy](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/07_linker_file_anatomy.md)).

#### 3. Worked Example
[blinky](../02_example/06_bare_metal_and_microzig/src/main.zig) blinks the green LED of an STM32F4 Discovery board (pin PD12) without any library. It was built and run in the emulator QEMU, which showed the register writes, but not on the board.

| File | Content |
|---|---|
| `link.ld` | 1 MiB flash, 112 KiB RAM, names for the start and end of `.data` and `.bss` |
| `src/main.zig` | Vector table, start-up code, endless loop |
| `src/registers.zig` | Register layouts and `withMode`, with tests |
| `build.zig` | Target `thumb-freestanding-eabi` with Cortex-M4, mode `small`; tests for the PC |

1. The first two words of the vector table are the stack address and `resetHandler`. The other 14 entries point to `unexpected`, which stops in the debugger.
2. `resetHandler` copies `.data` and clears `.bss` before anything uses a global variable.
3. The clock of port D is bit 3 of the register at `0x4002_3830`. Without it, writes to the port have no effect.
4. `withMode` calculates the new mode register. It is a pure function, so `zig build test` checks it on the PC: pin 12 as output gives `0x0100_0000`.

#### 4. Elsewhere

| | Zig | C | Rust |
|---|---|---|---|
| Register layout | `packed struct`, defined order | masks; bit-field order depends on the compiler | generated crates |
| Framework | MicroZig | HAL of the vendor, Zephyr | `embedded-hal`, Embassy, RTIC |
| Start-up code | own or MicroZig | from the vendor | `cortex-m-rt` |
| Use in products | rare | standard | growing |

**Related**
- [05 C and cross-compiling](05_c_interoperability_and_cross_compiling.md)
- [C: volatile](../../01_C/01_learning/02_volatile_const_and_qualifiers.md) · [C: packing data and bit-fields](../../01_C/01_learning/15_packing_data_and_bit_fields.md)

### Summary Section
(I write this part myself, from memory, after practising.)
