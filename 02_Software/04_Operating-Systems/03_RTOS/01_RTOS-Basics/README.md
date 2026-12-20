# RTOS Basics

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
RTOS objects, rate-monotonic rasters and response-time thinking.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
  - [📝 Bare-metal and RTOS Based Embedded Systems](https://microcontrollerslab.com/difference-bare-metal-and-rtos-based-embedded-systems/)
  - [📝 RTOS vs. Bare Metal: Navigating Performance, Complexity, and Efficiency](https://weston-embedded.com/support/media-articles/119-rtos-vs-bare-metal-navigating-performance-complexity-and-efficiency)
  - [📝 The Pros and Cons of RTOS vs Bare Metal: Which Will You Choose?](https://medium.com/@lanceharvieruntime/the-pros-and-cons-of-rtos-vs-bare-metal-which-will-you-choose-756e33ba6df7)
  - [📝 FreeRTOS vs Linux for Embedded Systems](https://www.bytesnap.com/news-blog/freertos-vs-linux-embedded-systems/)
  - [📝 A Simple Scheduler via an Interrupt-driven Actor Model](https://interrupt.memfault.com/blog/hardware-actor-scheduler)
- 🔗 Links:
  - [🔗 tinyOS RTOS](https://github.com/cmc-labo/tinyos-rtos)
  - [🔗 Real-Time Systems Concepts](https://micrium.atlassian.net/wiki/spaces/osiidoc/pages/163855/Real-Time+Systems+Concepts)
  - [🔗 RTOS Fundamentals](https://www.freertos.org/Documentation/01-FreeRTOS-quick-start/01-Beginners-guide/01-RTOS-fundamentals)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Tasks, events, resources, alarms
- Rate-monotonic priorities and rasters
- Response time, jitter and core load
- Basic tasks know SUSPENDED, READY and RUNNING; only extended tasks can also wait for events
- Category 2 ISRs go through the OS and may call its services; category 1 ISRs bypass it
- Resources use a priority ceiling, which protects only within one core; internal resources make a group of tasks non-preemptive among themselves
- The Liu and Layland bound n(2^(1/n) - 1) is sufficient, not necessary; response-time analysis decides exactly
- AUTOSAR OS guards execution budget, lock budget and arrival rate, not deadlines (SWS_OS 7.7.2.1)

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [RTOS objects](01_learning/01_rtos_objects.md) · [practice](04_practice/01_rtos_objects.toml) | `01_learning/01_rtos_objects.md` | draft |
| 02 | [Rate monotonic and rasters](01_learning/02_rate_monotonic_and_rasters.md) · [practice](04_practice/02_rate_monotonic_and_rasters.toml) | `01_learning/02_rate_monotonic_and_rasters.md` | draft |
| 03 | [Timing and response time](01_learning/03_timing_and_response_time.md) · [practice](04_practice/03_timing_and_response_time.toml) | `01_learning/03_timing_and_response_time.md` | draft |

## Map
```mermaid
flowchart LR
    N1["RTOS objects: tasks, ISRs, events, resources, counters and alarms"] --> N2["Rate monotonic and rasters"]
    N2 --> N3["Timing and response time"]
    N1 -->|"resources give the blocking term"| N3
    classDef os fill:#e0e0e0,stroke:#666
    classDef app fill:#cfe8ff,stroke:#4a78a8
    class N1 os
    class N2,N3 app
```
*Start with the objects a kernel offers, then how periods become priorities, then how to prove that every deadline is met.*

## In the Reference Package
- Rasters from 1 ms to 1000 ms plus engine-synchronous and background tasks; task names encode core, partition and raster.
- The project OS values configure 97 basic tasks (no events), 80 ISRs (25 category 1, 55 category 2), 14 resources (2 internal), 4 counters, 1 alarm and 3 schedule tables, in scalability class 3.
- Raster priorities fall as periods grow (on core 1: 1 ms 13, 2 ms and 2.5 ms 10, 5 ms 9, 10 ms 8, background 0); the fast rasters divide 10 ms, the length of the main schedule table.
- No kernel timing protection: response time per task (activation to end, after the RTE copies) and core load are measured by `neo_OsMeasmt`.
- Package pages: [NeoOs](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
