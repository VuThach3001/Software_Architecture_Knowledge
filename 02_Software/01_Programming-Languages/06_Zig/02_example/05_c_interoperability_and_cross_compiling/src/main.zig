//! Purpose : Zig calls C, C calls Zig, and one command builds both for a target.
//! Checked : built and run with Zig 0.17.1 on Windows; built for both targets below, not started there.
//! Run     : zig build run   (the output goes to stderr)
//! Target  : zig build -Dtarget=aarch64-linux-musl
//!           zig build -Dtarget=arm-linux-musleabihf
//! Expected output on a 64-bit Windows PC:
//!
//!     x86_64-windows: 20 35 46
//!     above the limit: 1 time(s)
const std = @import("std");
const builtin = @import("builtin");
const print = std.debug.print;

/// Same memory layout as `struct filter` in filter.h.
const Filter = extern struct {
    state: i32,
    shift: u8,
};

extern fn filter_step(filter: *Filter, input: i32) i32;

comptime {
    // Hand-written declarations are not compared with the header; check what is possible.
    if (@sizeOf(Filter) != 8 or @offsetOf(Filter, "shift") != 4)
        @compileError("Filter does not match struct filter");
}

var limit_count: u32 = 0;

/// Called from filter.c, so the name follows the C code.
export fn on_limit(value: i32) void {
    _ = value;
    limit_count += 1;
}

pub fn main() void {
    var filter: Filter = .{ .state = 0, .shift = 2 };
    print("{t}-{t}:", .{ builtin.target.cpu.arch, builtin.target.os.tag });
    for (0..3) |_| print(" {d}", .{filter_step(&filter, 80)});
    print("\nabove the limit: {d} time(s)\n", .{limit_count});
}
