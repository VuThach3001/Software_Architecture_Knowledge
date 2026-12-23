//! Purpose : blink an LED on a Cortex-M4 without an operating system or a library.
//! Checked : built with Zig 0.17.1; register writes seen in QEMU 11.2 (Netduino Plus 2); not run on the board.
//! Board   : STM32F4 Discovery, STM32F407, green LED on PD12
//! Build   : zig build   (result: zig-out/bin/blinky.elf)
//! Test    : zig build test --summary all   (register layouts, on the PC)
//! Expected: both tests pass; on the board the green LED blinks.
const std = @import("std");
const registers = @import("registers.zig");

/// Without an operating system there is nowhere to print: stop with a trap.
pub const panic = std.debug.no_panic;

// Addresses from stm32f407xx.h: RCC 0x40023800, GPIOD 0x40020C00.
const rcc_ahb1enr: *volatile registers.Ahb1enr = @ptrFromInt(0x4002_3830);
const gpiod_moder: *volatile u32 = @ptrFromInt(0x4002_0C00);
const gpiod_bsrr: *volatile registers.Bsrr = @ptrFromInt(0x4002_0C18);

const led = 12;

// Names from link.ld. Only their addresses have a meaning.
extern const _stack_top: anyopaque;
extern const _data_load: anyopaque;
extern var _data_start: anyopaque;
extern var _data_end: anyopaque;
extern var _bss_start: anyopaque;
extern var _bss_end: anyopaque;

const VectorTable = extern struct {
    initial_stack: *const anyopaque,
    reset: *const fn () callconv(.c) noreturn,
    exceptions: [14]*const fn () callconv(.c) noreturn,
};

export const vector_table: VectorTable linksection(".vectors") = .{
    .initial_stack = &_stack_top,
    .reset = &resetHandler,
    .exceptions = @splat(&unexpected),
};

fn unexpected() callconv(.c) noreturn {
    while (true) asm volatile ("bkpt #0");
}

export fn resetHandler() callconv(.c) noreturn {
    const data: [*]u8 = @ptrCast(&_data_start);
    const data_len = @intFromPtr(&_data_end) - @intFromPtr(&_data_start);
    const load: [*]const u8 = @ptrCast(&_data_load);
    @memcpy(data[0..data_len], load[0..data_len]);

    const bss: [*]u8 = @ptrCast(&_bss_start);
    const bss_len = @intFromPtr(&_bss_end) - @intFromPtr(&_bss_start);
    @memset(bss[0..bss_len], 0);

    blink();
}

fn blink() noreturn {
    var clock = rcc_ahb1enr.*; // one read, change the copy, one write
    clock.gpiod = true;
    rcc_ahb1enr.* = clock;
    _ = rcc_ahb1enr.*; // the clock needs a moment before the port may be used

    gpiod_moder.* = registers.withMode(gpiod_moder.*, led, .output);

    while (true) {
        // With the type name this is one write; `.{ … }` alone would write field by field.
        gpiod_bsrr.* = registers.Bsrr{ .set = 1 << led };
        delay();
        gpiod_bsrr.* = registers.Bsrr{ .reset = 1 << led };
        delay();
    }
}

fn delay() void {
    for (0..800_000) |_| asm volatile ("nop");
}
