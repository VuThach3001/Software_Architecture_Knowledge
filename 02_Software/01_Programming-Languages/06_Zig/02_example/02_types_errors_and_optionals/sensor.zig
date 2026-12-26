//! Purpose : integers with chosen overflow, optionals, error sets, defer.
//! Checked : compiled and run with Zig 0.17.1 on Windows.
//! Run     : zig run sensor.zig   (the output goes to stderr)
//! Expected output:
//!
//!     wrap 0, saturate 255
//!     speed=85: speed is 85
//!     temp=-12: temperature is -12
//!     speed: no value
//!     rpm=900: unknown sensor
//!     speed=fast: not a number
//!     speed=99999: does not fit into i16
//!     power on, power off
//!     power on, store fault, power off
//!     samples: 512 and 0
const std = @import("std");
const print = std.debug.print;

const Sensor = enum { speed, temperature };

const Reading = struct {
    sensor: Sensor,
    value: i16,
};

const ParseError = error{ MissingValue, UnknownSensor, NotANumber, OutOfRange };

/// An optional: not finding a name is a normal result, not a failure.
fn sensorByName(name: []const u8) ?Sensor {
    if (std.mem.eql(u8, name, "speed")) return .speed;
    if (std.mem.eql(u8, name, "temp")) return .temperature;
    return null;
}

/// Reads a line such as "speed=85".
fn parse(line: []const u8) ParseError!Reading {
    var parts = std.mem.splitScalar(u8, line, '=');
    const name = parts.first();
    const text = parts.next() orelse return error.MissingValue;
    const sensor = sensorByName(name) orelse return error.UnknownSensor;
    const value = std.fmt.parseInt(i16, text, 10) catch |err| switch (err) {
        error.Overflow => return error.OutOfRange,
        error.InvalidCharacter => return error.NotANumber,
    };
    return .{ .sensor = sensor, .value = value };
}

fn show(line: []const u8) void {
    if (parse(line)) |reading| {
        print("{s}: {t} is {d}\n", .{ line, reading.sensor, reading.value });
    } else |err| {
        // No else branch: a new error in ParseError would be a compile error here.
        const reason = switch (err) {
            error.MissingValue => "no value",
            error.UnknownSensor => "unknown sensor",
            error.NotANumber => "not a number",
            error.OutOfRange => "does not fit into i16",
        };
        print("{s}: {s}\n", .{ line, reason });
    }
}

/// `defer` runs on every way out, `errdefer` only when an error is returned.
fn sample(broken: bool) error{SensorFault}!u16 {
    print("power on, ", .{});
    defer print("power off\n", .{});
    errdefer print("store fault, ", .{});
    if (broken) return error.SensorFault;
    return 512;
}

pub fn main() void {
    var counter: u8 = 255;
    counter +%= 1;
    var level: u8 = 250;
    level +|= 10;
    print("wrap {d}, saturate {d}\n", .{ counter, level });

    const lines = [_][]const u8{ "speed=85", "temp=-12", "speed", "rpm=900", "speed=fast", "speed=99999" };
    for (lines) |line| show(line);

    const good = sample(false) catch 0;
    const bad = sample(true) catch 0;
    print("samples: {d} and {d}\n", .{ good, bad });
}
