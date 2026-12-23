---
id: c-n-30-abstract-data-types-and-linked-lists
title: Abstract data types and linked lists
kind: concept
packages: [NeoBswLib]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "6.2.5, 6.7.2.1, 6.7.2.3, 7.19", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "MISRA C:2012", section: "Dir 4.8, Dir 4.12, Rules 18.4, 21.3" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Update_RamMirror_Ini] }
status: draft
---

# Cornell Notes

## Topic: Abstract data types and linked lists

### Cue Column
- What does the user of an abstract data type know, and what not?
- How does an incomplete `struct` type hide the implementation in C?
- Which operations are cheap in a linked list, and which are expensive?
- How does a pointer to a link remove the special case "first node"?
- What is an intrusive list, and how do you get from the link back to the object?
- How do you build a list without a heap?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    H["log.head"] --> A["id 30<br/>next"]
    A --> B["id 10<br/>next"]
    B --> C["id 20<br/>next"]
    C --> N["NULL"]
    F["free_list"] --> P["unused node<br/>next"]
    P --> N2["NULL"]
```
*Used and unused nodes come from one static array. The order of the list is in the pointers, not in the addresses.*

**An abstract data type (ADT)** is described by what you can *do* with it: open a log, add an event, count the events. How the data is
stored is a private matter of one `.c` file. In C an **opaque type** does this:

```c
/* evtlog.h */
typedef struct EvtLog EvtLog;                    /* no members visible */
EvtLog *EvtLog_Open(void);
bool    EvtLog_Add(EvtLog *log, uint16_t id);    /* false: pool empty  */
/* evtlog.c */
struct EvtLog { Node *head; size_t count; bool open; };
```

Outside `evtlog.c` the type is *incomplete* (6.2.5). Users can hold a pointer, but `log->count` or `sizeof(EvtLog)` does not compile. The
module can later change from a list to an array, and no user changes. The price: users cannot create the object themselves, so the module must supply the memory,
and every access is a function call.

**A singly linked list** is a chain of nodes, each with a pointer to the next one. The last pointer is `NULL`.

| Operation | List | Array |
|---|---|---|
| Insert or remove at the front | O(1) | O(n), elements move |
| Insert after a known node | O(1) | O(n) |
| Append | O(n), or O(1) with a tail pointer | O(1) if there is room |
| Find a value | O(n) | O(n), or O(log n) if sorted |
| Element number i | O(n) | O(1) |

Inserting into a *sorted* list is O(n) as well: linking is cheap, finding the place is not. In practice an array often wins even where the table says
otherwise, because its elements lie side by side in the cache. A list is right when elements often change place or belong to several owners.

**The pointer to a link.** Removing the first node changes `head`; removing another one changes `prev->next`. Both are of type `Node *`. A pointer to *that
pointer* covers both cases:

```c
for (Node **link = &log->head; *link != NULL; link = &(*link)->next) {
    Node *n = *link;
    if (n->id == id) {
        *link = n->next;        /* the same line for head and middle */
        return n;
    }
}
return NULL;
```

**Intrusive lists.** The link can be a member of the object itself. No separate node is needed, one object can be in several lists through several
links, and the list code is the same for all types. The way back subtracts the position of the member:

```c
typedef struct Link { struct Link *next; } Link;
typedef struct { uint8_t prio; Link link; uint16_t id; } Job;

static Job *job_of(Link *l)
{
    return (Job *)(void *)((unsigned char *)l - offsetof(Job, link));
}
```

The rule to remember: an object can be in a list only once per link member. Adding it twice makes a loop or loses the rest of the list.

**Without a heap: a node pool.** Take a static array of nodes and link the unused ones into a **free list**. Taking and returning a node are O(1), nothing
can fragment, and the RAM use is known at link time. "Pool empty" is then a normal result that the caller must handle.

**Common mistakes**
- Reading `n->next` after `n` was freed or returned to the pool. Save `next` first.
- Forgetting `next = NULL` on the last node.
- Changing a list in a task while an interrupt walks through it. Several pointers change, so a lock is needed.
- A search without a limit. A damaged pointer turns the list into a ring, and the loop never ends. The pool size is a natural bound.

#### 2. In the Reference Package
The notes on the package describe fixed arrays rather than linked lists. The trap log, for example, keeps the last four traps in a ring buffer: a new trap
moves the older entries by one and goes to index 0
([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)). With four entries the moving costs little,
and an array can be stored in non-volatile memory as it is; pointers could not. Whether the OS kernel uses lists inside is not in these notes (to verify).

#### 3. Worked Example
**An event log with four nodes.** Files: [evtlog.h](../02_example/30_abstract_data_types_and_linked_lists/evtlog.h),
[evtlog.c](../02_example/30_abstract_data_types_and_linked_lists/evtlog.c), [main.c](../02_example/30_abstract_data_types_and_linked_lists/main.c).

| Step | List | Free nodes |
|---|---|---|
| Add 30, 10, 20, 40 | 30 → 10 → 20 → 40 | 0 |
| Add 50 | unchanged, returns false | 0 |
| Remove 30 (first) | 10 → 20 → 40 | 1 |
| Remove 20 (middle) | 10 → 40 | 2 |
| Add 50 | 10 → 40 → 50 | 1 |

1. *Remove 30:* `link` is `&log->head`. `*link = n->next` makes `head` point to node 10.
2. *Remove 20:* `link` is now the address of the `next` member in node 10. The same statement makes it point to node 40.
3. *Add 50* uses the node that was given back last, the one of event 20. Its address says nothing about its place in the list.

**What does it cost?** A node holds a pointer and a `uint16_t`. On a 32-bit CPU that is 4 + 2 + 2 padding = 8 bytes, on a 64-bit CPU 16. An array needs 2 bytes per event. For
such small elements the list needs four to eight times the RAM. A pool index of one byte instead of a pointer reduces a node to 4 bytes.

#### 4. Elsewhere

| Environment | List | Hiding the implementation |
|---|---|---|
| Linux kernel | Intrusive `struct list_head`, `container_of` | Opaque pointers |
| FreeRTOS | Lists for ready and waiting tasks | Handles such as `TaskHandle_t` |
| C++ | `std::list`, `std::forward_list` | `private` members, pimpl |
| C standard library | None | `FILE` |

MISRA C:2012: Directive 4.8 (advisory) recommends hiding a structure that a file never looks into. Directive 4.12 and Rule 21.3 exclude the heap, so the pool is
the usual answer. `job_of` conflicts with Rule 18.4 (advisory, no pointer arithmetic with `-`) and needs a documented reason.

**Related**
- [25 Double and void pointers](25_double_and_void_pointers.md) · [11 Stack, heap and lifetime](11_stack_heap_and_lifetime.md) · [31 Stacks and queues](31_stacks_and_queues.md) · [32 Trees, hash maps and sliding window](32_trees_hash_maps_and_sliding_window.md)

### Summary Section
(I write this part myself, from memory, after practising.)
