---
id: ecu-bsw-memory-stack-n-07-memory-diagnosis-and-backup
title: Memory diagnosis and backup
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.3.5, 7.3.5.1, 7.3.5.2, 7.3.5.5" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.3" }
  code:
    - { package: Mem, path: "Mem/neo_MemDiag/neo_MemDiag_CallBack.c" }
    - { package: Mem, path: "Mem/neo_MemDiag/neo_MemDiag_Proc.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Pers.c" }
    - { package: Mem, path: "Mem/neo_MemBckp" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_MemBckp_Cfg.h" }
status: draft
---

# Cornell Notes

## Topic: Memory diagnosis and backup

### Cue Column
- How does a failed NV job become a diagnostic event?
- Which blocks take part in the evaluation of read errors?
- Why must the memory errors be saved after WriteAll?
- How can the ECU predict the lifetime of its flash?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    NVM["NvM · result of every job"] --> CB["neo_MemDiag<br/>observer"]
    EEP["Legacy adapter · its results"] --> CB
    CB --> ST[("Error status in RAM")]
    ST -->|"100 ms process"| DEM["Dem<br/>read event · write event"]
    ST -->|"shutdown"| BLK["NvM block 40"]
    BLK -->|"startup"| ST
    classDef svc fill:#e6d9ff,color:#302448
    class NVM,EEP,CB,ST,DEM,BLK svc
```
*Results are collected in a callback, reported by a slow process and kept over the shutdown.*

A memory stack can fail quietly: the block gets its defaults and the ECU works, but learned values
are gone. Diagnosis makes this visible. R19-11 lets NvM report extended production errors
such as a failed integrity check, a failed request or a loss of redundancy (section 7.3.5).

#### 2. In the Reference Package

The package has three functions around the health of the memory. Two are active and one is only in the
source tree.

| Function | Question it answers | Active? |
|---|---|---|
| `neo_MemDiag` | Did a read or a write fail? | Yes |
| Statistics in NvM and Fee | How much is written, and how long will the flash last? | Yes |
| `neo_MemBckp` | Can all blocks be saved and restored as a set? | No |

##### `neo_MemDiag`: from result to event

NvM calls an observer function for every finished job. It is configured once for all blocks. The
observer sorts the results:

| Request result | Meaning for the diagnosis |
|---|---|
| `NVM_REQ_OK` | Success |
| `NVM_REQ_NOT_OK`, `NVM_REQ_INTEGRITY_FAILED`, `NVM_REQ_REDUNDANCY_FAILED`, `NVM_REQ_RESTORED_FROM_ROM` | Failure |
| All other results | Ignored |

**Writes** are evaluated for every block. Invalidate and erase count as writes.

**Reads** are evaluated only for blocks that must always exist after the first initialization. The code
recognizes them by two flags: first initialization *and* initialization at a layout change. In today's
configuration only **one** of the 78 NvM blocks has both. The reason for this rule is plain: a block
that was never written also returns an error, and that is no defect.

The module records read errors of single-storage and double-storage blocks in separate flags. The read
event uses the flags for double storage. The one NvM block has single storage, so the event is fed by
the legacy adapter. Of its 61 double-storage blocks, 55 take part. They have a value for the first
initialization and one for a layout change.

The 100 ms process waits 10 cycles after startup, then reports two events to Dem, one for reads and
one for writes. It stops reporting while the shutdown is being prepared.

##### Keeping the errors

Some errors happen during WriteAll itself. Then it is too late to save a new Dem entry with the same
WriteAll. So the module has its own NvM block, number 40:

- **Shutdown:** the callout stores the block after WriteAll with a direct `NvM_WriteBlock`. The block
  does not have the WriteAll flag.
- **Startup:** ReadAll loads it. The module merges the stored errors into its status and clears the
  RAM copy.

The event then appears in the next driving cycle.

##### Statistics

NvM and Fee count different things:

| | NvM write monitor | Fee statistics |
|---|---|---|
| Counts | Write jobs, per driving cycle and in total | Bytes really programmed, rounded to pages |
| A save of unchanged data | Counted | Not counted, because nothing is programmed |
| Stored in | The last NvM block | The one Fee block that belongs to Fee |
| Helps to find | A component that writes too often | The wear of the flash |

Fee divides the programmed bytes by the number of driving cycles and compares the result with the
specified endurance of the device. The result is a **predicted number of driving cycles**. The
calculation assumes an even spread of the writes, which is the job of the row rotation (note 05).
Fee calculates it only on request, and no caller outside Fee was found in this image.

##### `neo_MemBckp`: backup in the source tree

All 17 objects of this module are empty, because its enable switch is `FALSE`. The idea is
still useful to know. A backup job erases a separate area, writes a start marker, copies the blocks and
finishes with an information record that is protected by a cryptographic checksum. The end
marker comes last. A restore first checks the markers and the checksum, then compares the
configuration, and only then writes the blocks. The principle is the same as in the file system: **the
mark that makes the copy valid is written last**.

#### 3. Worked Example

Invented numbers: the specified endurance is 100,000 cycles and the device has 400,000 bytes. After 1,000 driving
cycles, Fee has counted 100,000,000 programmed bytes. How long will the flash last?

1. Average per driving cycle: $100{,}000{,}000 / 1{,}000 = 100{,}000$ bytes.
2. Total amount the device can take: $100{,}000 \times 400{,}000 = 40{,}000{,}000{,}000$ bytes.
3. Predicted life: $40{,}000{,}000{,}000 / 100{,}000 = 400{,}000$ driving cycles.

With 10 driving cycles per day this is about 110 years. Now one component has an error and saves 384
*changed* bytes every second in an 8-hour cycle. Each save programs 432 bytes (note 05), so
$28{,}800 \times 432 = 12{,}441{,}600$ bytes per cycle are added. The pages of moved rows are not counted
here. If this continues, the prediction falls towards
$40{,}000{,}000{,}000 / 12{,}541{,}600 \approx 3{,}189$ cycles. The Fee number shows *that* something
is wrong. The write monitor, with its maximum per cycle and its last block, helps to find *who*.

#### 4. Elsewhere

A project without such a module maps the extended production errors of NvM directly to Dem events, one
per block and error type. This gives more detail, but every block needs its own events. Whatever the
project uses, ask one question first: *which failures are not reported?*

**Related**
- [04 · Read all, write all](04_read_all_write_all.md)
- [05 · Flash emulation and file system layers](05_flash_emulation_and_file_system_layers.md)
- [Trap logging](../../../08_Startup-and-Shutdown/01_learning/12_trap_logging.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
