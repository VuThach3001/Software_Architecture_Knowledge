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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | RTOS objects | `01_learning/01_rtos_objects.md` | planned |
| 02 | Rate monotonic and rasters | `01_learning/02_rate_monotonic_and_rasters.md` | planned |
| 03 | Timing and response time | `01_learning/03_timing_and_response_time.md` | planned |

## In the Reference Package
- Rasters from 1 ms to 1000 ms plus engine-synchronous and background tasks; task names encode core, partition and raster.
- Package pages: [NeoOs](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
