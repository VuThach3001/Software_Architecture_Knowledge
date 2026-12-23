//! CRC-8 with polynomial 0x07, start value 0, no reflection.
const std = @import("std");

const poly = 0x07;

/// Returns the CRC-8 of all bytes in `data`.
pub fn sum(data: []const u8) u8 {
    var crc: u8 = 0;
    for (data) |byte| {
        crc ^= byte;
        for (0..8) |_| {
            crc = if ((crc & 0x80) != 0) (crc << 1) ^ poly else crc << 1;
        }
    }
    return crc;
}

test "the known check value" {
    try std.testing.expectEqual(0xF4, sum("123456789"));
}

test "no data gives the start value" {
    try std.testing.expectEqual(0, sum(""));
}
