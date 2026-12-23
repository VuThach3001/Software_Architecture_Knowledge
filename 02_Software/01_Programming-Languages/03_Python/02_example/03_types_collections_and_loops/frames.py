"""Purpose : numbers without a fixed width, and one list of CAN frames seen through four collections.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python frames.py
Expected output:

    200 + 100 = 300, as uint8: 44
    0xFF as int8: -1, ~0x0F as uint8: 0xf0
    -7 // 2 = -4, -7 % 2 = 1, int(-7 / 2) = -3
    0.1 + 0.2 == 0.3: False, with isclose: True
    frames per id: {'0x100': 3, '0x200': 1, '0x300': 1}
    not in the list of known ids: ['0x300']
    longest gap: 25 ms after frame 2
    speeds: [10.0, 10.5, 11.0]
    copy or same list: [1, 2, 3] [1, 2]
"""

import math
from collections import Counter
from itertools import pairwise

# time in ms, id, data: a tuple per frame, because the three values belong together
FRAMES = [
    (0, 0x100, b"\x03\xe8"),
    (10, 0x200, b"\x01"),
    (15, 0x100, b"\x04\x1a"),
    (40, 0x300, b""),
    (50, 0x100, b"\x04\x4c"),
]
KNOWN = {0x100, 0x200}


def to_signed(value: int, bits: int) -> int:
    """Read the lowest bits as a two's complement number, as a cast to intN_t does in C."""
    value &= (1 << bits) - 1
    return value - (1 << bits) if value >> (bits - 1) else value


def main() -> None:
    print(f"200 + 100 = {200 + 100}, as uint8: {(200 + 100) & 0xFF}")
    print(f"0xFF as int8: {to_signed(0xFF, 8)}, ~0x0F as uint8: {~0x0F & 0xFF:#x}")
    print(f"-7 // 2 = {-7 // 2}, -7 % 2 = {-7 % 2}, int(-7 / 2) = {int(-7 / 2)}")
    print(f"0.1 + 0.2 == 0.3: {0.1 + 0.2 == 0.3}, with isclose: {math.isclose(0.1 + 0.2, 0.3)}")

    count = Counter(can_id for _, can_id, _ in FRAMES)
    print("frames per id:", {f"{i:#x}": n for i, n in sorted(count.items())})
    print("not in the list of known ids:", [f"{i:#x}" for i in sorted(count.keys() - KNOWN)])

    gaps = [(b[0] - a[0], i) for i, (a, b) in enumerate(pairwise(FRAMES))]
    gap, index = max(gaps)
    print(f"longest gap: {gap} ms after frame {index}")
    print("speeds:", [int.from_bytes(d) / 100 for _, i, d in FRAMES if i == 0x100])

    first = [1, 2]
    same, copy = first, first.copy()
    same.append(3)
    print("copy or same list:", first, copy)


if __name__ == "__main__":
    main()
