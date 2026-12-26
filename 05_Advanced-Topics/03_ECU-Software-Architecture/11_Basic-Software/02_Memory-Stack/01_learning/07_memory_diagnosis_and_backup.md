---
id: ecu-bsw-memory-stack-n-07-memory-diagnosis-and-backup
title: Memory diagnosis and backup
kind: concept
packages: [Mem]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.4.5, 7.3.5, 7.3.5.1, 7.3.5.2, 7.3.5.3, 7.3.5.4, 7.3.5.5, 8.1.3.3.1" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.3" }
  code:
    - { package: Mem, path: "Mem/neo_MemDiag" }
    - { package: Mem, path: "Mem/Fee/Fee_Pers.c" }
    - { package: Mem, path: "Mem/neo_MemBckp" }
status: reviewed
---

# Cornell Notes

## Topic: Memory diagnosis and backup

### Cue Column
- How does a failed NV job become a diagnostic event?
- Why is a failed read of a never written block no defect?
- Why must the memory errors be saved after WriteAll?
- How can the ECU predict the lifetime of its flash?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    NVM["NvM · result of every job"] --> CB["neo_MemDiag<br/>observer"]
    EEP["Legacy adapter · its results"] --> CB
    CB --> ST[("Error status in RAM")]
    ST -->|"slow periodic process"| DEM["Dem<br/>memory events"]
    ST -->|"shutdown"| BLK["Own NvM block"]
    BLK -->|"startup"| ST
    classDef svc fill:#e6d9ff,color:#302448
    class NVM,EEP,CB,ST,DEM,BLK svc
