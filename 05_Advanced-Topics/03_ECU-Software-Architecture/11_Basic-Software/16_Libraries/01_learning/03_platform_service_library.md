---
id: ecu-bsw-libraries-n-03-platform-service-library
title: Platform service library
kind: concept
packages: [NeoBswLib, NeoConf, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "6.5.1, 6.5.2" }
    - { release: R19-11, document: SWS_OS, section: "7.9.29, 8.4.27" }
    - { release: R19-11, document: SWS_BSWMulticoreLibrary, section: "1" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "7.1.12" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.c" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock_Prv.h" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_MemCopy.c" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Fifo.c" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswLibAdapt" }
    - { package: configuration_output, path: "_neoout/neo_BswSrv_Cfg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/project/Icu_Cfg_SchM.h" }
status: reviewed
---

# Cornell Notes

## Topic: Platform service library

### Cue Column
- Which kinds of service does the platform library offer?
- Why must a lock both suspend interrupts and set a lock word?
- How does one 32-bit word store the owner and the nesting depth?
- When does a memory copy need the fewest memory accesses?

### Notes Section

#### 1. Essence

```mermaid
flowchart TD
  B["BSW module"] -->|"SchM_Enter"| M["Module's<br/>SchM header"]
  M --> L["Lock service"]
  A["Drivers and<br/>components"] --> L
  A --> C["Memory copy,<br/>set, compare"]
  A --> F["Message FIFO"]
  A --> H["Barriers, atomic access,<br/>core id"]
  L --> P["Processor"]
  C --> P
  H --> P
  classDef app fill:#cfe8ff,color:#152f43
  classDef lib fill:#e6d9ff,color:#302448
  classDef mcal fill:#ffd6d6,color:#512321
  class B,A,M app
  class L,C,F,H lib
  class P mcal
```
*One small library hides what differs between processors: locks, barriers and fast copying.*

A math library works on values. A **platform service library** works on the processor and the memory. Its functions
are short, are called from every layer, and depend on the core.

The most important service is the **lock**. An **exclusive area** is a piece of code that only one task may run at a time.
On one core it is enough to suspend interrupts. With several cores this is not enough: another core keeps running and can
touch the same data. A **spinlock** is a word in shared RAM that a core must win before it continues.

[Operating systems](../../../../../02_Software/04_Operating-Systems/README.md) covers the general theory.

#### 2. In the Reference Package

The library is the module `neo_BswSrv` in `NeoBswLib`. It is delivered as source. It has its own BSW module description, like
a normal BSW module, but no module init function. Only a queue has an init call for each side.

| Group | Examples | Form |
|---|---|---|
| Locks | common lock, lock per object, core-local suspend | Inline shell, function in the image |
| Memory | copy, set, compare | Functions, plus inline variants for 8, 16, 32 and 64 bits |
| FIFO | push, pop, peek | Functions, queues generated from the configuration |
| Processor | barriers, atomic writes, core id, byte swap, leading zeros | Inline only |

There is one header per processor family. A configuration macro selects it, and the callers see the same names. One more variant exists
for simulation on a PC.

A Java action with FreeMarker templates generates `neo_BswSrv_Cfg.h` and the FIFO configuration.

The linked program contains 18 functions of the library. Seven of them run from RAM: the lock and interrupt functions and the
plain memory copy. The FIFO functions are compiled but not in this image.

##### Who calls it

A text search in the compiled files finds about 1,140 uses in 144 files. The lock for one object is the most frequent service, with 268 calls to get it
and 268 to release it.

Many callers never see the name. AUTOSAR lets a BSW module mark an exclusive area with `SchM_Enter` and `SchM_Exit`.
In this build there are 99 small headers `<Module>_Cfg_SchM.h` with these functions. In 75 of them the
functions call this library directly. Another 20 only include one shared header, and its functions call the library too.
(Counted by a text search in the headers.)

##### What a lock call does

1. Check the order. A core may not take a lock of a lower rank while it holds one of a higher rank.
2. Suspend the interrupts of this core.
3. Try to write the own owner number into the lock word. The processor makes this test and write one unit.
4. If the word was free, continue. If the core already owns the lock, increase the nesting depth.
5. If another core owns it, restore the interrupts, then start again at step 2.

Step 5 matters. A waiting core opens its interrupts between two attempts, so a long wait does not block them all the time.

The common lock has the lowest rank. The locks per object have the next one. So code may take the common lock first and
an object lock second, but not the other way round. A core may hold only one object lock at a time. These rules prevent a deadlock.

The lock word uses only four bytes but occupies a whole memory block. For an atomic access, the processor watches
memory in blocks of a fixed size. The manual of the processor gives this size. Two locks in one block would disturb
each other. With an invented block size of 16 bytes, each lock wastes 12 bytes, and that is a good price.

##### Standard and package

| Topic | The standard offers | This package does |
|---|---|---|
| Exclusive area | `SchM_Enter`, `SchM_Exit` | Same names. The body calls the library in most modules |
| Spinlock | OS service `GetSpinlock`, configured offline | Own lock object, any variable of the lock type |
| Atomic operations | A library with the prefix `Bmc` | No `Bmc` file. The library has its own atomic writes |
| Memory copy | No library in R19-11 | Own functions |

A second module, `neo_BswLibAdapt`, keeps the older header names alive. The idea is the same as in
[Powertrain service libraries](02_powertrain_service_libraries.md).

#### 3. Worked Example

##### A nested lock

The lock word has two fields. Bits 0 to 7 hold the owner: core number plus one. The higher bits hold the nesting depth.
Zero means free. Core 2 takes a lock twice, and core 0 wants it too.

| Step | Event | Lock word |
|---|---|---|
| 1 | Start | `0x000` |
| 2 | Core 2 gets the lock: owner 2 + 1 = 3 | `0x003` |
| 3 | Core 0 tries. The owner is 3, not 1. It restores its interrupts and tries again | `0x003` |
| 4 | Core 2 gets it again in a called function: depth + 1 | `0x103` |
| 5 | Core 2 releases once: depth − 1 | `0x003` |
| 6 | Core 2 releases again: depth is 0, so the word is cleared | `0x000` |
| 7 | Core 0 succeeds: owner 0 + 1 = 1 | `0x001` |

The owner number must not be zero, because zero means free. This is why the code adds one to the core number.

##### Copying 23 bytes

The plain copy uses 32-bit accesses when both addresses are divisible by 4, and 16-bit accesses when both are divisible by 2.

| Addresses | Accesses for reading | Count |
|---|---|---|
| Both divisible by 4 | 5 × 4 bytes, 1 × 2 bytes, 1 × 1 byte | 7 |
| Both divisible by 2, but not both by 4 | 11 × 2 bytes, 1 × 1 byte | 12 |
| At least one address odd | 23 × 1 byte | 23 |

A buffer with a bad address can triple the number of accesses.

#### 4. Elsewhere

- **C11 atomics** (`stdatomic.h`) offer test-and-set and barriers in the language itself. The `Bmc` library has a similar set of operations.
- **Linux** has `spin_lock_irqsave`. It also combines a spinlock with suspended interrupts.
- **Lock-free queues** avoid the lock. The FIFO of this library works this way for one sender and one receiver: each side writes only its own position.

Pitfalls:
- Keep the code between get and release short. All interrupts of the core wait for it.
- Release locks in the reverse order.

**Related**
- [Cross-core communication](../../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)
- [BSW scheduler headers](../../../10_RTE-and-Legacy-Processes/01_learning/12_bsw_scheduler_headers.md)
- [Math libraries](01_math_libraries.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
