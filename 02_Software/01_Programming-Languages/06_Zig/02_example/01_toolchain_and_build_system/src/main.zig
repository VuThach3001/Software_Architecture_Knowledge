//! Purpose : a small project with build.zig, a build option and unit tests.
//! Checked : built and run with Zig 0.17.1 on Windows, tests pass.
//! Run     : zig build run -- 123456789
//! Test    : zig build test --summary all
//! Release : zig build -Doptimize=safe -Dversion=1.2.0   (result in zig-out/bin)
//! Expected output:
//!
//!     crctool dev: F4
const std = @import("std");
const config = @import("config"); // written by the options step in build.zig
const crc8 = @import("crc8.zig");

pub fn main(init: std.process.Init) !void {
    const args = try init.minimal.args.toSlice(init.arena.allocator());
    const text: []const u8 = if (args.len > 1) args[1] else "123456789";

    var buffer: [128]u8 = undefined;
    var file_writer: std.Io.File.Writer = .init(.stdout(), init.io, &buffer);
    const out = &file_writer.interface;
    try out.print("crctool {s}: {X:0>2}\n", .{ config.version, crc8.sum(text) });
    try out.flush();
}
