---
id: ecu-bsw-memory-stack-n-03-nv-jobs-one-function-per-file
title: NV jobs one function per file
kind: flow
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.5, 7.2.2.7, 7.2.2.15.1, 8.1.3.2.1, 8.1.3.2.2, 8.1.3.5" }
  code:
    - { package: Mem, path: "Mem/NvM/NvM_Prv_Job_Types.h" }
    - { package: Mem, path: "Mem/NvM/NvM_Prv_JobStateMachine_Types.h" }
    - { package: Mem, path: "Mem/NvM/NvM_Service.c" }
    - { package: Mem, path: "Mem/NvM/NvM_Job.c" }
    - { package: Mem, path: "Mem/NvM/NvM_JobStack.c" }
    - { package: Mem, path: "Mem/NvM/NvM_JobReadRecovery.c" }
    - { package: Mem, path: "Mem/NvM/NvM_JobRead.c" }
    - { package: Mem, path: "Mem/NvM/NvM_JobWrite.c" }
    - { package: Mem, path: "Mem/NvM/NvM_MemIf.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg_RequestQueue_Types.h" }
status: reviewed
---

# Cornell Notes

## Topic: NV jobs one function per file

### Cue Column
- You look for the code of one NvM service. How do you find the file?
- What does a public NvM function do before it returns?
- Why does NvM need a small stack for each job?
- A read finds no data in flash. Which steps lead to the default value?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Public service<br/>checks the request"] --> Q["Request queue"]
    Q --> A["Main function<br/>takes one request"]
    A --> J["Job with a stack<br/>of state machines"]
    J --> M["MemIf and Fee"]
    J --> R["Request result<br/>and callback"]
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    class S,Q,A,J,R svc
    class M ecu
```
*The service only stores a request. The main function does the work in small steps.*

NvM services are asynchronous. `NvM_ReadBlock` returns `E_OK` when the request is accepted, not when
the data is there. The main function works on the request later. The general note on the
[NVRAM manager](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)
covers this behaviour. Here we look at how the reference package cuts the work into files.

#### 2. In the Reference Package

`Mem/NvM` has one C file per service and per state machine. The names tell you what is inside:

| Pattern | Content |
|---|---|
| `NvM_<Service>.c`, for example `NvM_WriteBlock.c` | One service with its checks |
| `NvM_Job<Name>.c` | One state machine of a job, or a support file for all of them |
| `NvM_MainFunction<Step>.c` | One step of the main function |
| `NvM_MemIf.c` | The only state machines that call MemIf for block data |

One file per function makes it easy for the linker to drop unused services (note 01), and a search
by file name is enough to find a service.

##### From the service to the queue

A single-block service fills a queue entry and a set of four function pointers: update the data,
check the parameters, check the block, set the block data. A shared routine in `NvM_Service.c` calls
them in a fixed order and puts the entry into the queue. So a service file contains only what is
special about that service.

There are two queues: one for single-block requests and one for ReadAll, WriteAll and similar
requests. A project can give each block a priority. Without priorities, the single-block queue works first
come, first served (`SWS_NvM_00379`).

In normal builds the application call does not reach this code directly. An adapter
(`neo_NvmAdpr`) stands in front and checks the current phase of the ECU. Note 04 explains it.

##### A job is a stack of state machines

The main function turns a request into a **job id**, such as read, write, invalidate, restore or
maintain. Each id has two properties: the state machine it starts with and a function that translates
the end result.

A state machine is one constant structure:

| Field | Purpose |
|---|---|
| State selector | Returns the function for the current state |
| Is-enabled function | Says whether this machine is needed for this block |
| Initial and final state | Where it starts and when it ends |
| Resource | Whether it must own MemIf before it may run |

Each state function returns the id of the machine that should run next. If it returns its own id, the
same machine continues. If it returns another id, that machine is **pushed on a stack**. When the
pushed machine reaches its final state, it is removed and the machine below continues with its
result. This is a function call that can wait for many main-function cycles.

The rules are short:

- The stack has a small, fixed number of entries, and only one job runs at a time. The size must fit the
  deepest chain of machines.
- A machine that is not enabled is not pushed. The caller continues as if it had succeeded. This is
  how optional stages disappear for blocks that do not use them.
- `NvM_Job.c` repeats steps in one loop **until the stack is empty or the result is "pending"**. The
  usual reason for "pending" is a MemIf job that Fee has not finished.

> [!NOTE]
> One call of `NvM_MainFunction` is therefore not one state. It runs all states up to the next wait.

##### The two main machines

**Write** walks through these stages: take the user data, run the callback for explicit
synchronization, apply the optional stages such as a CRC, add administrative data, write through MemIf. Which
optional stages a block has is a decision of the project. In the simplest case a write goes almost
directly from the RAM block to Fee. With implicit synchronization NvM and the owner share the same RAM
block, so the owner must not change it until the request is finished (7.2.2.15.1). Otherwise the
stored data can be a mix.

**Read recovery** is a frame around the read machine. It reads first and decides afterwards:

| Result of the read | Block has a default | Block has no default |
|---|---|---|
| Succeeded | `NVM_REQ_OK` | `NVM_REQ_OK` |
| Invalidated on purpose | `NVM_REQ_NV_INVALIDATED` | `NVM_REQ_NV_INVALIDATED` |
| Inconsistent or never written | `NVM_REQ_RESTORED_FROM_ROM` | `NVM_REQ_INTEGRITY_FAILED` |
| Failed | `NVM_REQ_RESTORED_FROM_ROM` | `NVM_REQ_NOT_OK` |

The last two rows apply to native and redundant blocks. In a dataset block, the owner selects a default entry by its index.
ReadAll skips a permanent RAM block that is already valid. `NvM_ReadBlock` first marks that RAM
invalid, so an explicit read always goes to flash.

#### 3. Worked Example

Take block 20 of the invented project in [note 02](02_nv_block_configuration.md). It has one byte and a
ROM default. It is selected for ReadAll and WriteAll. On a new ECU, nothing is stored yet. ReadAll reaches
the block. Read each line as the stack, with the active machine on the right:

| Step | Stack | What happens |
|---|---|---|
| 1 | Read recovery | Starts and asks for a read |
| 2 | Read recovery → Read | RAM is not valid, so MemIf is needed |
| 3 | Read recovery → Read → MemIf read | Starts the Fee job, result "pending", the loop stops |
| 4 | Read recovery → Read → MemIf read | A later call gets `MEMIF_BLOCK_INCONSISTENT` |
| 5 | Read recovery → Read | Ends with "inconsistent" |
| 6 | Read recovery | Finds a default and asks for a restore |
| 7 | Read recovery → Restore | Copies the ROM byte into RAM |
| 8 | Read recovery | Ends with "default used" |

The request result is `NVM_REQ_RESTORED_FROM_ROM`. The deepest stack had 3 entries. Steps 4 to
8 can all run in the same main-function call, because nothing in them waits.

The block is now marked valid **and changed**. So the next WriteAll stores the default value in
flash, and the following startup returns `NVM_REQ_OK`. The default result appears once.

#### 4. Elsewhere

Many NvM implementations use one large state machine in one file. That is easier to follow
in a debugger, but every new feature adds states for all blocks. If you read such a file, look for
the same stages: queue, read, check, recover, report.

**Related**
- [02 · NV block configuration](02_nv_block_configuration.md)
- [04 · Read all, write all](04_read_all_write_all.md)
- [Anatomy of a BSW module](../../../01_Architecture-Overview/01_learning/06_anatomy_of_a_bsw_module.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
