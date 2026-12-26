---
id: ecu-bsw-memory-stack-n-02-nv-block-configuration
title: NV block configuration
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.2, 7.1.4.4, 7.1.4.5, 7.1.4.6, 7.2.2.16, 8.1.3.3.4, 8.1.3.3.5, 10.2.3" }
  code:
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Fee_Cfg_BlockDefines.h" }
    - { package: configuration_output, path: "_neoout/neo_FeeFs3_Prv_Cfg.c" }
    - { package: Mem, path: "Mem/NvM/NvM_Prv_BlockDescriptor_Types.h" }
status: reviewed
---

# Cornell Notes

## Topic: NV block configuration

### Cue Column
- Someone says an ECU has 120 NV blocks. What did they count?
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

##### Descriptors, blocks and Fee blocks

`_neoout/NvM_Cfg.c` holds the descriptor table. `_neoout/neo_FeeFs3_Prv_Cfg.c` holds the Fee table.
They count different things. The following project is **invented**. The later notes of this topic use it
again.

| Question | Count (invented) |
|---|---|
| Descriptors in the NvM table | 40 (IDs 0 to 39) |
| NvM blocks that store data | 39 (ID 0 only carries the result of ReadAll and WriteAll) |
| Fee blocks used by NvM | 50 |
| Fee blocks in total | 120 |

The step from 39 to 50 comes from one dataset block with 12 entries: 36 native + 2 redundant +
12 dataset entries = 50. The rest belongs to other clients of Fee:

| Owner | Fee blocks (invented) |
|---|---|
| NvM | 50 |
| Legacy EEPROM adapter | 69 |
| Fee itself, for its own statistics (note 07) | 1 |

So "120 NV blocks" is a Fee number. In this example, more than half of these blocks never appear in the
NvM configuration. Always ask which table was counted.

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

Every descriptor has a set of flags. Each one answers one question about the life of the block:

| Flag | Question | Effect |
|---|---|---|
| Select for ReadAll | Needed at startup? | Loaded by `NvM_ReadAll` |
| Select for WriteAll | Saved at shutdown? | Saved by `NvM_WriteAll` if it changed |
| Auto validation | Changed without a notice from the owner? | `NvM_ValidateAll` marks the block valid and changed |
| Select for first initialization | Reset for a new ECU? | Reset to defaults, or invalidated, by `NvM_FirstInitAll` |
| Resistant to changed software | Still useful after a layout change? | Decides if the block keeps its data when the configuration id changes |
| Initialize at layout change | To be renewed after a layout change? | Rewritten when the configuration id changes (vendor addition) |

Two rules help when reading such a table:

- **The number for ReadAll and the number for WriteAll do not have to match.** A block can be loaded at
  startup and still be missing in WriteAll. Its owner then writes it with `NvM_WriteBlock` at the moment
  of the event. An error log is a typical case.
- **"Resistant" is only one half of a decision.** In the standard the flag matters when dynamic
  configuration is switched on for the whole NvM and the configuration id differs (7.2.2.16). Read
  the global switch before the flag of the block.

Three more choices exist per block: a CRC, a write protection and default data. A project makes them from the
importance of the data. The general meaning is in the note on the
[NVRAM manager](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md). For a block
without default data, the owner must handle a failed read itself.

##### A few descriptors

These descriptors belong to the invented project:

| ID | Content | Bytes | ReadAll | WriteAll | Why |
|---|---|---|---|---|---|
| 1 | Configuration id, redundant | 2 | Yes | Yes | Defined by the standard |
| 10 | Shutdown information | 12 | Yes | Yes | Changes in every cycle |
| 20 | One setting with a default | 1 | Yes | Yes | Changes rarely |
| 25 | Error log | 40 | Yes | No | Written when an error occurs |
| 30 | Run-time statistics | 300 | Yes | Yes | Large, but not urgent |

#### 3. Worked Example

Three new NvM blocks are planned: a native block of 60 bytes, a redundant block of 10 bytes and a
dataset block with three entries of 20 bytes. What do they cost?

The layout is invented too: a flash page has 8 bytes. Each Fee block needs one header page. Its data has
a 2-byte checksum and is rounded up to whole pages.

| NvM block | Fee blocks | Data area | Headers |
|---|---|---|---|
| Native, 60 bytes | 1 | 60 + 2 = 62 → 64 | 8 |
| Redundant, 10 bytes | 1 | 10 + 2 = 12 → 16 | 8 |
| Dataset, 3 × 20 bytes | 3 | 3 × (22 → 24) = 72 | 24 |
| **Sum** | **5** | **152** | **40** |

The three blocks add three descriptors, five Fee blocks and $152 + 40 = 192$ bytes. The file system keeps two
sections, and the cost applies to each of them. The redundant block costs no extra space, because every
block already has a place in both sections. Note 05 shows what the double-storage flag changes.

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
