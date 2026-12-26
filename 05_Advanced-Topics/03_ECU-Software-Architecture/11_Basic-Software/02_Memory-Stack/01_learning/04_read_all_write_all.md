---
id: ecu-bsw-memory-stack-n-04-read-all-write-all
title: Read all write all
kind: flow
packages: [Mem, NeoESM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.2.2.1, 7.2.2.2, 7.2.2.16, 8.1.3.3.1, 8.1.3.3.2, 8.1.3.3.5" }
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
status: reviewed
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
| ReadAll | It has the ReadAll flag |
| WriteAll | It has the WriteAll flag, it is not write-protected, **and** its RAM block is valid and changed |

A block that nobody touched is skipped and gets the result `NVM_REQ_BLOCK_SKIPPED`. There is one
exception: the write-monitor block (note 07) is written at every WriteAll. It comes after the other user
blocks, so that it can include their counts.

"Changed" is a flag, not a comparison. `NvM_SetRamBlockStatus` sets it. If the owner
modifies the RAM and forgets this call, WriteAll skips the block and the new value is lost.

##### The configuration id

Block 1 stores a number that identifies the memory layout. ReadAll compares it with the compiled
value. What follows depends on two parameters: dynamic configuration for the whole NvM, and
"resistant to changed software" for each block.

| Id is different and … | Block is resistant | Block is not resistant |
|---|---|---|
| Dynamic configuration is off (`SWS_NvM_00248`) | Loaded normally | Loaded normally |
| Dynamic configuration is on (`SWS_NvM_00674`, `SWS_NvM_00249`) | Loaded normally | Gets its defaults, whatever is stored |

The package adds a vendor step after ReadAll. A **follow-up request** can rewrite the blocks that are marked
for a layout change, and it stores the new configuration id.

So a changed configuration id does not always reset the memory. The name of a flag alone does not tell you
what happens. Look up both parameters in the project before you rely on a reset.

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
| Shutdown | Loops until NvM and MemIf are both idle. |

The same call to `NvM_WriteBlock` can therefore be refused, return at once or block for the whole
flash operation. The phase decides.

##### First initialization

`NvM_FirstInitAll` is a standard service (8.1.3.3.5). It handles all blocks that have its flag. A native
or redundant block with a default gets that default written. Any other block is invalidated. The
standard leaves open who calls it. A typical moment is the first start after production, or a request to
set the ECU back to its first state. The legacy adapter has a list of its own, so a project must take care that
both lists are reset together.

##### The shutdown order

The shutdown callout in `_neoout/EcuM_Cfg_Shutdown.c` does more than WriteAll:

![Storage steps in the shutdown callout](assets/04_read_all_write_all-shutdown-order.svg)

*WriteAll is the second of four main storage steps in this callout. Memory errors and flash statistics
are saved after it, so they can include what happened during WriteAll.*

1. **Legacy adapter:** its order queue is worked off, then the phase changes to shutdown.
2. **`NvM_WriteAll`:** changed blocks, the write monitor, the configuration id if needed, maintenance.
   The adapter's own remaining blocks follow, with a maintenance run over its double-storage blocks.
3. **`neo_MemDiag`:** stores the memory errors with a direct `NvM_WriteBlock`.
4. **Fee:** queues a job for its own statistics (note 07).

The order follows one rule: **who records the result of a step must come after this step**. A second rule
holds for every shutdown: each queued job must be finished before the power goes off. In the shutdown
phase, the adapters therefore run the main functions inside the call until the memory is idle.

#### 3. Worked Example

An ECU shuts down with this state. The blocks belong to the invented project in
[note 02](02_nv_block_configuration.md), where the write monitor is the last block, 39. Which blocks does
WriteAll write?

| Block | WriteAll flag | RAM valid | Changed | Written? |
|---|---|---|---|---|
| 1 · configuration id | Yes | Yes | No | No |
| 10 · shutdown information | Yes | Yes | Yes, marked by EcuM | **Yes** |
| 20 · one setting with a default | Yes | Yes | No | No |
| 25 · error log | No | Yes | Yes | No |
| 30 · run-time statistics | Yes | Yes | Yes | **Yes** |
| 39 · write monitor | Yes | Yes | No | **Yes, always** |

Three blocks are written, in the order 10, 30, 39. Block 25 is not lost if its owner stores it with
`NvM_WriteBlock`.

Block 10 also shows why the order inside the callout matters. The callout puts the measured shutdown time
into the RAM block *before* it calls `NvM_WriteAll`. The other way round, the block would be saved without
this new time.

Now supply is lost during block 30. Block 10 has its new value. Blocks 30 and 39 keep the value from
the previous shutdown. The set is mixed, but each block is complete. NvM gives no guarantee across
blocks. If two values must match, put them in one block.

#### 4. Elsewhere

In a stack without an adapter, EcuM or BswM requests WriteAll and calls the main functions until a
callback reports the end. The work then runs in scheduled tasks, so these tasks must stay active until the
save is complete. A stack without a vendor follow-up handles the configuration id inside ReadAll and WriteAll only.

**Related**
- [03 · NV jobs, one function per file](03_nv_jobs_one_function_per_file.md)
- [07 · Memory diagnosis and backup](07_memory_diagnosis_and_backup.md)
- [Shutdown and after-run](../../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
