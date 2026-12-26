---
id: atlas-infrastructure-n-06-neopartnmgr
title: "NeoPartnMgr — queues between tasks, cores and programs"
kind: package
packages: [NeoPartnMgr, NeoConf, NeoSftyHw, NeoBswLib]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.10.2, 7.10.3" }
  code:
    - { package: NeoPartnMgr, path: "NeoPartnMgr/NeoPartnMgr_Fifo", symbols: [NeoPartnMgr_Fifo_Enqueue, NeoPartnMgr_Fifo_Dequeue] }
    - { package: NeoConf, path: "NeoConf/NeoPartnMgr/NeoPartnMgr_Fifo" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_InstLyr" }
status: reviewed
---

# Cornell Notes

## Topic: NeoPartnMgr — queues between tasks, cores and programs

### Cue Column
- What does the package offer, and what does its name wrongly promise?
- What does "partition" mean in this name?
- Who creates the queues, if the package has no generator?
- When do I use this queue, the FIFO of `neo_BswSrv` or the IOC of the OS?

### Notes Section

#### 1. Essence
Two pieces of software that may not write into each other's memory still have to exchange data.
A **queue** with one writer and one reader solves this: each side changes only its own index. AUTOSAR
offers the IOC of the operating system for the same need (SWS_OS 7.10.2). General topic:
[Timing and Multicore](../../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoPartnMgr` provides one service: a queue for data packets between a writer and a reader in
different tasks, on different cores or in different programs.

The name says "partition manager", but the package does not manage anything. It does not start, stop
or restart partitions. For OS partitions look at `NeoOs` and `NeoESM`, for modes at `NeoBSMM`.

A **partition** means here a separately built program on the same controller. The word is also used for
an OS-Application, a group of tasks with its own memory rights. The queue helps in both cases.

##### Position
Cluster *Infrastructure*, layer: services. It is a small building block below the safety software.

```mermaid
flowchart LR
  W["Writer task<br/>in NeoSftyHw"] -->|"enqueue"| F["NeoPartnMgr_Fifo"]
  F -->|"dequeue"| R["Reader task<br/>in NeoSftyHw"]
  I["Instance layer of NeoSftyHw<br/>creates the queues"] --> F
  U["NeoConf: utility<br/>start pattern"] --> F
  F --> B["NeoBswLib<br/>processor services"]
  classDef own fill:#e6d9ff,color:#302448
  classDef saf fill:#d9f2d9,color:#193c2c
  classDef oth fill:#e0e0e0,color:#222222
  class F own
  class W,R,I saf
  class U,B oth
```
*The package owns the algorithm. The queues themselves belong to the user, here to the generated instance layer of `NeoSftyHw`.*

##### Folder tree
| Folder | Role |
|---|---|
| `NeoPartnMgr/NeoPartnMgr_Fifo` | The queue: one C file and one header |

##### Files by role
- The **header** has the types (queue descriptor, write side, read side, critical section) and the
  prototypes.
- The **C file** has the algorithm.
- There is no generator, no parameter definition and no module description.

##### Configuration and generated output
The project adds one C file and one header in `NeoConf/NeoPartnMgr/NeoPartnMgr_Fifo`. They provide the
common start pattern that both sides of a queue use.

The package generates nothing. The descriptors, buffers and index structures of the queues are created by
their user. In this software the instance layer of `NeoSftyHw` generates them into `_neoout`, so a change
of a queue starts in the configuration of `NeoSftyHw`.

##### Interfaces in and out
| Group | Services |
|---|---|
| Start | Init of the writer side, init of the reader side, init of both |
| Transport | `NeoPartnMgr_Fifo_Enqueue`, `NeoPartnMgr_Fifo_EnqueueWithCritSctn`, `NeoPartnMgr_Fifo_Dequeue` |
| Information | Is it enabled? Is it empty? How many bytes are used? What is the next packet? |
| Care | Check the queue, reset the queue |

- **In:** calls from `NeoSftyHw`.
- **Out:** it includes the service library `neo_BswSrv` of [NeoBswLib](02_NeoBswLib.md). It calls no
  AUTOSAR module and needs no OS service.

Every service returns a standard return type, and no service waits. The caller must handle the case
"queue is full".

##### Scheduling
None. The package has no task and no cyclic function. Each service runs in the context of its caller. The
writer and the reader have their own periods, and the size of the queue must cover the difference.

##### AUTOSAR mapping
| | `NeoPartnMgr_Fifo` | FIFO of `neo_BswSrv` | IOC (SWS_OS 7.10.3) |
|---|---|---|---|
| Belongs to | Own package | Service library | Operating system |
| Unit | Packet with id and size | Element of a configured queue | Configured data element |
| Created by | The user of the queue | Generator of the library | OS generator |
| Works between separately built programs | Yes, with shared memory | Meant for one program | Within one OS configuration |

The IOC is the AUTOSAR counterpart. The own queue is needed where the two sides do not share an OS
configuration, or where the same source code must work in both situations.

##### Related topics
- [Mode Management](../../../11_Basic-Software/01_Mode-Management/README.md): the queue algorithm in detail
- [Safety](../../../11_Basic-Software/13_Safety/README.md): the user of the queues
- [Multicore and Variants](../../../14_Multicore-and-Variants/README.md): other ways to exchange data between cores

#### 4. Elsewhere
FreeRTOS has stream and message buffers for one writer and one reader. A
[message buffer](https://github.com/FreeRTOS/FreeRTOS-Kernel/blob/main/include/message_buffer.h) also stores
the length of each packet, so it is a close open counterpart.

### Summary Section
<!-- Written by me, from memory, after practising. -->
