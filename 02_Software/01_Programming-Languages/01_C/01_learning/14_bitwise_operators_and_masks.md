---
id: c-n-14-bitwise-operators-and-masks
title: Bitwise operators and masks
kind: concept
packages: [generated_intermediates, NeoSysB, NeoAirMod]
sources:
  spec:
    - { release: R19-11, document: SWS_PlatformTypes, section: "8.2" }
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.5, 6.5.3.3, 6.5.7, 6.5.10, 6.5.11, 6.5.12", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "GCC manual", section: "Other Builtins", url: "https://gcc.gnu.org/onlinedocs/gcc/Other-Builtins.html" }
    - { title: "MISRA C:2012", section: "Rules 10.1, 12.1, 12.2" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neomsgcp", symbols: ["<module>_msg.h"] }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
status: reviewed
---

# Cornell Notes

## Topic: Bitwise operators and masks

### Cue Column
- Which operator sets, clears, toggles and tests a bit?
- How do you read and replace a field of several bits?
- Why does `if (flags & MASK == MASK)` give a wrong result?
- Which shifts are undefined, and which are implementation-defined?
- What can go wrong with `~` and with the width of the mask?
- Why is `REG |= BIT` dangerous for status registers and in interrupts?

### Notes Section

#### 1. Essence

With `#define BIT(n) (UINT32_C(1) << (n))` and a `uint32_t` variable `v`:

| Task | Code | Why it works |
|---|---|---|
| Set bit n | `v \|= BIT(n);` | x OR 1 = 1, x OR 0 = x |
| Clear bit n | `v &= ~BIT(n);` | x AND 0 = 0, x AND 1 = x |
| Toggle bit n | `v ^= BIT(n);` | x XOR 1 = NOT x, x XOR 0 = x |
| Test bit n | `if ((v & BIT(n)) != 0u)` | Only bit n can remain |
| Read a field | `(v & MASK) >> POS` | Hide the others, move to bit 0 |
| Replace a field | `v = (v & ~MASK) \| ((x << POS) & MASK);` | First clear, then insert |

*A mask is a number whose 1 bits select positions. Each operator treats the positions that are not selected as "leave unchanged".*

![An 8-bit value is changed by OR, AND and XOR with a mask, then a three-bit field is read.](assets/14_bitwise_operators_and_masks-set-clear-toggle.svg)
*Set, clear, toggle and read, on the same value. Only the positions selected by the mask change.*

**Counting starts at 0.** Bit 0 is the least significant bit with the value 1, bit n has the value $2^n$. One hexadecimal digit is exactly four
bits, so masks are written in hex: `0xF00` is bits 8 to 11.

**Bitwise is not logical.** `&`, `|`, `~` work on every bit; `&&`, `||`, `!` work on "zero or not zero" and stop early. `6 & 1` is 0, but
`6 && 1` is 1.

**Use unsigned types.** The bits of a negative number depend on its representation, and shifting signed values has traps. Bit operations on
floating-point values are not allowed at all.

**Shifts** (6.5.7)

| Shift | Result |
|---|---|
| Unsigned, left or right | Zeros move in; bits that leave are lost |
| Count negative, or at least the width of the type | Undefined: `1u << 32` with a 32-bit `int` |
| Signed left shift, result does not fit | Undefined: `1 << 31` |
| Negative value to the right | Implementation-defined, usually copies the sign bit |

For unsigned numbers `x << n` multiplies by $2^n$ and `x >> n` divides by it. Write `*` and `/` when you mean arithmetic: the compiler
chooses the fast instruction itself.

**Four frequent mistakes**

1. *Precedence.* `==` binds more strongly than `&`. `flags & MASK == MASK` means `flags & (MASK == MASK)`, that is `flags & 1`. With `flags` = 5 and
   `MASK` = 2 this is true, although bit 1 is clear. Always write the parentheses; `-Wall` warns.
2. *Promotion.* `~` works in `int` or wider. For `uint8_t x = 0x0F`, `~x` is `0xFFFFFFF0`, not `0xF0`. Cast the result
   ([note 01](01_fixed_width_and_platform_types.md)).
3. *A mask that is too narrow.* `~0x1u` is a 32-bit value. Used on a `uint64_t`, it also clears the upper 32 bits. Write
   `~UINT64_C(1)`.
4. *A test result in a small type.* `uint8_t on = v & BIT(8);` is always 0, because bit 8 does not fit. Compare with `!= 0u` first.

**Registers have their own rules.** `REG |= BIT(4);` is three steps: read, change, write.

- An interrupt between the read and the write can lose its own change of the same register. Use a short interrupt lock, or the set and clear
  registers that many chips offer (`GPIO_BSRR` on STM32: one write, no read).
- *Write-1-to-clear* flags: in many status registers you delete a flag by writing 1. `SR |= FLAG_A;` writes back every flag that was 1, and
  so clears all of them. Correct is `SR = FLAG_A;`.
- Some registers change when they are read, for example a data register that takes the next byte from a FIFO.
- To change several fields, read once into a local variable, change it there, and write once. The hardware then never sees a half-finished setting.

**Useful patterns for unsigned `v`:** `v & (v - 1u)` removes the lowest set bit, so `v != 0u && (v & (v - 1u)) == 0u` tests for a power of two.
`v & (0u - v)` keeps only the lowest set bit. Compilers offer built-ins such as `__builtin_popcount` for counting ones.

#### 2. In the Reference Package
- **Bit messages.** Many one-bit signals are packed in shared words. The generated message headers give four macros for each: read, set,
  clear, and put a value. Ten bit messages therefore need 40 macros
  ([Message headers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/07_message_headers.md)).
- **A set as bits.** Functions that may keep the ECU awake register as users; each user is one bit, with one field per state
  ([System control](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md)). An
  invented project with 50 users needs 7 bytes, so one 32-bit word is not enough.
- Bit positions that several files of a component share are constants in its `_prot.h` header.
- AUTOSAR forbids bitwise operators on `boolean`; use `&&`, `||` and `!`
  ([Standard and platform types](../../../19_AUTOSAR/05_BSW-General/01_learning/02_standard_and_platform_types.md)).

#### 3. Worked Example
A control register has an enable bit (0), an interrupt bit (4), an LED bit (7) and a mode field in bits 8 to 11, so `MODE_MASK` is `0xF00`.
[register_bits.c](../02_example/14_bitwise_operators_and_masks/register_bits.c) starts with `0x0A41`:

| Step | Calculation | Register |
|---|---|---|
| Start | 1010 0100 0001 | `0x0A41` |
| Set bit 4 | OR `0x0010` | `0x0A51` |
| Clear bit 0 | AND NOT `0x0001` | `0x0A50` |
| Toggle bit 7 | XOR `0x0080` | `0x0AD0` |
| Read mode | (`0x0AD0` AND `0xF00`) >> 8 | field = 10 |
| Mode := 3 | clear gives `0x00D0`, insert `0x0300` | `0x03D0` |

The last value has 5 bits set, and the program counts the same number with `v &= v - 1u`. If you forget to clear the field first, the last
step gives `0xAD0 | 0x300 = 0xBD0`: mode 11 instead of 3.

#### 4. Elsewhere

| Environment | Bit access |
|---|---|
| Linux kernel | `BIT(n)`, `GENMASK(11, 8)`, `FIELD_GET()`, `FIELD_PREP()`, atomic `set_bit()` |
| CMSIS headers | `_Pos` and `_Msk` macros for each field |
| C++20, C23 | `<bit>`: `std::popcount`, `std::rotl`; C23 `<stdbit.h>` and `0b1010` literals |
| Python | Integers without a fixed width: `~x` is always −x − 1, so mask the result |
| PLC (Structured Text) | Direct bit access such as `word.3` |

MISRA C:2012: bitwise operators only on unsigned operands (10.1), explicit precedence (12.1, advisory), shift count from 0 to width − 1 (12.2).

**Related**
- [02 volatile, const and qualifiers](02_volatile_const_and_qualifiers.md) · [06 Fixed-point arithmetic](06_fixed_point_arithmetic.md) · [15 Packing data and bit-fields](15_packing_data_and_bit_fields.md)

### Summary Section
(I write this part myself, from memory, after practising.)
