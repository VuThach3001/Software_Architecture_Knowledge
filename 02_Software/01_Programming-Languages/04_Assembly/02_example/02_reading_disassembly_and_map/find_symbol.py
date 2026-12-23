"""Purpose : find the function that contains an address, from the output of `nm -n -S`.
Run     : python find_symbol.py heater.nm 0xE0 0x107     (heater.nm: see heater.c)
"""
import sys


def load(path):
    """Return (start, size, name) of every sized code symbol."""
    symbols = []
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            parts = line.split()
            if len(parts) == 4 and parts[2] in "tTwW":
                symbols.append((int(parts[0], 16), int(parts[1], 16), parts[3]))
    return symbols


def find(symbols, address):
    address &= ~1                       # bit 0 of a code pointer only means "Thumb"
    for start, size, name in symbols:
        if start <= address < start + size:
            return f"0x{address:08x} = {name} + 0x{address - start:x} (of 0x{size:x} bytes)"
    return f"0x{address:08x} = no function"


if __name__ == "__main__":
    table = load(sys.argv[1])
    for text in sys.argv[2:]:
        print(find(table, int(text, 0)))
