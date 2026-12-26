//! Purpose : a table, a generic type and a check, all done by the compiler.
//! Checked : compiled and run with Zig 0.17.1 on Windows, tests pass.
//! Run     : zig run tables.zig   (the output goes to stderr)
//! Test    : zig test tables.zig
//! Expected output:
//!
//!     crc: F4
//!     full at 5
//!     10 20 30 40
//!     minimum: u16 = 10
//!     maximum: u16 = 85
//!     enabled: bool = true
const std = @import("std");
const print = std.debug.print;

fn makeCrcTable(comptime poly: u8) [256]u8 {
    @setEvalBranchQuota(5000); // 256 * 8 loop rounds are more than the default of 1000
    var table: [256]u8 = undefined;
    for (&table, 0..) |*entry, i| {
        var crc: u8 = @intCast(i);
        for (0..8) |_| {
            crc = if ((crc & 0x80) != 0) (crc << 1) ^ poly else crc << 1;
        }
        entry.* = crc;
    }
    return table;
}

const crc_table = makeCrcTable(0x07); // file level: always computed by the compiler

fn crc8(data: []const u8) u8 {
    var crc: u8 = 0;
    for (data) |byte| crc = crc_table[crc ^ byte];
    return crc;
}

/// A queue with a fixed size. Each pair of type and capacity is its own type.
fn RingBuffer(comptime T: type, comptime capacity: usize) type {
    if (capacity == 0 or !std.math.isPowerOfTwo(capacity))
        @compileError("capacity must be a power of two");

    return struct {
        const Self = @This();

        items: [capacity]T,
        head: usize,
        count: usize,

        const empty: Self = .{ .items = undefined, .head = 0, .count = 0 };

        fn push(self: *Self, item: T) error{Full}!void {
            if (self.count == capacity) return error.Full;
            self.items[(self.head + self.count) & (capacity - 1)] = item;
            self.count += 1;
        }

        fn pop(self: *Self) ?T {
            if (self.count == 0) return null;
            const item = self.items[self.head];
            self.head = (self.head + 1) & (capacity - 1);
            self.count -= 1;
            return item;
        }
    };
}

const Limits = struct {
    minimum: u16,
    maximum: u16,
    enabled: bool,
};

const limits: Limits = .{ .minimum = 10, .maximum = 85, .enabled = true };

comptime {
    if (limits.minimum >= limits.maximum) @compileError("limits are in the wrong order");
}

/// Works for every struct: the loop is unrolled, one round for each field.
fn printFields(value: anytype) void {
    const info = @typeInfo(@TypeOf(value)).@"struct";
    inline for (info.field_names, info.field_types) |name, T| {
        print("{s}: {s} = {any}\n", .{ name, @typeName(T), @field(value, name) });
    }
}

pub fn main() void {
    print("crc: {X:0>2}\n", .{crc8("123456789")});

    var ring: RingBuffer(u16, 4) = .empty;
    for (1..6) |i| {
        ring.push(@intCast(i * 10)) catch print("full at {d}\n", .{i});
    }
    while (ring.pop()) |item| print("{d} ", .{item});
    print("\n", .{});

    printFields(limits);
}

test "the table is ready before the program starts" {
    comptime std.debug.assert(crc_table[1] == 0x07);
    try std.testing.expectEqual(0xF4, crc8("123456789"));
}

test "the ring buffer wraps around" {
    var ring: RingBuffer(u8, 2) = .empty;
    for (0..5) |i| {
        try ring.push(@intCast(i));
        try std.testing.expectEqual(i, ring.pop().?);
    }
    try std.testing.expectEqual(null, ring.pop());
}
