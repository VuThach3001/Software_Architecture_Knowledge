---
id: c-n-31-stacks-and-queues
title: Stacks and queues
kind: concept
packages: [NeoBswLib, NeoOs, configuration_output]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "5.1.2.4, 6.2.5, 6.3.1.1, 7.17", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "MISRA C:2012", section: "Rule 21.3, Dir 4.12" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Update_RamMirror_Ini] }
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Cdrv.c" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg_RequestQueue.h" }
status: draft
---

# Cornell Notes

## Topic: Stacks and queues

### Cue Column
- Which element leaves first in a stack, and which in a queue?
- Why does an array fit an ECU better than a linked list here?
- With head equal to tail, is a ring buffer full or empty? Name three ways to decide.
- Why may one producer and one consumer share a ring buffer without a lock?
- In which order must data and index be written, and what enforces it?
- How do you choose the size of a receive buffer?
- What should happen when the buffer is full?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    ISR["Producer: interrupt<br/>writes head"] -->|"1. data, 2. head + 1"| B["Ring buffer<br/>slots 0 ... N-1"]
    B -->|"1. data, 2. tail + 1"| T["Consumer: task<br/>writes tail"]
```
*A ring buffer between an interrupt and a task. Each index has exactly one writer; that is what makes a lock unnecessary.*

**Two rules of access.** A *stack* gives back the newest element first (LIFO): `push` and `pop` work at the same end. A
*queue* gives back the oldest first (FIFO): `enqueue` at one end, `dequeue` at the other. This says nothing about
memory: both can be built on an array or on a linked list, and the user should see only the functions.

| | Array | Linked list |
|---|---|---|
| Memory | Fixed, known at link time | One node plus pointer per element |
| Full? | Yes, must be handled | Only when the heap or pool is empty |
| Cost per operation | A few instructions | The same, plus allocation |
| Typical place | Drivers, ECUs | PC programs |

**Array stack.** One counter is enough. `count` is the next free slot, so push is `data[count++] = v` and pop is
`v = data[--count]`. Check *before* the access: a push on a full stack writes outside the array, a pop on an empty one
turns an unsigned counter into a huge number. Uses: undo, bracket matching, tree walks without recursion. The call
stack of the CPU follows the same rule.

**Ring buffer.** A queue in an array that always moved its elements forward would be slow. Instead the two *indices* move
and wrap at the end. Here `head` is where the next element is written and `tail` where the oldest is read; many textbooks
use the two names the other way round. The open question is what `head == tail` means:

| Method | Empty | Full | Price |
|---|---|---|---|
| Keep one slot free | `head == tail` | `next(head) == tail` | One slot is lost |
| Separate element count | `count == 0` | `count == N` | Both sides write `count`: needs a lock |
| Counters that run freely | `head == tail` | `head - tail == N` | N must be a power of two |

The third method lets `head` and `tail` run through the whole range of the unsigned type and masks them only on access:

```c
if (head - tail == RING_SIZE) { return false; }   /* full */
r->data[head & (RING_SIZE - 1u)] = value;
```

Unsigned arithmetic wraps by definition (6.2.5), so the difference is right even after an overflow. A trap: with
`uint8_t` counters both operands are promoted to `int` first (6.3.1.1). For head 3 and tail 254 the result is −251, not 5. Cast the
difference back: `(uint8_t)(head - tail)`.

**One producer, one consumer.** If only the interrupt writes `head` and only the task writes `tail`, no update can be lost.
Two conditions remain:

- *An index is read and written in one access.* That holds for an aligned word, not for a 32-bit index on an 8-bit CPU.
- *Data first, index second.* The consumer must not see the new `head` before the new data.

`volatile` on the indices alone does not give the second point: the compiler may move the ordinary data write past it. C11
offers it directly. The producer stores `head` with `memory_order_release`, the consumer reads it with
`memory_order_acquire`; the same pair protects `tail` in the other direction. That also works between two cores. With
a second producer, for example two interrupts that can preempt each other, the scheme breaks and you need a lock.

**A full buffer is a design decision.** Refuse the new element and count the loss (bytes of a protocol), overwrite the oldest
(a log that should show the latest history), or let the writer wait (threads only, never an interrupt). Overwriting moves
`tail` from the producer side, so the scheme without a lock no longer holds.

**Common mistakes**
- `index % N` with a signed index that can become negative.
- Ignoring the return value of `put`: data disappears without a trace.
- A queue where only the latest value matters. An old speed value is worse than none; one variable is enough.

#### 2. In the Reference Package
- **Log, newest first.** The trap logger treats its non-volatile data as a ring buffer. It shifts the old
  entries and copies the new trap to index 0
  ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)).
- **Job queue.** The request queue of NvM has a configured number of slots. Without job prioritisation it is served in order of arrival
  ([NVRAM manager](../../../19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)).
- **Between cores.** A small driver passes interrupt ids to another core through one FIFO per core
  ([Target port layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).
- **Not a queue:** an unqueued IOC channel keeps only the last value
  ([Cross-core communication](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)).

#### 3. Worked Example
**Size of a UART receive buffer.** 115,200 baud with 8N1 needs 10 bits per byte, so at most 11,520 bytes arrive per second.

1. A task empties the buffer every 10 ms: 115.2 bytes per period, so 116 must fit.
2. In the worst case the task runs 5 ms late: 15 ms × 11.52 bytes/ms = 172.8, so 173 bytes.
3. Next power of two: **256**. 128 would work in every quiet test and lose bytes under load.

**The ring at work.** The example program [ring_buffer.c](../02_example/31_stacks_and_queues/ring_buffer.c) uses 4 slots and
starts both counters just before their overflow. Its output:

```text
put A:1 B:1 C:1 D:1 E:0
get A, then put F:1
queue: B C D F, empty: 1
counters after wrap: head=2 tail=2
```

E is refused because the difference is 4. After one `get` there is room for F. Five accepted elements took the counters
through zero, and the order is still right.

#### 4. Elsewhere

| Environment | Stack or queue |
|---|---|
| C++ | `std::stack`, `std::queue`, `std::deque`; dynamic memory by default |
| Python | `list` as a stack, `collections.deque` as a queue |
| FreeRTOS | `xQueueSend`, `xQueueSendFromISR`; stream buffers for one writer and one reader |
| Linux kernel | `kfifo`: power of two and free-running counters, as above |
| AUTOSAR | Queued sender-receiver ports, IOC with `IocSend` and `IocReceive` |

MISRA C:2012 Rule 21.3 and Dir 4.12 forbid the heap, so a linked queue takes its nodes from a fixed pool or is replaced by an
array.

**Related**
- [30 Abstract data types and linked lists](30_abstract_data_types_and_linked_lists.md) · [02 volatile, const and the other qualifiers](02_volatile_const_and_qualifiers.md) · [36 Thread synchronisation](36_thread_synchronization.md)
- [Sender-receiver communication](../../../19_AUTOSAR/03_Software-Components-and-VFB/01_learning/04_sender_receiver.md): last value or queue

### Summary Section
(I write this part myself, from memory, after practising.)
