---
id: ecu-bsw-memory-stack-n-02-nv-block-configuration
title: NV block configuration
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.2, 7.1.4.5, 7.1.4.6, 8.1.3.3.4, 8.1.3.3.5, 10.2.3" }
  code:
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Fee_Cfg_BlockDefines.h" }
    - { package: configuration_output, path: "_neoout/neo_FeeFs3_Prv_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_EepAdaptDGS_Report.txt" }
    - { package: Mem, path: "Mem/NvM/NvM_Prv_BlockDescriptor_Types.h" }
status: draft
---

# Cornell Notes

## Topic: NV block configuration

### Cue Column
- Someone says the package has 345 NV blocks. What did they count?
- How does an NvM block ID become a Fee block number?
- Where are the two copies of a redundant block?
- Which flags decide what happens at startup and at shutdown?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    D["NvM block descriptor<br/>length · type · RAM · ROM · flags"] -->|"Fee block number"| F["Fee block entry<br/>persistent id · flags · length"]
    F -->|"persistent id"| H["Block header in flash"]
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    class D svc
    class F,H ecu
```
*Three numbers name the same data. Only the last one is stored in flash.*

A **block descriptor** tells NvM how long a block is, where its RAM lies, which defaults it has and
when it is loaded and saved. The general note on the
[NVRAM manager](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)
explains the block types. In short: a **native** block has one NV block, a **redundant** block has
two copies, and a **dataset** block has several entries chosen by index.

In R19-11 the Fee block number is built from a base number and a data index. A few low bits select
the entry of a dataset or the copy of a redundant block (`SWS_NvM_00122`, `SWS_NvM_00343`).

#### 2. In the Reference Package

##### Four different counts

`_neoout/NvM_Cfg.c` holds the descriptor table. `_neoout/neo_FeeFs3_Prv_Cfg.c` holds the Fee table.
They count different things.

| Question | Count |
|---|---|
| Descriptors in the NvM table | 79 (IDs 0 to 78) |
| NvM blocks that store data | 78 (ID 0 only carries the result of ReadAll and WriteAll) |
| Fee blocks used by NvM | 131 |
| Fee blocks in total | 345 |

The 345 Fee blocks have three owners:

| Owner | Fee blocks |
|---|---|
| NvM | 131 |
| Legacy EEPROM adapter | 213 |
| Fee itself, for its own statistics (note 07) | 1 |

So "345 NV blocks" is a Fee number. Most of these blocks never appear in the NvM configuration.
The step from 78 to 131 comes from one dataset block with 54 entries: 73 native + 4 redundant +
54 dataset entries = 131.

##### Where the package leaves the standard scheme

| Topic | R19-11 | Reference package |
|---|---|---|
| Fee block number | Base number shifted left, plus data index | A generated index into the Fee table. The NvM descriptor stores the number directly. |
| Redundant block | Two NV blocks with two block numbers | **One** Fee block with a double-storage flag. Fee makes the second copy. |
| Identity in flash | Not specified | A 16-bit persistent id per Fee block. The table is sorted by it. |

The persistent id is important for updates. Fee numbers are only positions in a table, so they move
when a block is added. The persistent id is what the flash header stores. After a software update,
Fee finds old data by this id.

##### The flags

Every descriptor has a set of flags. These are the counts over the 79 descriptors:

| Flag | Blocks | Effect |
|---|---|---|
| Select for ReadAll | 58 | Loaded at startup |
| Resistant to changed software | 50 | Would survive a clean-up after a layout change |
| Auto validation | 24 | `NvM_ValidateAll` marks the block valid and changed |
| Select for WriteAll | 23 | Saved at shutdown if it changed |
| Select for first initialization | 15 | Reset to defaults, or invalidated, by the first-init service |
| Initialize at layout change | 1 | Rewritten when the configuration id changes (vendor addition) |

Three observations help when reading the table:

- **58 blocks are loaded but only 23 are saved by WriteAll.** The others are written with
  `NvM_WriteBlock` when their owner decides. The 24 trap-log blocks are the largest group.
- **The "resistant" flag has no effect here.** Dynamic configuration is switched off, and the code
  that would remove non-resistant blocks is not compiled.
- **No block uses an NvM CRC, a write protection or explicit synchronization.** Fee protects the data
  with its own CRC32 ([flash EEPROM emulation](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/04_flash_eeprom_emulation.md)).

21 blocks have a ROM default and one has an initialization callback. For the rest, a failed read
has no replacement value, so the owner must handle the error.

##### A few descriptors

| ID | Content | Bytes | ReadAll | WriteAll |
|---|---|---|---|---|
| 1 | Configuration id, redundant | 2 | Yes | Yes |
| 11 | Shutdown information of EcuM | 8 | Yes | Yes |
| 40 | Stored memory errors (note 07) | 8 | Yes | No |
| 42 | Response times measured by the OS | 384 | Yes | Yes |
| 43 | Extended reset history | 880 | No | No |
| 78 | NvM write monitor (note 07) | 32 | Yes | Yes |

#### 3. Worked Example

Three new NvM blocks are planned: a native block of 60 bytes, a redundant block of 10 bytes and a
dataset block with three entries of 20 bytes. What do they cost?

In `neo_FeeFs3`, each Fee block needs a 16-byte header. Its data has a 4-byte checksum and is
rounded up to 16 bytes.

| NvM block | Fee blocks | Data area | Headers |
|---|---|---|---|
| Native, 60 bytes | 1 | 60 + 4 = 64 → 64 | 16 |
| Redundant, 10 bytes | 1 | 10 + 4 = 14 → 16 | 16 |
| Dataset, 3 × 20 bytes | 3 | 3 × (24 → 32) = 96 | 48 |
| **Sum** | **5** | **176** | **80** |

The three blocks add three descriptors, five Fee blocks and 256 bytes. Fee keeps two sections, and
the cost applies to each of them. The redundant block costs no extra space, because every block
already has a place in both sections. Note 05 shows what the double-storage flag changes.

#### 4. Elsewhere

A stack that follows the base-number scheme needs no lookup table: you can compute the Fee number of
any entry by hand. The price is unused numbers, because every block reserves the full index
range. With explicit synchronization, the descriptor also names two copy callbacks, and the block
needs no permanent RAM.

**Related**
- [03 · NV jobs, one function per file](03_nv_jobs_one_function_per_file.md)
- [04 · Read all, write all](04_read_all_write_all.md)
- [Generated configuration code and reports](../../../03_Configuration-Process/01_learning/08_generated_configuration_code_and_reports.md)
- [Trap logging](../../../08_Startup-and-Shutdown/01_learning/12_trap_logging.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
