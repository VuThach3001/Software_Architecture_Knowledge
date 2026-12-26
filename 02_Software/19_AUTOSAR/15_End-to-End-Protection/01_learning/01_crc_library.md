---
id: ar-end-to-end-protection-n-01-crc-library
title: CRC library
kind: concept
packages: [NeoE2EServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CRCLibrary, section: "7.1.3, 7.2, 7.2.1.1, 7.2.1.2, 7.2.2.1, 7.2.2.2, 7.2.3.1, 7.2.3.2, 7.2.4.1, 7.3, 7.4, 8.3, 8.3.1.1, 10.2.2" }
  code:
    - { package: NeoE2EServices, path: "NeoE2EServices/Crc" }
    - { package: configuration_output, path: "_neoout/Crc.c" }
    - { package: configuration_output, path: "_neoout/Crc.h" }
    - { package: configuration_output, path: "_neoout/Crc_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Crc_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: CRC library

### Cue Column
- Which parameters must two sides share before their CRC results can match?
- How do you prove that a CRC routine is the one you think it is?
- How can one CRC cover data that lies in two separate buffers?
- Who decides that the data is damaged?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Data bytes"] --> B["Register<br/>starts at the start value"]
  B --> C["Per byte:<br/>divide by the polynomial"]
  C --> D["XOR with the<br/>final XOR value"]
  D --> E["CRC result"]
  E --> F{"Same as the<br/>stored CRC?"}
  F -- yes --> G["Use the data"]
  F -- no --> H["Reject the data"]
  classDef lib fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class B,C,D,E lib
  class F,G,H app
```
*The library (violet) only computes a number. The caller (blue) compares it and decides what to do.*

A **cyclic redundancy check** (CRC) is a short number computed from a block of data. The sender
stores or sends it with the data. The receiver computes it again and compares. A difference proves
that something changed. An equal result makes a random change unlikely, but does not exclude it.

##### Five parameters define a CRC

"CRC-8" alone is not a complete description. Two routines give the same result only when
all of these agree:

1. **Polynomial**: the divisor. It decides which error patterns are always found.
2. **Start value**: what the register holds before the first byte.
3. **Input reflection**: whether the bits of each byte are processed in reverse order.
4. **Result reflection**: whether the register is reversed at the end.
5. **XOR value**: a constant combined with the register to give the result.

The CRC specification fixes these values for each routine. It also gives a **check value**: the
result for the nine ASCII characters `123456789`.

| Routine | Polynomial | Start value | Reflected | XOR value | Check value |
|---|---|---|---|---|---|
| `Crc_CalculateCRC8` | `0x1D` | `0xFF` | no | `0xFF` | `0x4B` |
| `Crc_CalculateCRC8H2F` | `0x2F` | `0xFF` | no | `0xFF` | `0xDF` |
| `Crc_CalculateCRC16` | `0x1021` | `0xFFFF` | no | `0x0000` | `0x29B1` |
| `Crc_CalculateCRC16ARC` | `0x8005` | `0x0000` | yes | `0x0000` | `0xBB3D` |
| `Crc_CalculateCRC32` | `0x04C11DB7` | `0xFFFFFFFF` | yes | `0xFFFFFFFF` | `0xCBF43926` |
| `Crc_CalculateCRC32P4` | `0xF4ACFB13` | `0xFFFFFFFF` | yes | `0xFFFFFFFF` | `0x1697D06A` |
| `Crc_CalculateCRC64` | `0x42F0E1EBA9EA3693` | all bits 1 | yes | all bits 1 | `0x995DC9BBDF1939FA` |

Use the check value as the first test of any CRC code, whether it is a tool script, a test bench or a
second ECU. One wrong parameter normally gives a different number.

##### One CRC over several pieces

Every routine takes a data pointer, a length, a start value and the flag `Crc_IsFirstCall`.

- With `TRUE`, the routine ignores the start value passed in and uses the standard one.
- With `FALSE`, it treats the start value as the result of an earlier call and continues.

Before it continues, it must undo the final XOR of that earlier call. So the caller can pass the
previous result unchanged. The E2E library uses this to add a data ID that is never
in the message buffer (note 02).

##### What the library does not do

It reports no data error. Comparing and reacting belong to the caller. A CRC is also no protection
against an attacker, because anyone who knows the parameters can compute a matching value.

#### 2. In the Reference Package

`NeoE2EServices/Crc` holds no ready C file. It holds templates, and the build generates the library from them:

| File in `_neoout` | Content |
|---|---|
| `Crc.h` | Declarations of the routines |
| `Crc.c` | The routines and the version function |
| `Crc_Cfg.h` | The configured choice |
| `Crc_Cfg.c` | The lookup tables |

For each routine a project makes two decisions. Is the routine needed? And with which method does it compute?
The standard names three methods (10.2.2):

| Method | How it works | Price |
|---|---|---|
| Table (default) | One lookup per byte | 256 constants per routine |
| Runtime | A loop over the eight bits of each byte | Run time |
| Hardware | The CRC unit of the microcontroller computes | A shared resource |

A table has one entry for each possible byte, and the entry is as wide as the CRC:

| CRC width | Table size |
|---|---|
| 8 bits | 256 × 1 = 256 bytes |
| 16 bits | 256 × 2 = 512 bytes |
| 32 bits | 256 × 4 = 1,024 bytes |
| 64 bits | 256 × 8 = 2,048 bytes |

So a wide CRC is not only stronger. It also costs flash. A project should switch on only the routines that it
needs. The standard asks for a library in which only the used parts are linked (8.3).

For reflected routines the source shows a reversed polynomial. CRC-32 uses `0xEDB88320`, which
is `0x04C11DB7` read from the last bit to the first. It is the same CRC, computed in the
other direction.

##### Who needs which routine?

These are typical users in an AUTOSAR project. The list comes from the standards, not from the product:

| Routine | Typical user |
|---|---|
| CRC-8 | E2E profile 1, NvM for small blocks |
| CRC-8H2F | E2E profile 2 |
| CRC-16 | E2E profiles 5 and 6, NvM blocks |
| CRC-32 | NvM for large blocks |
| CRC-32P4 | E2E profile 4 |
| CRC-64 | E2E profile 7 |

To answer the question for a real project, ask three different things:

1. **In the source:** which files contain a call? A text search is enough.
2. **In the binary:** which of these files did the linker take? The map file answers this.
3. **In use:** does the call run in this project? Only the configuration or a test can tell.

This note makes no statement about the answers for the reference package. How the library is generated and
linked is in
[Protected communication](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/07_Protected-Communication/README.md).

#### 3. Worked Example

Compute CRC-8 over the three bytes `F2 01 83`: polynomial `0x1D`, start value `0xFF`, XOR value
`0xFF`, no reflection. With the table method, each step combines the register with one byte and
looks up the result.

| Step | Byte | Register before | Index = register XOR byte | Register after = table[index] |
|---|---|---|---|---|
| 1 | `F2` | `FF` | `0D` | `81` |
| 2 | `01` | `81` | `80` | `26` |
| 3 | `83` | `26` | `A5` | `C8` |

The result is `C8` XOR `FF` = **`0x37`**, which matches the example value in the specification.

**The same CRC in two calls.** The first call covers `F2 01` with `Crc_IsFirstCall = TRUE`. It ends
with the register `26` and returns `26` XOR `FF` = `D9`. The second call gets `D9` and `FALSE`. It
restores `D9` XOR `FF` = `26`, processes `83` and returns `37` again.

**A damaged bit.** The receiver gets `F3 01 83` and the stored CRC `37`. It computes `B8`. The
values differ, so the caller rejects the data.

**A second way to check.** Run the CRC over the data and its CRC together: `F2 01 83 37`. The
result is `3B`, and `3B` XOR `FF` = `C4`. The specification calls this constant the **magic check**.
It is the same for every undamaged CRC-8 block, whatever the data is.

#### 4. Elsewhere

- **Standard tools:** Python's `zlib.crc32(b"123456789")` returns `0xCBF43926`, so it matches
  `Crc_CalculateCRC32`. This gives you an independent reference in a test.
- **Hardware CRC unit:** many microcontrollers can compute a CRC in hardware. This saves run time and
  table space. The price is a shared resource that must be locked or assigned to one user.
- **Simple sum or XOR checksum:** cheaper, but weaker. A plain XOR cannot notice two swapped bytes. This CRC-8
  finds a swap of two neighbouring bytes, because the position of a byte influences the result.
- **Message authentication code:** use this when somebody could change the data on purpose. It needs
  a secret key.

**Related**
- [02 · E2E profiles and state machine](02_e2e_profiles_and_state_machine.md)
- [NVRAM manager](../../09_Memory-Stack/01_learning/02_nvram_manager.md)
- [Protected communication in the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/07_Protected-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
