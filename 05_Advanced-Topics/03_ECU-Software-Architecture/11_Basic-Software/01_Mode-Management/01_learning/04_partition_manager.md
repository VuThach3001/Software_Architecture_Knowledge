---
id: ecu-bsw-mode-management-n-04-partition-manager
title: Partition manager
kind: concept
packages: [NeoPartnMgr, NeoConf, NeoSftyHw, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.10.2, 7.10.3" }
    - { release: R19-11, document: SWS_BSWModeManager, section: "7.4" }
  code:
    - { package: NeoPartnMgr, path: "NeoPartnMgr/NeoPartnMgr_Fifo", symbols: [NeoPartnMgr_Fifo_Enqueue, NeoPartnMgr_Fifo_EnqueueWithCritSctn, NeoPartnMgr_Fifo_Dequeue] }
    - { package: NeoConf, path: "NeoConf/NeoPartnMgr/NeoPartnMgr_Fifo" }
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: configuration_output, path: "_neoout", symbols: [neof_NeoSftyHw_InstLyr_InstCfg.c, neof_NeoSftyHw_InstLyr_InstCfg.h] }
status: draft
---

# Cornell Notes

## Topic: Partition manager

### Cue Column
- What does a package called "partition manager" really contain?
- Why do the write index and the read index live in two separate structures?
- How does the queue detect a damaged index?
- Why is no lock needed with one writer and one reader?
- How long can the reader be late before a queue is full?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  W["Writer"] -->|"1. copy the packet"| B["Byte buffer (ring)"]
  W -->|"2. then update"| WI["Write info:<br/>status + index"]
  WI -->|"read only"| R["Reader"]
  B -->|"3. copy out"| R
  R -->|"4. then update"| RI["Read info:<br/>status + index"]
  RI -->|"read only"| W
  classDef app fill:#cfe8ff
  classDef svc fill:#e6d9ff
  class W,R app
  class B,WI,RI svc
```
*Each index has exactly one owner. The other side only reads it. This is what makes the queue usable across protection borders.*

Software **partitions** have different write rights: a part with a low safety level must not write into
the memory of a safety part. Still, they must exchange data. AUTOSAR solves this with the
**Inter-OS-Application Communicator** (IOC) of the operating system (SWS_OS 7.10.2). It offers
queued ("first in, first out") and unqueued ("last is best") communication (7.10.3).

The reference package also has a smaller way of its own: a queue in the package `NeoPartnMgr`.

#### 2. In the Reference Package

##### The name promises more
`NeoPartnMgr` starts, stops and restarts **no** partition. It contains one component,
`NeoPartnMgr_Fifo`, with one C file and one header. The project adds a small utility (again one C file
and one header) in `NeoConf` with partition ids and an init pattern. In this build the answer to "which partition
am I?" is "single program": there is only one.

So the queue is prepared for a system in which several separately built programs share one ECU. Here
it is used inside one program, between tasks and cores.

##### One queue
- A constant descriptor points to the buffer, to the write info and to the read info.
- Write info and read info are **separate structures**. Each can be placed in memory that only its
  owner may write.
- Each index is stored as one 32-bit word: the 16-bit index and its **complement**. Every operation
  checks both halves and the range first. A damaged index gives an error, not a wild write.
- A packet is a 4-byte header (size and id) plus the data. It may wrap around the buffer end.
- One byte always stays free. Otherwise "full" and "empty" would look the same.

The order matters: the writer copies the packet first and updates its index **last**, in one 32-bit
write. The reader therefore never sees half a packet.

##### Init from two sides
Writer and reader initialise their own side with a common pattern, in any order. The queue works only
when both sides hold the same pattern. A side that already has the pattern is left alone, so packets can
survive when one side starts again.

##### Who uses it

The user of the queues is `NeoSftyHw`. It connects tasks, also across a core border. What it does with the data
is the subject of [Safety](../../13_Safety/README.md).

##### Why no lock is needed
The enqueue function accepts an optional critical section. In this build no queue supplies one. None is
needed, because every queue has **one** writer and **one** reader: nobody else changes "your" index.

> [!TIP]
> Keep this design rule when you extend it: one writer and one reader per queue. A second writer gets
> its own queue.

#### 3. Worked Example
All numbers in this example are invented.

**How much time does the reader have?** A 5 ms task writes one element per run. The reader runs every 20 ms.
Each element has 4 bytes of data.

1. One element is 4 bytes header + 4 bytes data = 8 bytes.
2. Between two runs of the reader the writer adds 20 / 5 = **4 elements** = 32 bytes.
3. The designer wants room for two reader periods, plus 3 elements in reserve: 2 × 4 + 3 = **11 elements**.
4. The buffer needs one more byte, which stays free: 11 × 8 + 1 = **89 bytes**.
5. If the reader misses one run, 8 elements wait. They still fit. After 11 × 5 = **55 ms** without a reader the
   queue is full, and the next enqueue returns "not enough space".

The same plan for other writers with the same reader:

| Writer period | Elements per 20 ms | Capacity | Buffer |
|---|---|---|---|
| 5 ms | 4 | 11 | 89 bytes |
| 10 ms | 2 | 7 | 57 bytes |
| 2.5 ms | 8 | 19 | 153 bytes |

**What happens when it is full?** The enqueue function returns "not enough space" and never waits. The writer
must decide what to do with this result. The queue only transports the data; judging them is the task of its user.

#### 4. Elsewhere

| | `NeoPartnMgr_Fifo` | AUTOSAR IOC (queued) |
|---|---|---|
| Part of | An own package | The operating system |
| Senders and receivers | 1 to 1 | 1 to 1 and N to 1 (7.10.3) |
| Protection borders | Needs shared memory with fitting write rights | Handled by the IOC |
| Created by | Hand-written or generated descriptor | OS generator, from the configuration |
| Damaged index | Detected by the complement | Not described in 7.10.3 |

The BswM has its own answer to partitions: one instance per partition, each with its own
configuration (SWS_BSWModeManager 7.4). Neither this nor a partition restart is used here.

Outside AUTOSAR, the closest **alternative** is a lock-free queue for one producer and one consumer, such
as the Linux `kfifo` or a FreeRTOS stream buffer. Both use the same idea: each side owns one index.
They store it without a complement.

**Related**
- [01 Mode manager package](01_mode_manager_package.md) (a queue with a different overflow behaviour)
- Atlas: [Infrastructure (NeoPartnMgr)](../../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
