//! Purpose : slices, allocators as parameters, errdefer and tests for memory.
//! Checked : compiled and run with Zig 0.17.1 on Windows, tests pass.
//! Run     : zig run record.zig   (the output goes to stderr)
//! Test    : zig test record.zig
//! Expected output:
//!
//!     record 1: 14 of 36 bytes used
//!     record 2: 28 of 36 bytes used
//!     record 3: OutOfMemory, 28 of 36 bytes used
//!     largest sample: 90
const std = @import("std");
const Allocator = std.mem.Allocator;
const print = std.debug.print;

const Record = struct {
    name: []u8,
    samples: []u16,

    /// Copies both slices. The caller owns the record and calls `deinit`.
    fn init(gpa: Allocator, name: []const u8, samples: []const u16) Allocator.Error!Record {
        const own_name = try gpa.dupe(u8, name);
        errdefer gpa.free(own_name); // only if the next allocation fails
        const own_samples = try gpa.dupe(u16, samples);
        return .{ .name = own_name, .samples = own_samples };
    }

    fn deinit(self: Record, gpa: Allocator) void {
        gpa.free(self.samples);
        gpa.free(self.name);
    }
};

/// Works on borrowed memory and needs no allocator. Null for an empty slice.
fn largest(samples: []const u16) ?u16 {
    if (samples.len == 0) return null;
    var result = samples[0];
    for (samples[1..]) |sample| result = @max(result, sample);
    return result;
}

pub fn main() void {
    var memory: [36]u8 align(8) = undefined; // all memory of this program part
    var fixed: std.heap.FixedBufferAllocator = .init(&memory);
    const gpa = fixed.allocator();
    const samples = [_]u16{ 85, 90, 80, 75 };

    for (1..4) |number| {
        if (Record.init(gpa, "speed", &samples)) |_| {
            print("record {d}: ", .{number});
        } else |err| {
            print("record {d}: {t}, ", .{ number, err });
        }
        print("{d} of {d} bytes used\n", .{ fixed.end_index, memory.len });
    }
    fixed.reset(); // gives all records back at once

    print("largest sample: {d}\n", .{largest(&samples) orelse 0});
}

test "a record owns its copies" {
    const gpa = std.testing.allocator; // the test fails if memory is not given back
    var name = "speed".*;
    const record = try Record.init(gpa, &name, &.{ 1, 2, 3 });
    defer record.deinit(gpa);
    name[0] = 'X';
    try std.testing.expectEqualStrings("speed", record.name);
}

fn createAndRelease(gpa: Allocator) !void {
    const record = try Record.init(gpa, "speed", &.{ 1, 2, 3 });
    record.deinit(gpa);
}

test "no leak, whichever allocation fails" {
    try std.testing.checkAllAllocationFailures(std.testing.allocator, createAndRelease, .{});
}

test "largest" {
    try std.testing.expectEqual(90, largest(&.{ 85, 90, 80 }));
    try std.testing.expectEqual(null, largest(&.{}));
}
