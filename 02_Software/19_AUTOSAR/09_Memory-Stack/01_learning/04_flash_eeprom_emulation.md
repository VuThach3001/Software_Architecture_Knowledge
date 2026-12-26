---
id: ar-memory-stack-n-04-flash-eeprom-emulation
title: Flash EEPROM emulation
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.1, 7.1.2, 7.1.3, 7.1.4, 7.1.5, 8.3.3, 8.3.4, 8.3.6, 8.3.7, 8.3.8, 8.3.10, 8.4, 8.5.1, 8.6, 9.2" }
    - { release: R19-11, document: SWS_FlashDriver, section: "8.3.2, 8.3.3, 8.3.7, 8.5.1" }
    - { release: R19-11, document: SWS_EEPROMAbstraction, section: "7.1.2, 7.1.3, 8.3.3, 8.3.4, 8.6.1" }
  code:
    - { package: configuration_output, path: "_neoout/Fee_Cfg_BlockDefines.h" }
    - { package: configuration_output, path: "_neoout/Fee_Prv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Fee.c" }
    - { package: configuration_output, path: "_neoout/neo_FeeFs3_Prv_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_FeeFs3_Prv_Cfg.h" }
    - { package: Mem, path: "Mem/Fee/Fee_Order.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Job.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Proc.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Prv_FsIf.h" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Prv_Inl.h" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Prv_Toc.h" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Prv.h" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Blk.c" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Row.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Medium.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Prv_Lib.h" }
    - { package: configuration_output, path: "_neoout/Fls.h" }
status: reviewed
---

# Cornell Notes

## Topic: Flash EEPROM emulation

### Cue Column
- How can a client replace an eight-byte block when erasure affects a whole sector?
- What does a virtual page tell you about the next available block number?
- How would you distinguish invalidation from a damaged record?
- Can a successful read return an old value?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    A["Write logical block B"] --> B["Find room for the replacement"]
    B --> C["Store the new data and management information"]
    C --> D{"Can Fee recognize a complete record?"}
    D -->|Yes| E["Make the replacement current"]
    D -->|No| F["Reject the incomplete record"]
    E --> G["Reclaim obsolete space later"]
    classDef ecu fill:#d9f2d9,color:#193c2c
    class A,B,C,D,E,F,G ecu
```
*One possible record design keeps the previous copy while a replacement is prepared. The exact layout and recovery rules depend on the implementation.*

Flash EEPROM Emulation (Fee) lets clients work with **logical blocks** even though the underlying
flash has separate programming and erase units. An update to one small block must preserve the
other live data that shares the device. One design appends a replacement record, keeps enough
information to recognize it later and eventually recovers space occupied by old versions.

A block number can stay constant across many updates. Its physical location can change. AUTOSAR
Classic R19-11 specifies the block interface and constraints on how storage is managed. To learn
which bytes are programmed first, or which old copy can survive an interrupted update, inspect
the actual record format and recovery algorithm.

##### Three different ways to count space

| Unit | Useful question |
|---|---|
| Logical block | How many data bytes does the client supply to `Fee_Write`? |
| Virtual page | How much space does the block occupy in the configured numbering scheme? |
| Physical page or sector | What can the flash driver program or erase in one aligned range? |

The R19-11 paging scheme allocates whole virtual pages. The configured virtual page size must be
an integer multiple of the physical page size. Management data and spare space also consume
capacity. Multiplying a block number by a page size alone cannot locate a current record. In this
scheme the next free block number depends on the length of the block before it.

Endurance matters for the management information too. When a physical cell cannot sustain the
configured update count, Fee must spread the writes. A frequently rewritten index can wear out
even when the payloads are well distributed. Immediate data adds a preparation problem. Fee must
be able to write it without erasing first and without delay from its own housekeeping
(`SWS_Fee_00009`). `Fee_EraseImmediateBlock` lets NvM prepare the space in advance.

##### Read the result before trusting the buffer

`Fee_Write` takes a complete configured block. `Fee_Read` can request a smaller range. Both
may accept a job before the flash work finishes. In a polling design, check `Fee_GetJobResult`.
An explicit invalidation can produce `MEMIF_BLOCK_INVALID` on a later read. If Fee cannot
find the requested block or detects inconsistent data, it reports `MEMIF_BLOCK_INCONSISTENT`
(`SWS_Fee_00023`). In that case, discard the buffer and follow the recovery policy. To detect an
interrupted write, Fee marks a block as corrupted when the write starts and clears the mark when it
ends successfully (`SWS_Fee_00153`, `SWS_Fee_00154`). Invalidation is a separate, deliberate mark.

#### 2. In the Reference Package

In the reference package, `_neoout/Fee_Prv_Cfg.h` enables `neo_FeeFs3`. Follow the generated
`Fee_Write` wrapper in `_neoout/Fee.c` to `Mem/Fee/Fee_Order.c`. The order code obtains block
information and submits a job through `Fee_Prv_JobPut` in `Fee_Job.c`. The processing path in
`Fee_Proc.c` uses the file system interface in `Fee_Prv_FsIf.h`.

Block numbers and sizes in this note are **invented**. For the shutdown example, the generated Fee
definitions give block number **85**. The matching entry in `_neoout/neo_FeeFs3_Prv_Cfg.c` has a
length of 12 bytes. Follow the block and row
operations in `Mem/neo_FeeFs3` to `Fee_Medium.c`. The library helpers connect to the flash driver.
Block data goes through another write function of the flash driver. `Fls_Write` itself serves only
the calls that overwrite a row area with a fill pattern, so a breakpoint on it misses the payload.

##### Two sections instead of a growing log

`neo_FeeFs3` splits its logical space into two equal **sections**, and each block has a place in both:

```mermaid
flowchart TB
    W["Write block 85"] --> S{"Same data already stored?"}
    S -->|Yes| K["Program nothing"]
    S -->|No| P["Program the data in the section<br/>that does not hold the current copy"]
    P --> H["Update the block headers<br/>to name the new section"]
    H --> C["The new copy is current"]
    R["Read block 85"] --> L["The block header names<br/>the current section"]
    L --> O["Return the data and the job result"]
    classDef ecu fill:#d9f2d9,color:#193c2c
    class W,S,K,P,H,C,R,L,O ecu
```
*An ordinary write goes to the other section. The header is written last and makes the new copy current.*

The order of the two steps matters. As long as the header is not updated, the block still has its
previous content, and this content was not touched. The file system never requests a flash erase.
To spread wear, it moves rows to other physical rows after a configured amount of programming.

##### What a job result can prove
This part holds for flash EEPROM emulation in general. The standard asks Fee to check the
consistency of a block before it reports the end of a read (`SWS_Fee_00023`). *Consistent* means that
the record is complete and undamaged. It does not mean that the record is the newest one: a save
that never finished leaves no trace in an older, complete record. If the age of a value matters, its
owner can store a counter or a time next to it and compare.

##### Numbers that differ from the general scheme

| Topic | R19-11 scheme | Reference package |
|---|---|---|
| Block numbers | Follow the virtual pages a block occupies | Count up from 0, whatever the length. The number is an index into the generated table. |
| Block number 0 | Not allowed (`SWS_Fee_00006`) | In use |


The generated configuration gives the number of blocks, the number of rows and the row size. Take an
invented project with 120 blocks, numbered 0 to 119, and 50 rows of 2,048 physical bytes. A 24-byte
header and a 24-byte footer leave 2,000 logical bytes per row. All rows together hold
$50 \times 2{,}000 = 100{,}000$ logical bytes, which gives 50,000 bytes per section.

#### 3. Worked Example

Consider a separate training layout with 16-byte virtual pages, a 37-byte payload and no dataset
or redundant-copy index bits. Two pages hold only 32 bytes. Three pages provide 48 bytes and
leave 11 unused bytes in the last page. If the block starts at number 40, it occupies positions
40, 41 and 42. The next available number is 43.

Now take block 85 and an ordinary save. The old value is 40,000 and the new one is 46,000. Follow the three points in time at which power can fail:

| Power fails | Section A | Section B | Header names | Value at the next start |
|---|---|---|---|---|
| before the write | 40,000 | older data | A | 40,000 |
| while the data is programmed | 40,000 | incomplete | A | 40,000 |
| after the header update | 40,000 | 46,000 | B | 46,000 |

There is no moment at which the block has no complete copy. In the first two rows the save is lost,
and the block still holds a complete value. To prove that a save arrived, compare the value with the
one that should have been saved. The job result of the read alone cannot show it.

#### 4. Elsewhere

With a dedicated EEPROM, Ea exposes the logical block operations. It can use the EEPROM driver's
addressing and write capabilities. Recheck the device's endurance and power-loss behavior before
transferring assumptions about flash record reclamation.

**Related**
- [03 · Memory abstraction interface](03_memory_abstraction_interface.md)
- [05 · Flash driver](05_flash_driver.md)
- [Memory stack package atlas](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/14_Memory-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
