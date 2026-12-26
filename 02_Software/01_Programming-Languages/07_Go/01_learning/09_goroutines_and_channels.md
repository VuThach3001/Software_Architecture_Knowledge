---
id: go-n-09-goroutines-and-channels
title: Goroutines and channels
kind: concept
packages: [NeoConf, generated_intermediates]
sources:
  ref:
    - { title: "Go specification", section: "Go statements; Channel types; Send statements; Receive operator; Select statements; Close", url: "https://go.dev/ref/spec" }
    - { title: "The Go memory model", section: "Advice; Synchronization", url: "https://go.dev/ref/mem" }
    - { title: "Go standard library", section: "Package sync", url: "https://pkg.go.dev/sync" }
    - { title: "Go standard library", section: "Package context", url: "https://pkg.go.dev/context" }
    - { title: "Go documentation", section: "Data Race Detector", url: "https://go.dev/doc/articles/race_detector" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsTask] }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/iocNeeds.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Goroutines and channels

### Cue Column
- What does `go f()` do, and who waits for `f`?
- When does a send block on a channel without a buffer, and when with one?
- Who may close a channel, and what does the receiver see then?
- How do you wait for an answer, but not for ever?
- When is a mutex better than a channel?
- What is a data race, and which tool finds it?
- How does a goroutine leak arise?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["goroutine<br/>sensor 1"] -->|send| C(["chan Reading"])
    B["goroutine<br/>sensor 2"] -->|send| C
    D["goroutine<br/>sensor 3"] -->|send| C
    C -->|"for r := range ch"| M["main<br/>collects"]
    X["context: cancel or time limit"] -.-> A
    X -.-> B
    X -.-> D
```
*Do not share data and protect it; hand the data over. After the send it belongs to the receiver.*

![Three goroutines send the values 21, 22 and 23 into one channel. main adds them up. When all senders have finished, the channel is closed and the loop ends.](assets/09_goroutines_and_channels-collect.svg)
*The channel hands over one value at a time. The order depends on who is ready first; the sum does not.*

**A goroutine** is a function that runs at the same time as its caller: `go poll(port)`. The Go runtime spreads many goroutines over a few operating-system threads. Each starts with a
stack of a few KiB that grows as needed, so thousands are normal. `go` returns at once and gives no result. When `main` returns, the program ends, and all other goroutines end in the middle of their work.
A panic in any goroutine ends the whole program.

**Channels** carry values of one type from one goroutine to another:

| Operation | No buffer: `make(chan int)` | Buffer: `make(chan int, 8)` | Closed | `nil` |
|---|---|---|---|---|
| Send `ch <- v` | Waits for a receiver | Waits only if full | **Panics** | Waits for ever |
| Receive `v := <-ch` | Waits for a sender | Waits only if empty | Rest of the buffer, then zero values at once | Waits for ever |

Without a buffer both sides meet: after the send you know that the value was taken. A buffer uncouples them for short peaks. It does not
solve the problem of a receiver that is too slow.

**Closing** means "nothing more will come". Only the *sender* closes, and only if the receiver needs to know. `for v := range ch` ends when the channel is closed and empty; `v, ok := <-ch` tells the difference.

**Waiting for several things: `select`**

```go
select {
case r := <-answers:
	return r, nil
case <-ctx.Done():
	return Reading{}, ctx.Err() // cancelled or too late
}
```

`select` takes a case that is ready; if there are several, it picks one at random. With `default` it does not wait at all.

**`context`** carries cancellation and time limits through a chain of calls. It is the first parameter: `func Poll(ctx context.Context, …)`. `context.WithTimeout(ctx, 50*time.Millisecond)` returns a new
context and a function `cancel`; call it with `defer`. A goroutine is never stopped from outside; it must look at `ctx.Done()` itself.

**Waiting for the end**

```go
var wg sync.WaitGroup
for id := range 3 {
	wg.Add(1)          // before the go statement
	go func() {
		defer wg.Done()
		poll(id)
	}()
}
wg.Wait()
```

Since Go 1.25 `wg.Go(func() { poll(id) })` does all three steps.

**Mutex or channel?** A channel fits handing over data, dividing work and signals. For a counter or a cache that many use, a `sync.Mutex` is simpler: `mu.Lock(); defer mu.Unlock()`. For a single number there is `sync/atomic`.
Never copy a struct that contains a mutex; `go vet` warns about it.

**A data race** occurs when two goroutines access the same variable without synchronisation and at least one writes. The result is not predictable, also for an `int` or a `bool`. `go test -race` and
`go run -race` find races that *happen* during the run. The program is several times slower then, so use it in tests, not in the product. A map that is written by two goroutines can end the
program with a fatal error.

**Goroutine leaks.** A goroutine that waits on a channel nobody serves stays for ever, with all its data. Before each `go`, answer: how does it end, and who waits for it? Typical cause: the caller has given up after a time limit, and the worker still wants to send. A channel
with a buffer of 1 or a `select` with `ctx.Done()` helps.

**Deadlock.** If *all* goroutines wait, the runtime ends the program with `all goroutines are asleep - deadlock!`. If only some of them are stuck, nobody reports it.

#### 2. In the Reference Package
The operating system there works the other way round: all tasks are fixed in the configuration, each has a priority, and a basic task never waits for an event
([OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md)). Between
protection domains the OS offers IOC objects; one that keeps only the last value is not a queue like a Go channel
([Cross-core communication](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)). Goroutines have no
priorities and no guaranteed reaction time.

#### 3. Worked Example
[collect.go](../02_example/09_goroutines_and_channels/collect.go) prints:

```text
3 readings, sum 66
counter with mutex: 10000
no answer: context deadline exceeded
worker stopped: context canceled
```

1. *Collecting:* three goroutines send 21, 22 and 23. Their order is open, the sum is not. A fourth goroutine waits for them and closes the channel, which ends the `range` loop.
2. *Counter:* 100 goroutines add 1 a hundred times each. Without the mutex the result is below 10,000 in some runs and correct in others; `-race` reports the race in both cases.
3. *Time limit:* nobody sends on the second channel. After 50 ms `ctx.Done()` is ready.
4. *Stop:* the worker sees the cancellation, prints and closes `done`; `main` waits for that.

#### 4. Elsewhere

| Environment | Same job |
|---|---|
| POSIX threads | Mutex, condition variable, own queue ([C note 36](../../01_C/01_learning/36_thread_synchronization.md)) |
| C++ | `std::thread`, `std::mutex`; coroutines since C++20 |
| Rust | Threads with `mpsc` channels, or `async`; races are compile errors in safe code |
| RTOS | Tasks with priorities, message queues |
| Python | `asyncio`, `queue.Queue` |

**Related**
- [08 Pointers](08_pointers_and_value_semantics.md) · [06 Testing with -race](06_testing.md) · [10 Embedded tools](10_cross_compiling_and_embedded_tools.md)
- [C: threads](../../01_C/01_learning/35_threads.md)

### Summary Section
(I write this part myself, from memory, after practising.)
