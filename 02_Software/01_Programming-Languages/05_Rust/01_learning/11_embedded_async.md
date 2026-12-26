---
id: rust-n-11-embedded-async
title: Embedded async
kind: concept
packages: [NeoConf, generated_intermediates]
sources:
  ref:
    - { title: "The Rust Programming Language", section: "Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams", url: "https://doc.rust-lang.org/book/ch17-00-async-await.html" }
    - { title: "Asynchronous Programming in Rust", section: "Under the Hood: Executing Futures and Tasks; Cancellation and cancellation safety; Pinning", url: "https://rust-lang.github.io/async-book/" }
    - { title: "Rust standard library", section: "Module core::task; Module core::future; Module core::pin", url: "https://doc.rust-lang.org/core/task/" }
    - { title: "Embassy Book", section: "What is async?; From bare metal to async Rust; Embassy executor; Time-keeping", url: "https://embassy.dev/book/" }
    - { title: "RTIC book, version 2", section: "Software tasks & spawn; RTIC vs. Embassy", url: "https://rtic.rs/2/book/en/" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTask] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: [NvM_MainFunction] }
status: reviewed
---

# Cornell Notes

## Topic: Embedded async

### Cue Column
- What does the compiler make of an `async fn`?
- What happens when you call one without `.await`?
- What do `poll`, `Pending` and the waker mean?
- Who calls `poll`, and when does the chip sleep?
- Why does one long calculation stop all other tasks?
- What happens to a future that is dropped halfway?
- When async, when an RTOS or RTIC?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant E as Executor
    participant T as Task (future)
    participant H as Timer or DMA
    E->>T: poll
    T->>H: start, store the waker
    T-->>E: Pending
    Note over E: no task is ready: sleep
    H->>E: interrupt calls wake
    E->>T: poll again
    T-->>E: Ready(value)
```
*Waiting costs neither processor time nor a stack of its own. The interrupt only says who may go on.*

**A state machine made by the compiler.** An `async fn` returns a *future* at once and does nothing yet. The future is a normal value: an enum-like object with one state for each `.await` and with the local variables that must survive it. A large array that lives across an `.await` makes the future large. For a chip this is good news: the
size is known at compile time, no heap and no stack per task are needed.

```rust
trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

- `Poll::Ready(value)`: finished. Do not poll again.
- `Poll::Pending`: not yet. Whoever returns this must have made sure that the waker from `cx` will be called. Forgetting it means that the task sleeps for ever.
- `Pin`: from the first `poll` on the future must not be moved, because it can contain references to itself. In application code the macro `pin!` or the executor deals with it.

![Six steps of the task flash: first poll, waker stored and Pending, sleep, timer interrupt calls wake, second poll, Ready](assets/11_embedded_async-poll-and-wake.svg)
*The future keeps its place at the `.await`. The second poll goes on there, not at the beginning.*

**The executor** is not in the language. It keeps the tasks, polls those that were woken, and lets the core sleep otherwise. On the PC this is for example Tokio, on the chip Embassy.

**Cooperative.** A task gives control back only at an `.await` that really waits. A calculation of 5 ms or a loop that waits for a flag blocks all other tasks of the same executor. The reaction time of a task is therefore the longest piece of code between two `.await`s of *all* the others.

**Several things at once**

| Wish | Tool |
|---|---|
| Independent activities | Separate tasks |
| Wait for both | `join(a, b)` |
| Wait for the first | `select(a, b)`; the other one is *dropped* |
| Time limit | A `select` with a timer |

**Cancelling is dropping.** A dropped future ends at the `.await` where it stood, and only `Drop` code still runs. "Half of the frame is sent" can be such a state. So ask of each function that is used in `select`: may it stop at every `.await`? With DMA the buffer must outlive the transfer, also in this case.

**Embassy**

```rust
#[embassy_executor::task]
async fn blink(mut led: Output<'static>) {
    loop {
        led.toggle();
        Timer::after_millis(500).await;
    }
}
```

*(Needs the crates; not compiled here.)*

- Tasks are statically allocated; the executor needs no heap and no fixed maximum of tasks.
- Without work the core sleeps until the next interrupt.
- `embassy-time` provides the time, and the HALs of the project offer async drivers for UART, SPI, I2C and others.
- An `InterruptExecutor` runs in an interrupt. Several of them give several priorities: a more urgent task interrupts a less urgent one.

**Which model?**

| | Async (Embassy) | RTIC 2 | RTOS with threads |
|---|---|---|---|
| Stack | One per executor | One | One per thread |
| Switching | At `.await`; between executors at any time | By interrupt priority at any time; software tasks also at `.await` | At any time |
| Shared data in one priority | No lock needed between two `.await`s | Lock with ceiling | Mutex |
| Strong at | Many things that wait, protocols, low power | Hard limits, few priorities | Existing C code, blocking libraries |

#### 2. In the Reference Package
There nobody waits inside a task: no task waits for an event, each runs to its end and is activated again
([OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md)). A job that takes longer is a state machine written by hand: the main function of a module, such as
`NvM_MainFunction`, is called again and again and goes on where it stopped ([Main functions and init](../../../19_AUTOSAR/05_BSW-General/01_learning/05_main_functions_and_init.md)). This is `poll` without a waker. `async` lets the compiler write the state machine, and the call comes only
when there is something to do. No Rust is recorded there.

#### 3. Worked Example
[executor.rs](../02_example/11_embedded_async/executor.rs) contains timer, future and executor in about 100 lines. The time is simulated, so each run is the same:

```text
tick  0: led on
tick  0: sensor starts
tick  3: led off
tick  5: sensor 85
tick  6: led on
tick  9: led off
tick 10: sensor 86
done at tick 12 after 8 polls
```

1. `blink(&timer)` alone prints nothing; the first `poll` starts it.
2. `Delay::poll` compares the time. If it is too early, it stores tick and waker and returns `Pending`.
3. If no task is ready, `next_interrupt` jumps to the next alarm. On a chip the core would sleep here.
4. *8 polls:* `blink` waits four times and is polled five times, `sensor` waits twice and is polled three times. A loop that asks all the time would need far more.

#### 4. Elsewhere

| Language | Same idea |
|---|---|
| C | State machine with `switch`, protothreads |
| C++ | Coroutines (C++20); the frame is usually on the heap |
| Python | `asyncio`, also in MicroPython |
| Go | Goroutines: own small stacks, scheduler in the program |

**Related**
- [06 Lazy iterators](06_collections_iterators_and_closures.md) · [09 HAL](09_registers_pac_and_hal.md) · [10 Interrupts](10_interrupts_and_shared_state.md)
- [RTOS objects](../../../04_Operating-Systems/03_RTOS/01_RTOS-Basics/01_learning/01_rtos_objects.md)

### Summary Section
(I write this part myself, from memory, after practising.)
