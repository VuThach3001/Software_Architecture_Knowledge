---
id: ecu-bsw-memory-stack-n-04-read-all-write-all
title: Read all write all
kind: flow
packages: [Mem, NeoESM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.2.2.1, 7.2.2.2, 8.1.3.3.1, 8.1.3.3.2, 8.1.3.3.5" }
  code:
    - { package: Mem, path: "Mem/NvM/NvM_ReadAll.c" }
    - { package: Mem, path: "Mem/NvM/NvM_WriteAll.c" }
    - { package: Mem, path: "Mem/NvM/NvM_ProcessMultiBlock.c" }
    - { package: Mem, path: "Mem/neo_NvmAdpr/neo_NvmAdpr.c" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_SycAdapt.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Pers.c" }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_Startup.c" }
    - { package: NeoESM, path: "NeoESM/EcuM/EcuM_ShutdownServices.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Shutdown.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
status: draft
---

# Cornell Notes

## Topic: Read all write all

### Cue Column
- In which order does ReadAll visit the blocks?
- Which blocks does WriteAll really write?
- What happens when the configuration id in flash is different?
- Which storage steps does the shutdown callout run before and after WriteAll?
- When does the adapter refuse a write of a single block?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C["Configuration id<br/>block 1"] --> U["User blocks<br/>2, 3, 4 …"]
    U --> W["Configuration id again<br/>only if a write is pending"]
    W --> F["Follow-up request"]
    F --> E["Final result<br/>on block 0"]
    classDef svc fill:#e6d9ff,color:#302448
    class C,U,W,F,E svc
```
*One multi-block request passes through fixed phases. ReadAll and WriteAll use the same code.*

`NvM_ReadAll` loads selected blocks at startup. `NvM_WriteAll` saves changed blocks at shutdown.
The standard visits blocks in ascending order (`SWS_NvM_00244`) and writes the configuration id as
the last block of WriteAll (`SWS_NvM_00733`). The general note
[NVRAM manager](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)
follows one block through a shutdown. This note looks at the whole set.

#### 2. In the Reference Package

##### Choosing the blocks

Both services first mark the participating blocks, then process the marked ones.

| Service | A block takes part when |
|---|---|
| ReadAll | It has the ReadAll flag: 58 blocks |
| WriteAll | It has the WriteAll flag, it is not write-protected, **and** its RAM block is valid and changed |

At most 23 blocks can take part in WriteAll. A block that nobody touched is skipped and gets the
result `NVM_REQ_BLOCK_SKIPPED`. There is one exception: the write-monitor block, the last
one in the table, is written at every WriteAll. It waits until the job queue is empty, so that it can
include the counts of the other blocks.

"Changed" is a flag, not a comparison. `NvM_SetRamBlockStatus` sets it. If the owner
modifies the RAM and forgets this call, WriteAll skips the block and the new value is lost.

##### The configuration id

Block 1 stores a number that identifies the memory layout. ReadAll compares it with the compiled
value.

| | R19-11, dynamic configuration off | Reference package |
|---|---|---|
| Id is different | The mismatch is ignored (`SWS_NvM_00248`) | The blocks are loaded normally. Then a **follow-up request** runs. |
| What the follow-up does | Does not exist | Writes one marked block and the new configuration id |
| Blocks that are not "resistant" | Stay as they are | Stay as they are. The clean-up code is not compiled. |

So changing the configuration id does not reset the memory of this ECU. The name of the flag
suggests more than the configuration delivers.

##### After WriteAll: maintenance

WriteAll also has a follow-up. It asks Fee to **maintain** each redundant block, which means: check
both copies and repair a damaged one. The result of WriteAll is published only after this step. The
standard asks for repaired redundancy as part of WriteAll (`SWS_NvM_00474`).

The combined result on block 0 is `NVM_REQ_NOT_OK` if any block ended with a failure, an integrity
error **or restored defaults**. After ReadAll on a new ECU this result is expected. Read the
result of the single block before you call it an error.

##### The adapter and the phases of the ECU

`neo_NvmAdpr` wraps the NvM services. It knows the phase of the ECU and behaves differently in each:

| Phase | After placing a request |
|---|---|
| Initialization | Loops over the main functions until NvM is idle. The call is synchronous. A write, invalidate or erase of a single block is rejected with `E_NOT_OK`, unless writing is allowed for this phase. |
| Normal operation | Returns immediately. The background task does the work. |
| Shutdown | Loops until NvM and MemIf are both idle. It serves the watchdog in the loop and uses a longer watchdog limit. |

The same call to `NvM_WriteBlock` can therefore be refused, return at once or block for the whole
flash operation. The phase decides.

##### First initialization

`NvM_FirstInitAll` is a standard service. It resets all blocks that have its flag, here 15. A native
or redundant block with a default gets that default written. Any other block is invalidated. The
package registers this service as the default-value callback of one block of the legacy adapter. When
that block has to be initialized, the marked NvM blocks are reset with it.

##### The shutdown order

The shutdown callout in `_neoout/EcuM_Cfg_Shutdown.c` does more than WriteAll:

![Storage steps in the shutdown callout](assets/04_read_all_write_all-shutdown-order.svg)

*WriteAll is the second of four main storage steps in this callout. Memory errors and flash statistics
are saved after it, so they can include what happened during WriteAll.*

1. **Legacy adapter:** its order queue is worked off, then the phase changes to shutdown.
2. **`NvM_WriteAll`:** changed blocks, the write monitor, the configuration id if needed, maintenance.
   The adapter's own remaining blocks follow, with a maintenance run over its double-storage blocks.
3. **`neo_MemDiag`:** stores the memory errors with a direct `NvM_WriteBlock`.
4. **Fee:** queues a job for its own statistics (note 07). This call does not loop.

Other modules write NvM blocks of their own between steps 2 and 3 and after step 4. The late write
also finishes the statistics job: the adapter loops until MemIf is idle, and Fee serves its internal
job first.

The next callout switches the power off. Before that, it calls an after-run function that can request
one more adapter write. This write is completed too. In the shutdown phase the adapter runs
the Fee and Fls main functions inside the call until the order is finished.

#### 3. Worked Example

An ECU shuts down with this state. Which blocks does WriteAll write?

| Block | WriteAll flag | RAM valid | Changed | Written? |
|---|---|---|---|---|
| 1 · configuration id | Yes | Yes | No | No |
| 3 · one byte with default | Yes | Yes | No | No |
| 11 · shutdown information | Yes | Yes | Yes, marked by EcuM | **Yes** |
| 40 · stored memory errors | No | Yes | Yes | No |
| 42 · response times | Yes | Yes | Yes | **Yes** |
| 78 · write monitor | Yes | Yes | No | **Yes, always** |

Three blocks are written, in the order 11, 42, 78. Block 40 is not lost: step 3 of the
callout stores it.

EcuM marks block 11 several times: after ReadAll has loaded it, when a shutdown target or cause is
selected, and in the callout. The callout puts the measured shutdown time into the RAM block *before*
it calls `NvM_WriteAll`. The other way round, the block would be saved without this new time.

Now supply is lost during block 42. Block 11 has its new value. Blocks 42 and 78 keep the value from
the previous shutdown. The set is mixed, but each block is complete. NvM gives no guarantee across
blocks. If two values must match, put them in one block.

#### 4. Elsewhere

In a stack without an adapter, EcuM or BswM requests WriteAll and calls the main functions until a
callback reports the end. With dynamic configuration switched on, a new configuration id
loads defaults for all non-resistant blocks. Check this switch before you reuse a statement from this
note in another project.

**Related**
- [03 · NV jobs, one function per file](03_nv_jobs_one_function_per_file.md)
- [07 · Memory diagnosis and backup](07_memory_diagnosis_and_backup.md)
- [Shutdown and after-run](../../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
