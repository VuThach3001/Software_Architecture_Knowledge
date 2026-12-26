---
id: python-n-06-bytes-struct-and-hex-files
title: Bytes, struct and hex files
kind: concept
packages: [generated_intermediates, binaries]
sources:
  ref:
    - { title: "Python 3.14 library reference", section: "Built-in Types: Binary Sequence Types", url: "https://docs.python.org/3.14/library/stdtypes.html" }
    - { title: "Python 3.14 library reference", section: "struct: Byte Order, Size, and Alignment; Format Characters", url: "https://docs.python.org/3.14/library/struct.html" }
    - { title: "Python 3.14 library reference", section: "zlib: crc32", url: "https://docs.python.org/3.14/library/zlib.html" }
    - { title: "Intel Hexadecimal Object File Format Specification, Revision A, 1988", section: "General Record Format; Extended Linear Address Record; Data Record; End of File Record", url: "https://archive.org/details/IntelHEXStandard" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/hexmod" }
    - { package: binaries, path: "_bin/neobuild" }
status: reviewed
---

# Cornell Notes

## Topic: Bytes, struct and hex files

### Cue Column
- What is the difference between `bytes` and `bytearray`?
- Why is `b"abc"[0]` a number, and `b"abc"[0:1]` not?
- What do `<`, `>` and `@` mean at the start of a `struct` format?
- Why is `struct.calcsize("BI")` 8 and not 5?
- How is one line of an Intel HEX file built, and how do you check it?
- Where do the upper 16 bits of an address come from?
- Why does a checksum need a rule for the gaps?

### Notes Section

#### 1. Essence

**`bytes`** is a fixed row of numbers from 0 to 255. **`bytearray`** is the same, but can be changed.

| Code | Result | Note |
|---|---|---|
| `bytes(3)` | `b'\x00\x00\x00'` | Three zero bytes, not the number 3 |
| `bytes([3])` | `b'\x03'` | From a list of numbers |
| `bytes.fromhex("DE AD")` | `b'\xde\xad'` | Spaces are allowed |
| `data.hex(" ")` | `'de ad'` | For the output |
| `b"abc"[0]` | `97` | One element is a number |
| `b"abc"[0:1]` | `b'a'` | A slice is again `bytes` |

`print(data)` shows printable bytes as letters, so `b'\x10A'` is two bytes: 0x10 and 0x41.

**One number.** `(0x1234).to_bytes(2, "little")` and `int.from_bytes(data, "big", signed=True)` need no format string.

**Several fields: `struct`.** A format string describes the layout:

```python
HEADER = struct.Struct("<BBHI")           # magic, version, length, offset
raw = HEADER.pack(0xA5, 2, 64, 10_000)    # 8 bytes
magic, version, length, offset = HEADER.unpack(raw)
```

![Four numbers are written into eight bytes: with the sign < the low byte comes first, with > the high byte](assets/06_bytes_struct_and_hex_files-pack.svg)
*The format string decides the size of each field and the order of its bytes.*

| First character | Byte order | Padding |
|---|---|---|
| `<` | Little endian | None |
| `>` or `!` | Big endian (network) | None |
| `@` or nothing | Of this PC | Like the C compiler of this PC |

| Letter | Type | Letter | Type |
|---|---|---|---|
| `B`, `b` | 8 bits, unsigned, signed | `Q`, `q` | 64 bits |
| `H`, `h` | 16 bits | `f`, `d` | `float`, `double` |
| `I`, `i` | 32 bits | `4s` | 4 bytes as one `bytes` object |

> [!WARNING]
> Always write `<` or `>`. Without it `"BI"` has 8 bytes, because the compiler's alignment adds three. A file or a frame does not follow the alignment of your PC.

- The length must fit exactly: `unpack` raises `struct.error` for one byte too many or too few. `unpack_from(data, offset)` reads from the middle.
- `pack` checks the range: 256 does not fit into `B` and gives `struct.error`. In C the value would be cut.
- `struct.iter_unpack` walks through a table of equal records.

**Intel HEX** is a text format for bytes with addresses. Each line is one record:

```text
:08800000A5024000102700005A
 08                          number of data bytes
   8000                      lower 16 bits of the address, big endian
       00                    record type
         A502400010270000    data
                         5A  checksum
```

| Type | Meaning |
|---|---|
| `00` | Data |
| `01` | End of file |
| `02`, `03` | Segment address and start address for old x86 systems |
| `04` | Upper 16 bits of the address for all following lines |
| `05` | Start address, 32 bits |

**Checksum of a line:** the sum of all bytes, *with* the checksum, has the lowest eight bits 0. In Python:

```python
checksum = -sum(body) & 0xFF
valid = sum(raw) & 0xFF == 0
```

This finds each single wrong byte, but not two bytes that changed places. For whole blocks use a CRC: `zlib.crc32(data)` is the common CRC-32.

**A hex file has gaps.** It can hold data at 0x0800_0000 and at 0x0804_0000 and nothing between. A dict `{address: byte}` or a list of (start, `bytes`) keeps this information; a plain
binary file does not. For large images prefer the list: a dict entry per byte needs much memory. A checksum over a block with gaps needs a fill value, usually 0xFF, the value of erased flash memory on many devices.

**Large files.** `memoryview(data)[a:b]` is a slice without a copy. The module `mmap` shows a file as if it were in memory.

#### 2. In the Reference Package
The final hex file there is made by a hex tool from several parts. The tool fills the gaps and writes checksums into reserved fields
([Hex merge and checksums](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/06_hex_merge_and_checksums.md)). The same note recommends comparing two images by *content*: load both and list the differences by address. With `load`
from the example below this is a loop over two dicts.

The text form needs more than twice the size of the data: two characters for each byte, and an address and a checksum on each line.

#### 3. Worked Example
[hexfile.py](../02_example/06_bytes_struct_and_hex_files/hexfile.py) packs a header, writes it as Intel HEX and reads it back. Part of its output:

```text
little endian: 34 12 | big endian: 12 34
header: a5 02 40 00 10 27 00 00
:020000040800F2
:08800000A5024000102700005A
:06800800DEADBEEF010237
:00000001FF
magic 0xa5, version 2, length 64, offset 10000
CRC-32 of DE AD BE EF FF FF FF FF: 0x04360b01
damaged line: line 2: wrong checksum
```

1. 64 is `0x0040`, stored as `40 00`. 10,000 is `0x2710`, stored as `10 27 00 00`.
2. The first line sets the upper address to `0x0800`. With `8000` from the second line the data starts at `0x0800_8000`.
3. Check of the first line: 02 + 00 + 00 + 04 + 08 + 00 = `0x0E`, and `0x100 − 0x0E` = `0xF2`.
4. The CRC covers four invented code bytes and four gaps, filled with 0xFF.
5. The program supports only the types 00, 01 and 04 and stops at any other. Skipping an unknown type could move the data to a wrong address.

#### 4. Elsewhere

| Need | Tool |
|---|---|
| Convert ELF to hex or binary | `objcopy -O ihex`, `objcopy -O binary` ([Object files, ELF, map, hex](../../../05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md)) |
| Merge, fill, checksum | `srec_cat` from SRecord |
| Hex files in Python | Package `intelhex` |
| The same layout in C | `struct` with care for padding ([C note 15](../../01_C/01_learning/15_packing_data_and_bit_fields.md)) |
| C structures in Python | `ctypes.Structure`, also for bit-fields |

**Related**
- [03 Numbers and masks](03_types_collections_and_loops.md) · [05 Files](05_files_paths_and_text.md) · [11 Frames from a port](11_hardware_access_and_micropython.md)

### Summary Section
(I write this part myself, from memory, after practising.)
