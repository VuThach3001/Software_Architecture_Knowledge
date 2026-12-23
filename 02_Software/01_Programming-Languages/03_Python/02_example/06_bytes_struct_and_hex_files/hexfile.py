"""Purpose : pack a header with struct, write it as Intel HEX, read it back and check it.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python hexfile.py
Expected output:

    little endian: 34 12 | big endian: 12 34
    size with '<': 7, with native alignment: 8
    header: a5 02 40 00 10 27 00 00
    :020000040800F2
    :08800000A5024000102700005A
    :06800800DEADBEEF010237
    :00000001FF
    read back: 14 bytes from 0x8008000
    magic 0xa5, version 2, length 64, offset 10000
    CRC-32 of DE AD BE EF FF FF FF FF: 0x04360b01
    damaged line: line 2: wrong checksum
"""

import struct
import zlib

HEADER = struct.Struct("<BBHI")  # magic, version, length, offset: 8 bytes, no padding


def record(kind: int, address: int, data: bytes = b"") -> str:
    """One Intel HEX line: length, address, type, data, checksum."""
    body = struct.pack(">BHB", len(data), address, kind) + data
    return f":{body.hex().upper()}{-sum(body) & 0xFF:02X}"


def dump(start: int, data: bytes, width: int = 8) -> list[str]:
    lines, upper = [], None
    for pos in range(0, len(data), width):
        address = start + pos
        if address >> 16 != upper:  # type 04: upper 16 bits of the address
            upper = address >> 16
            lines.append(record(4, 0, upper.to_bytes(2, "big")))
        lines.append(record(0, address & 0xFFFF, data[pos : pos + width]))
    return [*lines, record(1, 0)]


def load(lines: list[str]) -> dict[int, int]:
    """Return {address: byte}. A dict keeps the gaps of the file visible."""
    memory, base = {}, 0
    for number, line in enumerate(lines, start=1):
        raw = bytes.fromhex(line.strip().removeprefix(":"))
        length, address, kind = struct.unpack_from(">BHB", raw)
        data = raw[4:-1]
        if len(data) != length:
            raise ValueError(f"line {number}: wrong length")
        if sum(raw) & 0xFF:
            raise ValueError(f"line {number}: wrong checksum")
        if kind == 0:
            memory.update(enumerate(data, start=base + address))
        elif kind == 4:
            base = int.from_bytes(data, "big") << 16
        elif kind == 1:
            return memory
        else:
            raise ValueError(f"line {number}: record type {kind} is not supported")
    raise ValueError("no end record")


def block_crc(memory: dict[int, int], start: int, length: int, fill: int = 0xFF) -> int:
    return zlib.crc32(bytes(memory.get(a, fill) for a in range(start, start + length)))


def main() -> None:
    print("little endian:", struct.pack("<H", 0x1234).hex(" "), end=" | ")
    print("big endian:", struct.pack(">H", 0x1234).hex(" "))
    print(f"size with '<': {struct.calcsize('<BHI')}, with native alignment: {struct.calcsize('@BHI')}")

    header = HEADER.pack(0xA5, 2, 64, 10_000)
    print("header:", header.hex(" "))
    lines = dump(0x0800_8000, header + bytes.fromhex("DEADBEEF 0102"))
    print(*lines, sep="\n")

    memory = load(lines)
    start = min(memory)
    print(f"read back: {len(memory)} bytes from {start:#x}")
    magic, version, length, offset = HEADER.unpack(bytes(memory[start + i] for i in range(HEADER.size)))
    print(f"magic {magic:#x}, version {version}, length {length}, offset {offset}")

    block = dict(enumerate(b"\xde\xad\xbe\xef"))
    print(f"CRC-32 of DE AD BE EF FF FF FF FF: {block_crc(block, 0, 8):#010x}")

    lines[1] = lines[1].replace("A5", "A4")
    try:
        load(lines)
    except ValueError as err:
        print("damaged line:", err)


if __name__ == "__main__":
    main()
