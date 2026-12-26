---
id: ecu-bsw-memory-stack-n-05-flash-emulation-and-file-system-layers
title: Flash emulation and file system layers
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.1, 7.1.3, 7.1.5, 8.3.2, 8.3.4" }
  code:
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Blk.c" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Loc.c" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Toc.c" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Cha.c" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Row.c" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Cch.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Medium.c" }
    - { package: Mem, path: "Mem/neo_FeeFs2" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS" }
    - { package: configuration_output, path: "_neoout/Fee_Prv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_FeeFs3_Prv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_FeeFs3_Prv_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Flash emulation and file system layers

### Cue Column
- Which layers turn "write block 100" into flash pages?
- How do you calculate how full a section is?
- What does the second section hold for a normal block, and what for a double-storage block?
- When does the file system move a row, and when does it clean up a section?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    FEE["Fee job handling"] --> BLK["Blk · read, write, invalidate one block"]
    FEE --> LOC["Loc · maintenance and clean-up"]
    BLK --> TOC["Toc · section and block headers"]
    LOC --> TOC
    TOC --> CHA["Cha · logical byte range to rows"]
    BLK --> CHA
    CHA --> ROW["Row · physical rows and wear"]
    ROW --> MED["Fee_Medium.c"] --> FLS["Fls"]
    CCH[("Cch · RAM cache<br/>row map and header index")] -.- TOC
    CCH -.- ROW
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef mcal fill:#ffd6d6,color:#512321
    class FEE,BLK,LOC,TOC,CHA,ROW,MED,CCH ecu
    class FLS mcal
```
*Each box from Blk to Cch is one source file of `neo_FeeFs3`. The names are the endings of the file names.*

Fee gives its clients numbered blocks and hides where the data lies in flash. The general note
[flash EEPROM emulation](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/04_flash_eeprom_emulation.md)
explains the design of this file system: two sections with a copy of the headers, the header written
last, and rows that move to spread wear. This note opens the layers.

#### 2. In the Reference Package

The standard says *what* Fee must do and leaves the layout in flash open. So `Mem/Fee` holds the
common part, and the layout is in an exchangeable **file system**. Two are in the source tree.
`neo_FeeFs2` works with a file allocation table. This note describes `neo_FeeFs3`, the design with two
sections. The configuration selects one of them ([note 01](01_memory_package_tour.md)).

##### What each layer knows

| Layer | Works with | Does not know |
|---|---|---|
| Blk | Block number, data, checksum | Rows |
| Loc | Used and obsolete space in a section | Who owns a block |
| Toc | Section header and block headers | The meaning of the data |
| Cha | A continuous range of logical bytes | Where the rows lie |
| Row | Physical rows with header and footer | Blocks |
| Cch | RAM copies of the row map and of the header positions | It only stores |

The two caches explain the RAM size and the speed. One entry per row says where each logical row is
in flash. One entry per block says where its header is. A read needs no search in flash.

At startup, the row layer scans all rows and rebuilds the map. If two rows claim the same logical
place, the higher sequence counter wins. That is how it recovers from a reset during a row move.

##### Inside one section

Headers grow upwards from the start and data grows downwards from the end. The free space is in the
middle. An empty header marks the end of the list. The size follows from the block list. The invented
project of [note 02](02_nv_block_configuration.md) has 120 Fee blocks and pages of 8 bytes:

| Part | Bytes (invented) |
|---|---|
| Section header | 24 |
| 120 block headers of 8 bytes | 960 |
| One empty header as end marker | 8 |
| Data of all blocks, with checksum, rounded up to whole pages | 19,008 |
| **Sum** | **20,000** |

With a section of 50,000 bytes, all blocks together fill $20{,}000 / 50{,}000 = 40\%$. The free part is not
wasted. It lets a block with a new length find a place before the old data is cleaned up.

##### Normal and double storage

Every block has a place in both sections. The block header is always written to **both** sections. It
names the section with the newest data. The double-storage flag only changes where the *data* goes:

| | Normal block | Double-storage block |
|---|---|---|
| One write programs the data in | The section that does not hold the newest copy | Both sections, one after the other |
| The other section then holds | The previous version | The same version |
| A damaged newest copy | The read falls back to **older** data | The read falls back to **current** data |
| Cost of one write | 1 × data, 2 × header | 2 × data, 2 × header |

Double storage costs twice the data at each write. A project therefore uses it for data that must survive
the loss of one copy, and that does not change often. Maintenance can renew a missing second copy. Each
client of Fee asks for it for its own blocks (note 04).

##### Two different clean-up jobs

**Row move, against wear.** The row layer counts programmed bytes. When a configured limit is reached, it
moves the oldest row before the next program job. The layer also shifts the start page inside a row, so
that small blocks do not always hit the same pages.

The counter lies in RAM, so a design must decide with which value it begins after a start. If it began
at 0 each time, an ECU with short driving cycles might never reach the limit, and the rows would never move. A
start value close to the limit avoids this. The start of the ECU then takes part in the rotation.

**Defragmentation, against lost space.** After a software update, some stored blocks may no longer
exist or may have a new length. Their headers are obsolete. The Loc layer moves the remaining blocks
together, maintains them, and overwrites the unused area. Without obsolete headers this job has
nothing to do, so it is rare in normal use.

> [!NOTE]
> Fee and Fls each have a slow and a fast mode. In this file system, row moves and the check "same data,
> program nothing" belong to the slow mode of **Fee**. The mode of Fls is about its own read and write
> limits. Do not mix up the two when you read the code.

#### 3. Worked Example

Block 30 of the invented project holds run-time statistics with 300 bytes. What does one changed save
program?

1. Data plus checksum: 300 + 2 = 302 bytes. Rounded up to pages of 8 bytes this is 304 bytes, or 38 pages.
2. The header has 8 bytes, one page. It is written after the data and makes the new copy valid. Both
   sections get it, so this adds 2 pages.
3. Together: 40 pages, or 320 bytes.

As a double-storage block it would be $2 \times 38 + 2 = 78$ pages, or 624 bytes.

When does a row move? Assume an invented limit of 10,000 bytes and one save at every shutdown:

- The counter starts at 0 and survives the shutdown: $10{,}000 / 320 = 31.25$. The limit is reached with
  the 32nd save, so a row moves after about 32 driving cycles.
- The counter starts at 0 after each reset: it never gets beyond 320 bytes. No row ever moves.
- The counter starts at the limit: a row moves in every driving cycle that saves something.

For blocks saved at shutdown, **the start value matters more than the amount of data**.

(The calculation does not count row headers or the pages of a moved row.)

#### 4. Elsewhere

The classic Fee design for flash with large erase sectors appends each new version to a log
and copies the living blocks to a fresh sector when the old one is full. There the free
space is used up by every write, and the copy step can take long. A two-section design needs more
flash per block but has short and regular write times. Ask first which design you have before you
estimate lifetime.

**Related**
- [04 · Read all, write all](04_read_all_write_all.md)
- [06 · Flash driver variants](06_flash_driver_variants.md)
- [07 · Memory diagnosis and backup](07_memory_diagnosis_and_backup.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
