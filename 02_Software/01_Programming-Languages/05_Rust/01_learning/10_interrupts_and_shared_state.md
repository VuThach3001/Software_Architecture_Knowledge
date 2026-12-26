---
id: rust-n-10-interrupts-and-shared-state
title: Interrupts and shared state
kind: concept
packages: [NeoConf, NeoBswLib, Rte]
sources:
  ref:
    - { title: "The Embedded Rust Book", section: "Concurrency; Interrupts", url: "https://docs.rust-embedded.org/book/concurrency/" }
    - { title: "Rust standard library", section: "Module core::sync::atomic: Memory model for atomic accesses, Portability", url: "https://doc.rust-lang.org/core/sync/atomic/" }
    - { title: "The Rustonomicon", section: "Concurrency and Parallelism: Data Races and Race Conditions, Send and Sync, Atomics", url: "https://doc.rust-lang.org/nomicon/concurrency.html" }
    - { title: "Crate critical-section 1.2", section: "Usage in no-std binaries; Providing an implementation", url: "https://docs.rs/critical-section/" }
    - { title: "RTIC book, version 2", section: "Resource usage; Target Architecture; RTIC vs. Embassy", url: "https://rtic.rs/2/book/en/" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsResource, OsIsr] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_BswSrv/neo_BswSrv_Lock.h" }
    - { package: Rte, path: "NeoConf/Rte/Rte/Rte_UserCfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: Interrupts and shared state

### Cue Column
- Why does the compiler treat an interrupt like a second thread?
- What do `Send` and `Sync` say?
- When is an atomic enough, and when not?
- What is the token of a critical section good for?
- Why does the mutex contain a `RefCell`?
- Why is "interrupts off" not enough on two cores?
- How does RTIC lock without switching off all interrupts?

### Notes Section

#### 1. Essence

An interrupt handler and the main loop can share only `static` variables. A `static` must be `Sync`, "safe to use from several places at the same time". So the compiler refuses a plain `RefCell` there (E0277), and it refuses to write to a normal `static` at all.

| Trait | Meaning | Not fulfilled by |
|---|---|---|
| `Send` | May be handed to another thread or handler | `Rc`, raw pointers |
| `Sync` | May be used by several through `&T` | `Cell`, `RefCell` |

*Both are found out by the compiler from the fields. You write them by hand only with `unsafe`, for a type that brings its own protection.*

**Which tool?**

```mermaid
flowchart TD
    A{"What is shared?"} -->|"one number or flag"| B["Atomic"]
    A -->|"several fields that belong together"| C["Mutex and critical section"]
    A -->|"a stream of values"| D["Queue: one writer, one reader"]
    A -->|"a peripheral only the handler uses"| E["Hand it over once at the start"]
```
*From left to right the rule is the same: share as little as possible, for as short as possible.*

**Atomics** are changed through `&`, so no `mut` is needed:

```rust
use core::sync::atomic::{AtomicBool, Ordering};

static NEW_VALUE: AtomicBool = AtomicBool::new(false);

fn on_interrupt() {
    NEW_VALUE.store(true, Ordering::Release); // after the data is written
}

fn main_loop_step() {
    if NEW_VALUE.swap(false, Ordering::Acquire) { /* read the data */ }
}
```

| Order | Use |
|---|---|
| `Relaxed` | A counter on its own |
| `Release` to write, `Acquire` to read | The flag announces other data |
| `SeqCst` | One common order of several atomics; rarely needed |

A Cortex-M0 (`thumbv6m`) can only load and store atomically; `swap` and `fetch_add` do not exist there. Use a critical section instead.

**Critical section.** Interrupts off, work, back to the state from before. The crate `critical-section` offers one function for all chips; the implementation comes from the HAL or the architecture crate.

```rust
static STATISTICS: Mutex<RefCell<Statistics>> = Mutex::new(RefCell::new(Statistics::new()));

critical_section::with(|token| {
    let mut statistics = STATISTICS.borrow(token).borrow_mut();
    statistics.count += 1;
});
```

*(This form needs the crate and was not compiled; the example builds the same parts itself.)* The *token* proves that interrupts are off. Without it `borrow` cannot be called, so nobody forgets the lock. The `Mutex` gives only `&T`, because sections may nest; the `RefCell` inside makes
sure that there is only one `&mut`.

![Timeline of main loop and interrupt handler: the timer fires while main copies count and sum with interrupts off, the handler waits and runs after the section](assets/10_interrupts_and_shared_state-critical-section.svg)
*Without the section the handler could run between the two copies, and main would have the count 2 with the sum 6.*

**Rules for a section:** keep it short, copy the data out and work on it afterwards, never wait inside. Its length adds to the reaction time of *every* interrupt.

**Two cores.** Switching off interrupts stops only the own core. Another core goes on. Then you need a spinlock on an atomic, or a hardware semaphore, in addition. `unsafe impl Sync` with the reason "single core" becomes wrong the day the program moves to a chip with two.

**RTIC** is a framework for Cortex-M and other chips. Tasks are interrupt handlers with fixed priorities, and all shared data is declared in one place. From this the macro computes for each resource the highest priority of its users, the *ceiling*. `lock` then blocks only interrupts up to the ceiling; more urgent ones that do not use the resource
still come through. Deadlocks on one core are impossible by construction. On Cortex-M0 there is no register for this, so RTIC masks single interrupts instead.

**What the compiler cannot do.** It excludes *data races*, not wrong order. "Read, then decide, then write" in two separate sections is still an error in the logic, and nobody reports it.

#### 2. In the Reference Package
The rules are the same, but people and tools check them, not the compiler:

| Rust | There |
|---|---|
| RTIC resource with ceiling | OS resource with priority ceiling: one standard resource per OS-Application |
| `critical_section::with` | Core-local interrupt lock, the usual protection inside the RTE |
| Spinlock between cores | Lock library `neo_BswSrv`, whose locks work across cores |
| Handler | Interrupt routines of category 2, which the OS knows, and of category 1, which may call almost no OS service |

Details: [Priority inversion and ceiling](../../../04_Operating-Systems/01_OS-Fundamentals/01_learning/02_priority_inversion_and_ceiling.md),
[BSW distribution on multicore](../../../19_AUTOSAR/18_Timing-and-Multicore/01_learning/03_bsw_distribution_on_multicore.md),
[OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md),
[C: thread synchronisation](../../01_C/01_learning/36_thread_synchronization.md). No Rust is recorded there.

#### 3. Worked Example
[irq](../02_example/10_interrupts_and_shared_state/src/main.rs) runs in QEMU with a real timer interrupt every 10 ms and without any crate:

```text
interrupts on
flag seen after tick 1
5 ticks, sum 15
interrupts were on: true, inside the section: false
```

1. *Flag:* the handler sets an `AtomicBool`, the main loop takes it with `swap`.
2. *Two fields:* `count` and `sum` must fit together: 1 + 2 + 3 + 4 + 5 = 15. So they are in one mutex. The main loop copies both and prints outside the section.
3. *Restore, do not switch on:* `with_interrupts_off` is also called in the handler, where interrupts are already off. It must leave them off.
4. *Trap entry:* the assembly in [hardware.rs](../02_example/10_interrupts_and_shared_state/src/hardware.rs) saves the registers that a called function may change.
5. `cargo check --features not-sync` adds a `static` with a bare `RefCell`: error E0277.

#### 4. Elsewhere

| Environment | Shared data with an interrupt |
|---|---|
| C | `volatile` flag, interrupts off by hand; a forgotten lock compiles |
| C++ | `std::atomic`, lock guard; a forgotten lock compiles |
| FreeRTOS | `taskENTER_CRITICAL`, queues with `…FromISR` |
| AUTOSAR | Exclusive areas, resources |

**Related**
- [02 RefCell](02_ownership_borrowing_and_lifetimes.md) · [07 Unsafe](07_unsafe_and_c_interoperability.md) · [09 Registers](09_registers_pac_and_hal.md) · [11 Async instead of flags](11_embedded_async.md)

### Summary Section
(I write this part myself, from memory, after practising.)
