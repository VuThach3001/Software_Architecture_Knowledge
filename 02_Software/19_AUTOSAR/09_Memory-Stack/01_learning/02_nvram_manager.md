---
id: ar-memory-stack-n-02-nvram-manager
title: NVRAM manager
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.3, 7.1.4, 7.1.5, 7.2.2.1, 7.2.2.2, 7.2.2.4, 7.2.2.5, 7.2.2.7, 7.2.2.10, 7.2.2.11, 7.2.2.12, 7.2.2.14, 7.2.2.15.1, 7.2.2.15.5, 7.2.2.17, 7.2.2.20, 8.1.3.1.1, 8.1.3.1.5, 8.1.3.1.7, 8.1.3.2.2, 8.1.3.3.1, 8.1.3.3.2, 8.1.3.5" }
  code:
    - { package: configuration_output, path: "_neoout/NvM_Cfg_RequestQueue_Types.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg_RequestQueue.h" }
    - { package: Mem, path: "Mem/NvM/NvM_WriteBlock.c" }
    - { package: Mem, path: "Mem/NvM/NvM_ReadAll.c" }
    - { package: Mem, path: "Mem/NvM/NvM_WriteAll.c" }
    - { package: Mem, path: "Mem/NvM/NvM_Service.c" }
    - { package: Mem, path: "Mem/NvM/NvM_MainFunction.c" }
    - { package: Mem, path: "Mem/NvM/NvM_MainFunctionArbitrate.c" }
    - { package: Mem, path: "Mem/NvM/NvM_Job.c" }
    - { package: Mem, path: "Mem/NvM/NvM_JobQueue.c" }
    - { package: Mem, path: "Mem/neo_NvmAdpr/neo_NvmAdpr.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Shutdown.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: NVRAM manager

### Cue Column
- Which information stays in RAM even though the block represents persistent data?
- When may the caller reuse a write buffer?
- Which two results should you inspect after a multi-block request?
- Which two checks of stored data does the standard offer, and when does each one act?
- Who runs the NvM jobs while the operating system is not running?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant E as BswM
    participant N as NvM
    participant R as RAM owner
    E->>N: NvM_Init
    E->>N: NvM_ReadAll
    Note over E,N: Wait for the multi-block result
    R->>N: Check the result for this block
    Note over N,R: Use the data or apply the recovery policy
    R->>R: Update permanent RAM
    R->>N: NvM_SetRamBlockStatus with TRUE
    E->>N: NvM_WriteAll
    Note over E,N: Keep data stable and let scheduled work run
    E->>N: Check the multi-block result
```
*In the R19-11 model, the BSW Mode Manager (BswM) initializes NvM and requests startup and shutdown transfers. The RAM owner checks the individual result before using its block.*

The NVRAM Manager (NvM) owns the rules for preserving a logical group of bytes. Its block
descriptor brings together the length, storage policy, lower-layer mapping and participation in
startup and shutdown. An application can keep a permanent RAM block at a configured address.
Here **permanent** describes the address association during operation. The bytes can still be lost
when power disappears.

##### Four objects behind one block ID

| Object | Role during a save and restore |
|---|---|
| RAM block | Holds working data for the current execution. |
| NV block | Keeps a persistent representation in the storage device. |
| ROM block, if configured | Supplies default content for recovery. An initialization callback can do the same job. |
| Administrative block | Tracks management information such as the request result and RAM state. |

A **native** block uses one NV block. A **redundant** block uses two NV copies for recovery.
A **dataset** block lets a client select an entry by index, for example one of several parameter
sets. `NvM_ReadAll` does not load dataset blocks, because it cannot know which entry to use. Choosing redundancy to store two independent user profiles would give the copies the wrong
meaning. They represent the same logical data.

##### Follow a request to its result

For a single write with implicit synchronization, prepare the source first. A successful return
from `NvM_WriteBlock` admits the request. Keep the source stable while the job is pending.
A later scheduled step may still need those bytes. If the service rejects the request, diagnose
the rejection before waiting for a completion that belongs to a different request.

`NvM_GetErrorStatus` has two outputs to reason about. Its return code tells you whether
the query succeeded. On a successful query, inspect the result delivered through the output
parameter. For a multi-block request, use reserved ID **0** for the aggregate and the individual
block ID to investigate one participant.

| Block result | Meaning |
|---|---|
| `NVM_REQ_PENDING` | Work remains. |
| `NVM_REQ_OK` | The request finished successfully. |
| `NVM_REQ_NOT_OK` | The request failed. |
| `NVM_REQ_BLOCK_SKIPPED` | A multi-block request left this block out. |
| `NVM_REQ_INTEGRITY_FAILED` | The stored data is missing or damaged. |
| `NVM_REQ_NV_INVALIDATED` | The block was invalidated on purpose. |
| `NVM_REQ_RESTORED_FROM_ROM` | The data is a default and not the saved value. |

`NvM_ReadAll` processes the blocks selected for startup. When a read fails, it loads defaults if a
ROM block or an initialization callback provides them (`SWS_NvM_00572`). `NvM_WriteAll` considers configured
participants and checks their state. Under the ordinary changed-block policy, a valid, modified,
writable block is a candidate. An unchanged or protected block can be skipped. Check for
`NVM_REQ_BLOCK_SKIPPED` before treating a missing write as a driver failure.

##### Two optional checks of the stored data

The standard offers two checks. A project chooses them per block. They answer different questions:

| Check | When it acts | Question |
|---|---|---|
| CRC over the NV block, `NvMBlockUseCrc` (7.2.2.4) | At a later read | Is the stored data still the data that was written? |
| Write verification, `NvMWriteVerification` (7.2.2.20) | Right after the write, by reading back | Did this write arrive correctly? |

The first check finds damage that happens later. The second one finds a failed write while the correct
data is still in RAM, so NvM can try again. Neither helps if the application stored a wrong value.

#### 2. In the Reference Package

The reference package makes the startup and shutdown requests from EcuM hooks. Here
`_neoout/NvM_Cfg.c` selects the eight-byte native shutdown block for
both multi-block operations. A descriptor also has fields for the default data and the callbacks of a
block. The single-block callback of this block moves the restored data into EcuM (note 01).
The shutdown path in `_neoout/EcuM_Cfg_Shutdown.c` updates its RAM and calls `NvM_SetRamBlockStatus` before
`NvM_WriteAll`. The mark records a change. The subsequent request gives NvM the opportunity to save it.

##### The adapter changes who waits

The public services first enter the adapter in `Mem/neo_NvmAdpr`. What it does depends on the phase:

| Phase | What the adapter does | Effect on the caller |
|---|---|---|
| Initialization | It calls the NvM and MemIf main functions in a loop until NvM is idle. | `NvM_ReadAll` returns after the restore has finished. |
| Normal run | It adds no loop. | A request stays asynchronous and scheduled main functions finish it. |
| Shutdown | It runs the same loop until NvM and MemIf are no longer busy. | `NvM_WriteAll` returns after the save has finished. |

This differs from the sequence in part 1, where the caller waits while scheduled work runs. Do not
search for a task that completes the shutdown save. The work happens inside the call. During
initialization the adapter also rejects a single-block write with `E_NOT_OK`, unless writing has
been allowed for that phase.

For the base processing path, separate request insertion in `NvM_Service.c` from arbitration in
`NvM_MainFunctionArbitrate.c` and job handling in `NvM_Job.c` and `NvM_JobQueue.c`.
`_neoout/NvM_Cfg.h` enables polling and allows one active job. The generated request queue
headers reserve eight standard slots. The single multi-block slot is a rule of the standard
(`SWS_NvM_00380`). Several requests may be waiting while that one job runs. Job prioritization
is not used here, so requests are served in the order they arrive (`SWS_NvM_00379`).

#### 3. Worked Example

Suppose an invented test uses three native blocks selected for `WriteAll`. Each has an eight-byte permanent
RAM block. Only A and B changed. B is write-protected and C is unchanged. Assume normal
changed-block selection, with no maintenance writes or retries.

| Block | Decision | Payload sent for storage |
|---|---|---|
| A | Valid, changed and writable | 8 bytes |
| B | Protected | 0 bytes |
| C | Unchanged | 0 bytes |

Only eight payload bytes qualify. If B's new value is missing after the next startup, inspect its
individual result and its protection first. A breakpoint in the flash driver cannot explain why
NvM excluded a block before calling the lower layer.

#### 4. Elsewhere

With explicit synchronization, a configured callback transfers data between the application and
an NvM mirror. Move the consistency check to the point where the callback assembles the copy.
The application must still supply a coherent version.

**Related**
- [01 · Memory stack overview](01_memory_stack_overview.md)
- [03 · Memory abstraction interface](03_memory_abstraction_interface.md)
- [Startup and shutdown sequence](../../07_Mode-Management/01_learning/04_startup_and_shutdown_sequence.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