```
*Results are collected in a callback, reported by a slow process and kept over the shutdown.*

A memory stack can fail quietly: the block gets its defaults and the ECU works, but learned values
are gone. Diagnosis makes this visible. R19-11 lets NvM report extended production errors
such as a failed integrity check, a failed request or a loss of redundancy (section 7.3.5).

#### 2. In the Reference Package

The package has three building blocks around the health of the memory. A project chooses and configures
them.

| Building block | Question it answers |
|---|---|
| `neo_MemDiag` | Did a read or a write fail? |
| Statistics in NvM and Fee | How much is written, and how long will the flash last? |
| `neo_MemBckp` | Can blocks be saved and restored as a set? |

##### `neo_MemDiag`: from result to event

A memory diagnosis module is an **observer**. The memory stack calls it when a job is finished and
passes the block and the result. The observer does no memory work of its own. It sorts results:

| Request result | General meaning for a diagnosis |
|---|---|
| `NVM_REQ_OK` | Success |
| `NVM_REQ_NOT_OK` | The request failed in a lower layer |
| `NVM_REQ_INTEGRITY_FAILED` | The stored data is missing or damaged |
| `NVM_REQ_REDUNDANCY_FAILED` | One of two copies is lost, the data is still there |
| `NVM_REQ_RESTORED_FROM_ROM` | The ECU works with a default and not with the saved value |
| Skipped, canceled or invalidated on purpose | No statement about the health of the memory |

**A failed read is not always a defect.** A block that was never written has no data in flash, so the read
fails too. This happens in every new ECU, and after an update that adds a block. A diagnosis needs a rule
to tell the two cases apart. There are three common ways:

- Judge only blocks that must exist, because an earlier step has written them for sure.
- Write all blocks once at the end of production, and start to judge after that.
- Let the owner of the block judge, because it knows if the block was ever saved.

A failed **write** needs no such rule. The data was there and should have been stored.

The observer runs inside the memory job, so it must be short. It only sets a status in RAM. A slow
periodic process reads the status and reports it to Dem as failed or passed. Dem then does the usual
work: debouncing, fault memory, reaction ([Fault management](../../09_Fault-Management/README.md)).

##### Keeping the errors

Some errors happen during WriteAll itself. Then it is too late to save a new Dem entry with the same
WriteAll. The module solves this with an NvM block of its own:

1. **Shutdown:** WriteAll runs. The observer collects the errors in RAM.
2. **After WriteAll:** the shutdown callout stores the status with a direct `NvM_WriteBlock` (note 04).
3. **Next startup:** ReadAll loads the block. The module merges the stored errors into its status.
4. **Normal run:** the periodic process reports the event to Dem.

The event then belongs to the next driving cycle, although the error is older. Keep this in mind when you
compare the time of an entry with a measurement.

##### Statistics

NvM and Fee count different things:

| | NvM write monitor | Fee statistics |
|---|---|---|
| Counts | Write jobs, per driving cycle and in total | Bytes really programmed, rounded to pages |
| A save of unchanged data | Counted | Not counted, because nothing is programmed |
| Stored in | An NvM block that WriteAll saves last | A Fee block that belongs to Fee itself |
| Helps to find | A component that writes too often | The wear of the flash |

The two views need each other. NvM knows the client but not the flash. Fee knows the flash but only
sees block numbers.

A lifetime prediction divides the programmed bytes by the number of driving cycles. Then it compares the
result with the specified endurance of the device. The result is a **predicted number of driving
cycles**. The calculation assumes an even spread of the writes, which is the job of the row
rotation (note 05).

##### `neo_MemBckp`: how a backup is built

A backup copies many blocks into a separate area, for example before a risky change. The construction
follows the same idea as the file system: **the mark that makes the copy valid is written last**.

| Step | Backup | Restore |
|---|---|---|
| 1 | Clear the separate area | Check the markers |
| 2 | Write a start marker | Check the checksum over the copy |
| 3 | Copy the blocks | Compare the configuration of then and now |
| 4 | Write an information record with a checksum | Write the blocks back |
| 5 | Write the end marker | – |

If power fails during steps 1 to 4 of the backup, the end marker is missing and nobody uses the copy. The
restore changes nothing until all checks have passed. The comparison of the configuration is needed
because a block may have a new length after an update.

#### 3. Worked Example

Invented numbers: the specified endurance is 100,000 cycles and the device has 400,000 bytes. After 1,000 driving
cycles, Fee has counted 100,000,000 programmed bytes. How long will the flash last?

1. Average per driving cycle: $100{,}000{,}000 / 1{,}000 = 100{,}000$ bytes.
2. Total amount the device can take: $100{,}000 \times 400{,}000 = 40{,}000{,}000{,}000$ bytes.
3. Predicted life: $40{,}000{,}000{,}000 / 100{,}000 = 400{,}000$ driving cycles.

With 10 driving cycles per day this is about 110 years. Now one component has an error and saves 300
*changed* bytes every second in an 8-hour cycle. Each save programs 320 bytes (invented device of note 05), so
$28{,}800 \times 320 = 9{,}216{,}000$ bytes per cycle are added. The pages of moved rows are not counted
here. If this continues, the prediction falls towards
$40{,}000{,}000{,}000 / 9{,}316{,}000 \approx 4{,}294$ cycles. The Fee number shows *that* something
is wrong. The write monitor, with its counts per cycle, helps to find *who*.

#### 4. Elsewhere

A project without such a module maps the extended production errors of NvM directly to Dem events. The
standard defines five of them:

| Error (R19-11, 7.3.5) | Raised when |
|---|---|
| `NVM_E_INTEGRITY_FAILED` | The CRC of a read block does not match |
| `NVM_E_REQ_FAILED` | The lower layer rejects or fails a request, after all retries |
| `NVM_E_WRONG_BLOCK_ID` | The static block ID in flash belongs to another block |
| `NVM_E_VERIFY_FAILED` | Reading back after a write shows a difference |
| `NVM_E_LOSS_OF_REDUNDANCY` | The first copy of a redundant block cannot be used, the second can |

This needs no extra module, but it says nothing about wear, and an error at the very end of the
shutdown needs its own solution.

**Related**
- [04 · Read all, write all](04_read_all_write_all.md)
- [05 · Flash emulation and file system layers](05_flash_emulation_and_file_system_layers.md)
- [Trap logging](../../../08_Startup-and-Shutdown/01_learning/12_trap_logging.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
