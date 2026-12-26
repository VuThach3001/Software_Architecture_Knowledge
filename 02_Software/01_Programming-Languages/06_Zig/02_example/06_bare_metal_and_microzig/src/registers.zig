//! Register layouts of the STM32F407, as far as this example needs them.
//! Offsets and bit positions: STMicroelectronics, stm32f407xx.h.
const std = @import("std");

/// RCC AHB1 peripheral clock register: only the bit of port D has a name.
pub const Ahb1enr = packed struct(u32) {
    ports_a_to_c: u3,
    gpiod: bool,
    others: u28,
};

/// GPIO bit set/reset register: writing 0 to a bit changes nothing.
pub const Bsrr = packed struct(u32) {
    set: u16 = 0,
    reset: u16 = 0,
};

pub const Mode = enum(u2) { input, output, alternate, analog };

/// Returns the value of the mode register with a new mode for one pin (two bits per pin).
pub fn withMode(moder: u32, pin: u4, mode: Mode) u32 {
    const shift = @as(u5, pin) * 2;
    const mask = @as(u32, 0b11) << shift;
    return (moder & ~mask) | (@as(u32, @backingInt(mode)) << shift);
}

test "fields are where the data sheet says" {
    try std.testing.expectEqual(3, @bitOffsetOf(Ahb1enr, "gpiod"));
    try std.testing.expectEqual(0x0000_1000, @backingInt(Bsrr{ .set = 1 << 12 }));
    try std.testing.expectEqual(0x1000_0000, @backingInt(Bsrr{ .reset = 1 << 12 }));
}

test "withMode changes only the two bits of the pin" {
    try std.testing.expectEqual(0x0100_0000, withMode(0, 12, .output));
    try std.testing.expectEqual(0xFDFF_FFFF, withMode(0xFFFF_FFFF, 12, .output));
    try std.testing.expectEqual(0x3FFF_FFFF, withMode(0xFFFF_FFFF, 15, .input));
}
