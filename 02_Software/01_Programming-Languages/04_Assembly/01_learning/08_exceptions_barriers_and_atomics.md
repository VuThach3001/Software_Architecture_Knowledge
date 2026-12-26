---
id: assembly-n-08-exceptions-barriers-and-atomics
title: Exceptions, barriers and atomics
kind: concept
packages: [NeoOs, NeoBswLib]
sources:
  ref:
    - { title: "ARMv7-M Architecture Reference Manual (Arm DDI 0403D)", section: "A3.4 Synchronization and semaphores; A3.7.3 Memory barriers; B1.4.3 The special-purpose mask registers; B1.5.6 Exception entry behavior; B1.5.7 Stack alignment; B1.5.8 Exception return behavior", url: "https://developer.arm.com/documentation/ddi0403/latest" }
    - { title: "ARM Cortex-R Series (Armv7-R) Programmer's Guide (DEN0042)", section: "11.2 Memory barriers; 12.2.2 The Vector table; 12.3 Exception handling; 12.5.2 Simplistic interrupt handling", url: "https://documentation-service.arm.com/static/684be32a3f793d5d7b223563" }
    - { title: "Arm Cortex-R52 Processor Technical Reference Manual (r1p2)", section: "2.2.6 AArch32 execution modes; 2.2.13 GIC; 7.10 Exclusive accesses", url: "https://developer.arm.com/documentation/100026/latest" }
  code:
    - { package: NeoOs, path: "NeoOs/Os", symbols: [OsRTATarget] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main", symbols: [neo_Main_SyncAllCores] }
status: reviewed
---

# Cornell Notes

## Topic: Exceptions, barriers and atomics

### Cue Column
- Which registers does a Cortex-M save by itself, and which does the handler save?
- What is in LR at the start of a Cortex-M handler?
- What must an IRQ handler on a Cortex-R do that a Cortex-M handler need not?
- Why does the interrupt lock return the old state?
- What do `dmb`, `dsb` and `isb` guarantee?
- When does `strex` return 1, and what do you do then?
- Why is an interrupt lock not enough between two cores?

### Notes Section

#### 1. Essence
An **exception** interrupts the program: an interrupt, a fault or a call with `svc`. Afterwards the program continues as if nothing had happened. So somebody must save the registers. *Who* does it is the largest difference between the profiles.

```mermaid
flowchart TB
  E["Exception"] --> M["M profile: core stacks<br/>r0-r3, r12, LR, PC, xPSR"]
  E --> R["R profile: core changes mode,<br/>sets LR_mode and SPSR_mode"]
  M --> MH["Address from the table:<br/>handler is a C function"]
  R --> RH["Instruction in the table:<br/>branch to an assembly entry"]
  RH --> RS["Entry code saves<br/>registers, calls C"]
  classDef hw fill:#e0e0e0,stroke:#666
  classDef sw fill:#d9f2d9,stroke:#4a8a4a
  class M,R hw
  class MH,RH,RS sw
```
*Grey: done by the core. Green: your code.*

| | Cortex-M (Armv7-M) | Cortex-R (AArch32, EL1) |
|---|---|---|
| Saved by the core | 8 words on the current stack | nothing on the stack; CPSR to SPSR, return address to LR of the new mode |
| Stack of the handler | Main stack (MSP) | the banked SP of the mode |
| LR in the handler | `EXC_RETURN`, a code | return address plus an offset |
| Return | `bx lr` or `pop {…, pc}` with the code | `subs pc, lr, #4` or `rfe`, depends on the exception |
| Handler in plain C | yes | only with entry code or `__attribute__((interrupt))` |
| Interrupt controller | NVIC, part of the core architecture | GIC, a separate architecture |

**Cortex-M in detail.** The eight words are exactly the registers that a C function may destroy, plus PC and xPSR. That is why a normal C function works as a handler. Order from low to high addresses:
r0, r1, r2, r3, r12, LR, return address, xPSR.

| `EXC_RETURN` | Return to | Frame on |
|---|---|---|
| `0xFFFFFFF1` | another handler | main stack |
| `0xFFFFFFF9` | thread code | main stack |
| `0xFFFFFFFD` | thread code | process stack |

Bit 2 tells the stack. With floating-point registers the frame is 26 words instead of 8 and the codes are `E1`, `E9` and `ED`.

**Interrupt lock.** `cpsid i` sets `PRIMASK`. Save the old state and restore it, or an inner lock would open the outer one:

```asm
lock_irq:
        mrs     r0, primask             @ return the old state
        cpsid   i
        bx      lr
unlock_irq:
        msr     primask, r0
        bx      lr
```

**Barriers.** The processor may do memory accesses in another order than written, as long as one core alone cannot notice it.

| Instruction | Guarantee | Use |
|---|---|---|
| `dmb` | Accesses before it are seen before accesses after it | data, then a flag for another core or DMA |
| `dsb` | Waits until all accesses before it are finished | before sleep, before switching something with a register write |
| `isb` | Following instructions are fetched again | after changes of the system state, e.g. `VTOR` or MPU |

**Atomic update without a lock.** `ldrex` reads and marks the address; `strex` stores only if the mark is still there:

![Animated figure: an interrupt between ldrex and strex makes the store fail, and the loop starts again](assets/08_exceptions_barriers_and_atomics-interrupted-add.svg)
*The counter starts at 5. The main program adds 2, an interrupt adds 1 in between, and the result is still 8.*

```asm
1:      ldrex   r2, [r0]
        add     r2, r2, r1
        strex   r3, r2, [r0]            @ 0 = stored, 1 = not stored
        cmp     r3, #0
        bne     1b                      @ start again with a fresh value
```

Every exception clears the mark, so a pair interrupted in the middle fails and is repeated. Keep the two instructions close together, use the same address and no other store between them, and use it only for normal memory.
In C, `_Atomic` variables produce this loop.

> [!WARNING]
> An interrupt lock works for one core only. Between two cores you need exclusive accesses **and** a barrier: the lock variable alone does not order the data that it protects.

#### 2. In the Reference Package
- *Entry code.* The operating system port brings the assembly files for the R52: exception vectors, IRQ and FIQ entry, core initialisation, test-and-set and a trap for unexpected exceptions. Port options decide which floating-point registers an ISR saves
  ([Target port layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).
- *Priorities.* Category 1 handlers run without the OS and stand above category 2. The OS masks interrupts up to the highest category 2 level (same note).
- *Locks.* The OS's own services for interrupt disable and enable are taken out of the library; code uses the lock services of the platform
  ([Generated kernel and headers](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md)).
- *Barriers between cores.* `neo_Main_SyncAllCores` lets the cores wait for each other at start-up; memory barriers order its writes
  ([Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).

#### 3. Worked Example
**Cortex-M: a service call.** `ask_service(6, 7)` in [service.s](../02_example/08_exceptions_barriers_and_atomics/service.s) is only `svc #1` and `bx lr`:

1. The core stacks 8 words; the first two are r0 = 6 and r1 = 7. LR becomes `0xFFFFFFF9`.
2. `SVC_Handler` tests bit 2 of LR (`tst lr, #4`). It is 0, so r0 = MSP: the address of the frame. Then it jumps to the C function `service` with `b`, so LR keeps the code.
3. `service` finds the number of the call: the stacked return address points behind `svc`, so the halfword before it is `0xDF01`, and the low byte is 1.
4. It writes 42 into the *stacked* r0. A write to the register r0 would be lost.
5. The return `bx lr` loads the frame back. The caller finds 42 (`0x2A`) in r0.

**Cortex-R52: an IRQ entry.** [vectors_r52.s](../02_example/08_exceptions_barriers_and_atomics/vectors_r52.s) does by hand what the M core does alone:

```asm
irq_entry:
        sub     lr, lr, #4              @ correct the return address
        srsdb   sp!, #0x13              @ LR_irq, SPSR_irq to the SVC stack
        cps     #0x13                   @ Supervisor mode
        push    {r0-r3, r12, lr}
        @ ... align SP to 8 bytes, bl irq_work, undo ...
        pop     {r0-r3, r12, lr}
        rfeia   sp!                     @ PC and CPSR together
```

The pushed registers are the same as on the Cortex-M. The change of mode protects LR: a `bl` in IRQ mode writes `LR_irq`, and a nested interrupt would overwrite it.
This file is a sketch: it has no interrupt controller and does not save floating-point registers. In QEMU the entry returned correctly from more than a thousand interrupts in a row.

#### 4. Elsewhere

| Where | Difference |
|---|---|
| Cortex-M0, M0+ | No `ldrex`, `strex`, `BASEPRI`: short interrupt lock instead |
| Cortex-R52 (Armv8-R) | Also load-acquire and store-release: GCC writes `ldaex`, `stlex` and `stl` for C atomics, without `dmb` |
| Linux | `smp_mb()`, `atomic_t`, spinlocks hide these instructions |
| FreeRTOS on Cortex-M | Critical sections use `BASEPRI`, not `PRIMASK` (to verify) |

**Related**
- [01 Reset and startup assembly](01_reset_and_startup_assembly.md) · [06 Calls, stack and AAPCS](06_calls_stack_and_aapcs.md) · [07 Inline assembly and intrinsics](07_inline_assembly_and_intrinsics.md)
- [C: thread synchronization](../../01_C/01_learning/36_thread_synchronization.md) · [C: volatile, const and qualifiers](../../01_C/01_learning/02_volatile_const_and_qualifiers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
